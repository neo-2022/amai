use super::*;

pub async fn upsert_project(
    client: &Client,
    code: &str,
    display_name: &str,
    repo_root: &str,
    default_branch: Option<&str>,
    workspace_code: &str,
    visibility_scope: &str,
    default_mode: &str,
) -> Result<ProjectRecord> {
    let workspace = get_workspace_by_code(client, workspace_code).await?;
    let canonical_repo_root = canonical_repo_root_string(repo_root)?;
    if let Some(existing) =
        resolve_project_for_canonical_repo_root_hint(client, &canonical_repo_root).await?
    {
        if existing.code != code {
            return Err(anyhow!(
                "canonical repo_root {} resolves to repo_root already registered as project {} (display_name: {}); alias code {} is blocked",
                canonical_repo_root,
                existing.code,
                existing.display_name,
                code
            ));
        }
        if existing.repo_root != canonical_repo_root
            && canonical_repo_root.starts_with(&format!("{}/", existing.repo_root))
        {
            // A generic child hint must not silently narrow a project root. However, an
            // exact root that was previously registered for this same project and later
            // demoted to `relocated_from` is an explicit, auditable restoration target.
            // This permits recovery from an accidental parent-root relocation without
            // weakening the fail-closed guard for arbitrary nested directories.
            let previous_binding = client
                .query_opt(
                    "SELECT root_kind FROM ami.project_repo_roots WHERE project_id = $1 AND repo_root = $2",
                    &[&existing.project_id, &canonical_repo_root],
                )
                .await
                .context("failed to check previously registered child project root")?;
            let foreign_descendant = client
                .query_opt(
                    "SELECT 1 FROM ami.project_repo_roots WHERE project_id <> $1 AND repo_root LIKE $2 || '/%' LIMIT 1",
                    &[&existing.project_id, &canonical_repo_root],
                )
                .await
                .context("failed to check overlapping projects under restored child root")?;
            let is_previous_root = previous_binding
                .as_ref()
                .is_some_and(|row| row.get::<_, String>(0) == "relocated_from")
                && foreign_descendant.is_none();
            if !is_previous_root {
                return Err(anyhow!(
                    "canonical repo_root {} is a child/descendant hint for already registered project {} at {}; narrowing the canonical project root is blocked unless restoring an exact previously registered root",
                    canonical_repo_root,
                    existing.code,
                    existing.repo_root
                ));
            }
        }
    }

    let previous_project = client
        .query_opt(
            r#"
            SELECT
                project_id,
                code,
                display_name,
                repo_root,
                visibility_scope,
                to_char(updated_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"')
            FROM ami.projects
            WHERE code = $1
            "#,
            &[&code],
        )
        .await?
        .as_ref()
        .map(project_record_from_row);

    let row = client
        .query_one(
            r#"
            INSERT INTO ami.projects(workspace_id, code, display_name, repo_root, default_branch, visibility_scope)
            VALUES ($1, $2, $3, $4, $5, $6)
            ON CONFLICT (code) DO UPDATE SET
                workspace_id = EXCLUDED.workspace_id,
                display_name = EXCLUDED.display_name,
                repo_root = EXCLUDED.repo_root,
                default_branch = EXCLUDED.default_branch,
                visibility_scope = EXCLUDED.visibility_scope,
                updated_at = now()
            RETURNING
                project_id,
                code,
                display_name,
                repo_root,
                visibility_scope,
                to_char(updated_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"')
            "#,
            &[
                &workspace.workspace_id,
                &code,
                &display_name,
                &canonical_repo_root,
                &default_branch,
                &visibility_scope,
            ],
        )
        .await
        .context("failed to upsert project")?;

    let project = project_record_from_row(&row);
    sync_project_repo_roots(
        client,
        &project,
        previous_project
            .as_ref()
            .map(|item| item.repo_root.as_str()),
    )
    .await?;

    ensure_namespace(
        client,
        project.project_id,
        "default",
        Some("Default"),
        default_mode,
    )
    .await?;
    ensure_namespace(
        client,
        project.project_id,
        "continuity",
        Some("Continuity"),
        default_mode,
    )
    .await?;

    Ok(project)
}

/// Resolve an existing project binding or safely create a private-workspace project for a
/// newly encountered canonical root. This is used only at trusted local startup boundaries;
/// arbitrary tool arguments still go through the strict existing binding checks.
const AUTOMATIC_PROJECT_REGISTRATION_LOCK_KEY: i64 = 0x414D_4149_5052_4A54;

pub async fn ensure_project_for_repo_root(
    client: &Client,
    repo_root: &str,
    default_mode: &str,
) -> Result<ProjectRecord> {
    with_postgres_advisory_lock(
        client,
        AUTOMATIC_PROJECT_REGISTRATION_LOCK_KEY,
        "failed to acquire automatic project-registration lock",
        "failed to release automatic project-registration lock",
        || async { ensure_project_for_repo_root_locked(client, repo_root, default_mode).await },
    )
    .await
}

async fn ensure_project_for_repo_root_locked(
    client: &Client,
    repo_root: &str,
    default_mode: &str,
) -> Result<ProjectRecord> {
    let canonical_repo_root = canonical_repo_root_string(repo_root)?;
    let root_path = Path::new(&canonical_repo_root);
    let home_root = std::env::var_os("HOME").and_then(|home| Path::new(&home).canonicalize().ok());
    if home_root
        .as_ref()
        .is_some_and(|home| home.starts_with(root_path))
    {
        return Err(anyhow!(
            "automatic project registration refuses a root that contains the home directory: {}; register a specific repository directory",
            canonical_repo_root
        ));
    }
    if let Some(existing) =
        resolve_project_for_canonical_repo_root_hint(client, &canonical_repo_root).await?
    {
        return Ok(existing);
    }

    let display_name = root_path
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.trim().is_empty())
        .unwrap_or("Project")
        .to_string();
    let mut base_code = String::new();
    let mut previous_dash = false;
    for character in display_name.chars() {
        if character.is_ascii_alphanumeric() {
            if base_code.len() < 40 {
                base_code.push(character.to_ascii_lowercase());
            }
            previous_dash = false;
        } else if !base_code.is_empty() && !previous_dash && base_code.len() < 40 {
            base_code.push('-');
            previous_dash = true;
        }
        if base_code.len() >= 40 {
            break;
        }
    }
    while base_code.ends_with('-') {
        base_code.pop();
    }
    if base_code.is_empty() {
        base_code.push_str("project");
    }

    let digest = Sha256::digest(canonical_repo_root.as_bytes());
    let digest_hex = digest
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let mut candidate_code = base_code.clone();
    let existing_code_row = client
        .query_opt(
            r#"SELECT project_id, code, display_name, repo_root, visibility_scope, to_char(updated_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"') FROM ami.projects WHERE code = $1"#,
            &[&candidate_code],
        )
        .await
        .context("failed to check automatic project-code collision")?;
    if let Some(row) = existing_code_row {
        let existing = project_record_from_row(&row);
        if existing.repo_root == canonical_repo_root {
            return Ok(existing);
        }
        candidate_code = format!("{}-{}", base_code, &digest_hex[..8]);
        let collision_row = client
            .query_opt(
                r#"SELECT project_id, code, display_name, repo_root, visibility_scope, to_char(updated_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"') FROM ami.projects WHERE code = $1"#,
                &[&candidate_code],
            )
            .await
            .context("failed to check hashed automatic project-code collision")?;
        if let Some(row) = collision_row {
            let collision = project_record_from_row(&row);
            if collision.repo_root == canonical_repo_root {
                return Ok(collision);
            }
            candidate_code = format!("{}-{}", base_code, &digest_hex[..16]);
            let final_collision = client
                .query_opt(
                    "SELECT repo_root FROM ami.projects WHERE code = $1",
                    &[&candidate_code],
                )
                .await
                .context("failed to check final automatic project-code collision")?;
            if final_collision.is_some() {
                return Err(anyhow!(
                    "automatic project registration could not find a collision-free code for {}",
                    canonical_repo_root
                ));
            }
        }
    }

    let project = upsert_project(
        client,
        &candidate_code,
        &display_name,
        &canonical_repo_root,
        None,
        "default",
        "project_shared",
        default_mode,
    )
    .await?;
    client
        .execute(
            "UPDATE ami.projects SET metadata = COALESCE(metadata, '{}'::jsonb) || jsonb_build_object('registration_mode', 'automatic_first_startup') WHERE project_id = $1",
            &[&project.project_id],
        )
        .await
        .context("failed to mark automatically registered project")?;
    Ok(project)
}

pub async fn list_active_projects_for_automatic_indexing(
    client: &Client,
) -> Result<Vec<ProjectRecord>> {
    let rows = client
        .query(
            r#"
            SELECT
                project.project_id,
                project.code,
                project.display_name,
                project.repo_root,
                project.visibility_scope,
                to_char(project.updated_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"')
            FROM ami.projects project
            JOIN ami.workspaces workspace
              ON workspace.workspace_id = project.workspace_id
             AND workspace.code = 'default'
            WHERE project.status = 'active'
              AND lower(COALESCE(project.metadata->>'automatic_index', 'true')) <> 'false'
            ORDER BY project.code
            "#,
            &[],
        )
        .await
        .context("failed to list projects eligible for automatic code indexing")?;
    Ok(rows.iter().map(project_record_from_row).collect())
}

pub async fn list_code_index_namespaces_for_project(
    client: &Client,
    project_id: Uuid,
) -> Result<Vec<NamespaceRecord>> {
    let rows = client
        .query(
            r#"
            SELECT namespace.code
            FROM ami.namespaces namespace
            WHERE namespace.project_id = $1
              -- Canonical namespaces are always refreshed. Benchmark/proof namespaces can
              -- contain frozen, namespace-specific inventories; their mere existence is not
              -- consent to repopulate the entire repository into them on every maintenance pass.
              AND (
                  namespace.code IN ('default', 'continuity')
                  OR lower(COALESCE(namespace.metadata->>'automatic_index', 'false')) = 'true'
              )
            ORDER BY CASE WHEN namespace.code = 'default' THEN 0 ELSE 1 END, namespace.code
            "#,
            &[&project_id],
        )
        .await
        .context("failed to list namespaces eligible for automatic code indexing")?;
    let mut namespaces = Vec::with_capacity(rows.len());
    for row in rows {
        let code: String = row.get(0);
        namespaces.push(
            get_namespace_by_code(client, project_id, &code)
                .await
                .with_context(|| {
                    format!("failed to load namespace {} for automatic indexing", code)
                })?,
        );
    }
    Ok(namespaces)
}

pub async fn list_projects(
    client: &Client,
    project_code: Option<&str>,
    repo_root: Option<&str>,
) -> Result<Vec<ProjectRecord>> {
    let rows = client
        .query(
            r#"
            SELECT
                project_id,
                code,
                display_name,
                repo_root,
                visibility_scope,
                to_char(updated_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"')
            FROM ami.projects
            WHERE ($1::text IS NULL OR code = $1)
              AND ($2::text IS NULL OR repo_root = $2)
            ORDER BY code
            "#,
            &[&project_code, &repo_root],
        )
        .await?;
    Ok(rows
        .into_iter()
        .map(|row| project_record_from_row(&row))
        .collect())
}

pub async fn get_project_by_code(client: &Client, code: &str) -> Result<ProjectRecord> {
    let row = client
        .query_opt(
            r#"
            SELECT
                project_id,
                code,
                display_name,
                repo_root,
                visibility_scope,
                to_char(updated_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"')
            FROM ami.projects
            WHERE code = $1
            "#,
            &[&code],
        )
        .await?
        .ok_or_else(|| anyhow!("project not found: {code}"))?;
    Ok(project_record_from_row(&row))
}

pub async fn get_project_by_id(client: &Client, project_id: Uuid) -> Result<ProjectRecord> {
    let row = client
        .query_opt(
            r#"
            SELECT
                project_id,
                code,
                display_name,
                repo_root,
                visibility_scope,
                to_char(updated_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"')
            FROM ami.projects
            WHERE project_id = $1
            "#,
            &[&project_id],
        )
        .await?
        .ok_or_else(|| anyhow!("project not found by id: {project_id}"))?;
    Ok(project_record_from_row(&row))
}

pub async fn get_project_by_repo_root(client: &Client, repo_root: &str) -> Result<ProjectRecord> {
    let canonical_repo_root = canonical_repo_root_string(repo_root)?;
    get_bound_project_for_repo_root(client, &canonical_repo_root)
        .await?
        .ok_or_else(|| anyhow!("project not found for repo_root: {canonical_repo_root}"))
}

pub async fn resolve_project_by_repo_root_hint(
    client: &Client,
    repo_root: &str,
) -> Result<ProjectRecord> {
    let canonical_repo_root = canonical_repo_root_string(repo_root)?;
    if let Some(project) =
        resolve_project_for_canonical_repo_root_hint(client, &canonical_repo_root).await?
    {
        return Ok(project);
    }

    Err(anyhow!(
        "project not found for repo_root hint: {}",
        canonical_repo_root
    ))
}

async fn resolve_project_for_canonical_repo_root_hint(
    client: &Client,
    canonical_repo_root: &str,
) -> Result<Option<ProjectRecord>> {
    if let Some(project) = get_bound_project_for_repo_root(client, canonical_repo_root).await? {
        return Ok(Some(project));
    }

    let ancestor_rows = client
        .query(
            r#"
            SELECT
                p.project_id,
                p.code,
                p.display_name,
                p.repo_root,
                p.visibility_scope,
                to_char(p.updated_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"')
            FROM ami.project_repo_roots r
            INNER JOIN ami.projects p ON p.project_id = r.project_id
            WHERE $1 LIKE r.repo_root || '/%'
            ORDER BY length(r.repo_root) DESC, p.code ASC
            LIMIT 1
            "#,
            &[&canonical_repo_root],
        )
        .await
        .context("failed to resolve project repo_root ancestor binding")?;
    if let Some(row) = ancestor_rows.first() {
        return Ok(Some(project_record_from_row(row)));
    }

    let descendant_rows = client
        .query(
            r#"
            SELECT
                p.project_id,
                p.code,
                p.display_name,
                p.repo_root,
                p.visibility_scope,
                to_char(p.updated_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"')
            FROM ami.project_repo_roots r
            INNER JOIN ami.projects p ON p.project_id = r.project_id
            WHERE r.repo_root LIKE $1 || '/%'
            ORDER BY length(r.repo_root) ASC, p.code ASC
            LIMIT 2
            "#,
            &[&canonical_repo_root],
        )
        .await
        .context("failed to resolve project repo_root descendant binding")?;
    if descendant_rows.len() == 1 {
        return Ok(Some(project_record_from_row(&descendant_rows[0])));
    }
    if descendant_rows.len() > 1 {
        let codes = descendant_rows
            .iter()
            .map(|row| row.get::<_, String>(1))
            .collect::<Vec<_>>()
            .join(", ");
        return Err(anyhow!(
            "repo_root hint {} is ambiguous; matching child projects: {}",
            canonical_repo_root,
            codes
        ));
    }

    Ok(None)
}

pub async fn project_has_repo_root(
    client: &Client,
    project_id: Uuid,
    repo_root: &str,
) -> Result<bool> {
    let canonical_repo_root = canonical_repo_root_string(repo_root)?;
    let row = client
        .query_one(
            r#"
            SELECT EXISTS(
                SELECT 1
                FROM ami.project_repo_roots
                WHERE project_id = $1
                  AND repo_root = $2
            )
            "#,
            &[&project_id, &canonical_repo_root],
        )
        .await
        .context("failed to check project repo_root binding")?;
    Ok(row.get(0))
}

pub fn canonical_repo_root_string(repo_root: &str) -> Result<String> {
    let canonical = Path::new(repo_root)
        .canonicalize()
        .with_context(|| format!("failed to resolve repo_root {}", repo_root))?;
    if !canonical.is_dir() {
        return Err(anyhow!(
            "repo_root must resolve to a directory: {}",
            canonical.display()
        ));
    }
    Ok(canonical.display().to_string())
}

pub async fn ensure_namespace(
    client: &Client,
    project_id: Uuid,
    code: &str,
    display_name: Option<&str>,
    retrieval_mode: &str,
) -> Result<NamespaceRecord> {
    let display_name = display_name.unwrap_or(code);
    let row = client
        .query_one(
            r#"
            INSERT INTO ami.namespaces(project_id, code, display_name, retrieval_mode)
            VALUES ($1, $2, $3, $4)
            ON CONFLICT (project_id, code) DO UPDATE SET
                display_name = EXCLUDED.display_name,
                retrieval_mode = EXCLUDED.retrieval_mode,
                updated_at = now()
            RETURNING namespace_id, code, display_name, retrieval_mode
            "#,
            &[&project_id, &code, &display_name, &retrieval_mode],
        )
        .await
        .context("failed to ensure namespace")?;
    Ok(NamespaceRecord {
        namespace_id: row.get(0),
        code: row.get(1),
        display_name: row.get(2),
        retrieval_mode: row.get(3),
    })
}

pub async fn get_namespace_by_code(
    client: &Client,
    project_id: Uuid,
    code: &str,
) -> Result<NamespaceRecord> {
    let row = client
        .query_opt(
            r#"
            SELECT namespace_id, code, display_name, retrieval_mode
            FROM ami.namespaces
            WHERE project_id = $1 AND code = $2
            "#,
            &[&project_id, &code],
        )
        .await?
        .ok_or_else(|| anyhow!("namespace not found: {code}"))?;
    Ok(NamespaceRecord {
        namespace_id: row.get(0),
        code: row.get(1),
        display_name: row.get(2),
        retrieval_mode: row.get(3),
    })
}

pub async fn get_namespace_by_id(client: &Client, namespace_id: Uuid) -> Result<NamespaceRecord> {
    let row = client
        .query_opt(
            r#"
            SELECT namespace_id, code, display_name, retrieval_mode
            FROM ami.namespaces
            WHERE namespace_id = $1
            "#,
            &[&namespace_id],
        )
        .await?
        .ok_or_else(|| anyhow!("namespace not found by id: {namespace_id}"))?;
    Ok(NamespaceRecord {
        namespace_id: row.get(0),
        code: row.get(1),
        display_name: row.get(2),
        retrieval_mode: row.get(3),
    })
}

pub async fn get_memory_item_by_id(
    client: &Client,
    memory_item_id: Uuid,
) -> Result<MemoryItemRecord> {
    let row = client
        .query_opt(
            r#"
            SELECT
                mi.memory_item_id,
                w.code,
                p.code,
                n.code,
                sp.code,
                mi.import_packet_id,
                mi.owner_agent_id,
                mi.visibility_scope,
                mi.item_kind,
                mi.identity_key,
                mi.title,
                mi.summary,
                mi.body,
                mi.sensitivity_class,
                mi.truth_state,
                mi.trust_state,
                mi.verification_state,
                mi.lifecycle_state,
                mi.source_event_ids,
                mi.artifact_refs,
                mi.message_refs,
                mi.evidence_span,
                mi.derivation_kind,
                mi.observed_at_epoch_ms,
                mi.recorded_at_epoch_ms,
                mi.valid_from_epoch_ms,
                mi.valid_to_epoch_ms,
                mi.last_verified_at_epoch_ms,
                mi.ingest_seq,
                mi.object_version,
                mi.causation_id,
                mi.correlation_id,
                mi.utility_score,
                mi.freshness_score,
                mi.retention_class,
                mi.ttl_epoch_ms,
                mi.access_count,
                to_char(mi.last_accessed_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"'),
                mi.decay_policy,
                mi.consolidation_status,
                mi.imported_from,
                mi.schema_version,
                mi.superseded_by_memory_item_id,
                mi.metadata
            FROM ami.memory_items mi
            INNER JOIN ami.workspaces w ON w.workspace_id = mi.workspace_id
            INNER JOIN ami.projects p ON p.project_id = mi.project_id
            LEFT JOIN ami.namespaces n ON n.namespace_id = mi.namespace_id
            LEFT JOIN ami.projects sp ON sp.project_id = mi.source_project_id
            WHERE mi.memory_item_id = $1
            "#,
            &[&memory_item_id],
        )
        .await?
        .ok_or_else(|| anyhow!("memory item not found: {memory_item_id}"))?;
    Ok(memory_item_record_from_row(&row))
}
