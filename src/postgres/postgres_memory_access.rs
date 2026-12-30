use anyhow::{Context, Result, anyhow};
use tokio_postgres::Client;
use uuid::Uuid;

/// The MCP server instance must receive this value from its trusted launcher config.
/// It is intentionally not accepted as a memory-tool argument.
pub fn configured_memory_principal_code() -> Result<String> {
    let value = std::env::var("AMAI_AGENT_CODE").map_err(|_| {
        anyhow!("memory access denied: AMAI_AGENT_CODE is not configured for this MCP instance")
    })?;
    validate_memory_principal_code(&value)
}

pub fn validate_memory_principal_code(value: &str) -> Result<String> {
    let code = value.trim();
    if code.is_empty()
        || code.len() > 128
        || !code.chars().all(|character| {
            character.is_ascii_lowercase()
                || character.is_ascii_digit()
                || matches!(character, '-' | '_')
        })
    {
        return Err(anyhow!(
            "memory access denied: principal code must contain only lowercase ASCII letters, digits, '-' or '_'"
        ));
    }
    Ok(code.to_string())
}

fn client_targets_manifest() -> Result<toml::Value> {
    let repo_root = crate::config::discover_repo_root(None)
        .unwrap_or_else(|_| std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")));
    let manifest_path = repo_root.join("config/client_targets.toml");
    let content = std::fs::read_to_string(&manifest_path)
        .with_context(|| format!("failed to read {}", manifest_path.display()))?;
    toml::from_str(&content).with_context(|| format!("failed to parse {}", manifest_path.display()))
}

fn registered_mcp_display_name(manifest: &toml::Value, principal_code: &str) -> Result<String> {
    let clients = manifest
        .get("clients")
        .and_then(toml::Value::as_table)
        .ok_or_else(|| anyhow!("config/client_targets.toml is missing [clients]"))?;
    for (client_key, target) in clients {
        let configured = target
            .get("agent_code")
            .and_then(toml::Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty());
        let fallback = format!("amai-mcp-v1-{client_key}");
        let registered = validate_memory_principal_code(configured.unwrap_or(&fallback))?;
        if registered == principal_code {
            return Ok(target
                .get("display_name")
                .and_then(toml::Value::as_str)
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(ToString::to_string)
                .unwrap_or_else(|| format!("Amai MCP {client_key}")));
        }
    }
    Err(anyhow!(
        "memory access denied: principal code is not registered for an MCP client"
    ))
}

/// Returns the dedicated CLI principal from the canonical client-target registry.
/// This value is not accepted from a command-line argument or an environment override.
pub fn configured_cli_memory_principal_code() -> Result<String> {
    let manifest = client_targets_manifest()?;
    let principal_code = manifest
        .get("memory_principals")
        .and_then(|principals| principals.get("cli"))
        .and_then(toml::Value::as_str)
        .ok_or_else(|| anyhow!("config/client_targets.toml is missing [memory_principals].cli"))?;
    validate_memory_principal_code(principal_code).context("invalid memory_principals.cli code")
}

/// Ensure a trusted MCP principal and its bound project belong to the same active workspace.
/// This gate protects project-scoped tools that read documents/continuity before memory-card ACLs run.
pub async fn memory_principal_matches_project_workspace(
    client: &Client,
    principal_code: &str,
    project_id: Uuid,
) -> Result<bool> {
    let principal_code = validate_memory_principal_code(principal_code)?;
    let row = client
        .query_one(
            r#"
            SELECT EXISTS (
                SELECT 1
                FROM ami.agents caller
                JOIN ami.projects project ON project.project_id = $2
                WHERE caller.code = $1
                  AND caller.status = 'active'
                  AND project.status = 'active'
                  AND caller.workspace_id = project.workspace_id
            )
            "#,
            &[&principal_code, &project_id],
        )
        .await
        .context("failed to validate MCP principal workspace against bound project")?;
    Ok(row.get(0))
}

/// Resolve or lazily provision the canonical principal for a configured MCP client.
/// Arbitrary missing identities are never auto-created.
pub(crate) fn parse_mcp_principal_mode(value: Option<&str>) -> Result<bool> {
    match value {
        Some("1") => Ok(true),
        None | Some("") | Some("0") => Ok(false),
        Some(_) => anyhow::bail!("invalid AMAI_MCP_REQUIRE_EXISTING_PRINCIPAL mode"),
    }
}

/// Returns whether this MCP process must refuse to provision a missing principal.
/// This flag is server-controlled and never accepted as a memory-tool argument.
pub fn mcp_principal_requires_existing_only() -> Result<bool> {
    let value = match std::env::var("AMAI_MCP_REQUIRE_EXISTING_PRINCIPAL") {
        Ok(value) => Some(value),
        Err(std::env::VarError::NotPresent) => None,
        Err(_) => anyhow::bail!("invalid AMAI_MCP_REQUIRE_EXISTING_PRINCIPAL mode"),
    };
    parse_mcp_principal_mode(value.as_deref())
}

pub async fn ensure_mcp_memory_principal(client: &Client, principal_code: &str) -> Result<()> {
    let strict_mode = mcp_principal_requires_existing_only()?;
    ensure_mcp_memory_principal_with_mode(client, principal_code, strict_mode).await
}

/// Shared implementation for the legacy provisioning mode and strict existing-only mode.
/// The mode-injected entrypoint also allows regression testing without mutating process env.
pub(crate) async fn ensure_mcp_memory_principal_with_mode(
    client: &Client,
    principal_code: &str,
    require_existing_only: bool,
) -> Result<()> {
    let principal_code = validate_memory_principal_code(principal_code)?;
    if require_existing_only {
        return require_existing_mcp_memory_principal(client, &principal_code).await;
    }
    let manifest = client_targets_manifest()?;
    let display_name = registered_mcp_display_name(&manifest, &principal_code)?;
    ensure_registered_default_workspace_principal(client, &principal_code, &display_name, "MCP")
        .await
}

/// Validate an existing registered MCP principal without provisioning or mutating it.
/// This is used by constrained bridges which must fail closed if the principal row is absent.
pub async fn require_existing_mcp_memory_principal(
    client: &Client,
    principal_code: &str,
) -> Result<()> {
    let principal_code = validate_memory_principal_code(principal_code)?;
    let manifest = client_targets_manifest()?;
    let _display_name = registered_mcp_display_name(&manifest, &principal_code)?;

    let workspace_id: Uuid = client
        .query_opt(
            "SELECT workspace_id FROM ami.workspaces WHERE code = 'default' AND status = 'active'",
            &[],
        )
        .await
        .context("failed to validate default MCP workspace")?
        .ok_or_else(|| anyhow!("memory access denied: default active workspace is missing"))?
        .get(0);

    let row = client
        .query_opt(
            "SELECT status, workspace_id FROM ami.agents WHERE code = $1",
            &[&principal_code],
        )
        .await
        .context("failed to validate existing MCP principal")?
        .ok_or_else(|| anyhow!("memory access denied: configured MCP principal does not exist"))?;

    let status: String = row.get(0);
    let existing_workspace_id: Uuid = row.get(1);
    if status != "active" {
        anyhow::bail!("memory access denied: configured MCP principal is not active");
    }
    if existing_workspace_id != workspace_id {
        anyhow::bail!(
            "memory access denied: configured MCP principal is bound to a different workspace"
        );
    }
    Ok(())
}

/// Resolve or lazily provision the dedicated CLI principal. The code and display
/// name are sourced from config/client_targets.toml, never from caller input.
pub async fn ensure_cli_memory_principal(client: &Client) -> Result<String> {
    let manifest = client_targets_manifest()?;
    let principal_code = manifest
        .get("memory_principals")
        .and_then(|principals| principals.get("cli"))
        .and_then(toml::Value::as_str)
        .ok_or_else(|| anyhow!("config/client_targets.toml is missing [memory_principals].cli"))?;
    let principal_code = validate_memory_principal_code(principal_code)
        .context("invalid memory_principals.cli code")?;
    let display_name = manifest
        .get("memory_principal_display_names")
        .and_then(|names| names.get("cli"))
        .and_then(toml::Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            anyhow!("config/client_targets.toml is missing memory_principal_display_names.cli")
        })?;
    ensure_registered_default_workspace_principal(client, &principal_code, display_name, "CLI")
        .await?;
    Ok(principal_code)
}

async fn ensure_registered_default_workspace_principal(
    client: &Client,
    principal_code: &str,
    display_name: &str,
    principal_kind: &str,
) -> Result<()> {
    let workspace_id: Uuid = client
        .query_opt(
            "SELECT workspace_id FROM ami.workspaces WHERE code = 'default' AND status = 'active'",
            &[],
        )
        .await?
        .ok_or_else(|| {
            anyhow!("default active workspace is required for {principal_kind} memory principal")
        })?
        .get(0);

    if let Some(row) = client
        .query_opt(
            "SELECT status, workspace_id FROM ami.agents WHERE code = $1",
            &[&principal_code],
        )
        .await
        .with_context(|| {
            format!("failed to resolve configured {principal_kind} memory principal")
        })?
    {
        let status: String = row.get(0);
        let existing_workspace_id: Uuid = row.get(1);
        if status != "active" {
            anyhow::bail!(
                "memory access denied: configured {principal_kind} principal is not active"
            );
        }
        if existing_workspace_id != workspace_id {
            anyhow::bail!(
                "memory access denied: configured {principal_kind} principal is bound to a different workspace"
            );
        }
        return Ok(());
    }

    client
        .execute(
            r#"
            INSERT INTO ami.agents (
                workspace_id, code, display_name, visibility_scope, status
            )
            VALUES ($1, $2, $3, 'agent_private', 'active')
            ON CONFLICT (code) DO NOTHING
            "#,
            &[&workspace_id, &principal_code, &display_name],
        )
        .await
        .with_context(|| {
            format!("failed to provision configured {principal_kind} memory principal")
        })?;
    let row = client
        .query_opt(
            "SELECT status, workspace_id FROM ami.agents WHERE code = $1",
            &[&principal_code],
        )
        .await?
        .ok_or_else(|| {
            anyhow!("configured {principal_kind} memory principal was not materialized")
        })?;
    let status: String = row.get(0);
    let existing_workspace_id: Uuid = row.get(1);
    if status != "active" || existing_workspace_id != workspace_id {
        anyhow::bail!(
            "memory access denied: configured {principal_kind} principal is inactive or bound to a different workspace"
        );
    }
    Ok(())
}

/// Shared provenance projection used by both lexical pre-limit filtering and
/// post-Qdrant PostgreSQL admission. Missing metadata remains NULL and fails closed.
pub(crate) const MEMORY_CARD_POLICY_LATERAL_SQL: &str = r#"
CROSS JOIN LATERAL (
    SELECT
        NULLIF(btrim(mc.provenance->>'visibility_scope'), '') AS top_visibility_scope,
        NULLIF(btrim(mc.provenance#>>'{stage2_runtime,policy_and_scope_filter,visibility_scope}'), '') AS recorded_visibility_scope,
        NULLIF(btrim(mc.provenance#>>'{auto_extract_source_policy,visibility_scope}'), '') AS source_visibility_scope,
        COALESCE(
            NULLIF(btrim(mc.provenance->>'visibility_scope'), ''),
            NULLIF(btrim(mc.provenance#>>'{stage2_runtime,policy_and_scope_filter,visibility_scope}'), ''),
            NULLIF(btrim(mc.provenance#>>'{auto_extract_source_policy,visibility_scope}'), '')
        ) AS visibility_scope,
        NULLIF(btrim(mc.provenance->>'sensitivity_class'), '') AS top_sensitivity_class,
        NULLIF(btrim(mc.provenance#>>'{stage2_runtime,policy_and_scope_filter,sensitivity_class}'), '') AS recorded_sensitivity_class,
        NULLIF(btrim(mc.provenance#>>'{auto_extract_source_policy,sensitivity_class}'), '') AS source_sensitivity_class,
        COALESCE(
            NULLIF(btrim(mc.provenance->>'sensitivity_class'), ''),
            NULLIF(btrim(mc.provenance#>>'{stage2_runtime,policy_and_scope_filter,sensitivity_class}'), ''),
            NULLIF(btrim(mc.provenance#>>'{auto_extract_source_policy,sensitivity_class}'), '')
        ) AS sensitivity_class,
        mc.provenance#>>'{stage2_runtime,policy_and_scope_filter,scope_allowed}' AS scope_allowed_text,
        COALESCE(
            NULLIF(btrim(mc.provenance->>'owner_agent_code'), ''),
            NULLIF(btrim(mc.provenance#>>'{stage2_runtime,policy_and_scope_filter,owner_agent_code}'), ''),
            NULLIF(btrim(mc.provenance#>>'{auto_extract_source_policy,owner_agent_code}'), '')
        ) AS owner_agent_code,
        COALESCE(
            NULLIF(btrim(mc.provenance->>'owner_agent_id'), ''),
            NULLIF(btrim(mc.provenance#>>'{stage2_runtime,policy_and_scope_filter,owner_agent_id}'), ''),
            NULLIF(btrim(mc.provenance#>>'{auto_extract_source_policy,owner_agent_id}'), '')
        ) AS owner_agent_id,
        COALESCE(
            NULLIF(btrim(mc.provenance->>'team_code'), ''),
            NULLIF(btrim(mc.provenance#>>'{auto_extract_source_policy,team_code}'), '')
        ) AS team_code,
        COALESCE(
            NULLIF(btrim(mc.provenance->>'team_id'), ''),
            NULLIF(btrim(mc.provenance#>>'{auto_extract_source_policy,team_id}'), '')
        ) AS team_id,
        COALESCE(
            NULLIF(btrim(mc.provenance->>'source_project_code'), ''),
            NULLIF(btrim(mc.provenance#>>'{stage2_runtime,policy_and_scope_filter,source_project_code}'), ''),
            NULLIF(btrim(mc.provenance#>>'{auto_extract_source_policy,source_project_code}'), '')
        ) AS source_project_code,
        COALESCE(
            NULLIF(btrim(mc.provenance->>'import_packet_id'), ''),
            NULLIF(btrim(mc.provenance#>>'{stage2_runtime,policy_and_scope_filter,import_packet_id}'), ''),
            NULLIF(btrim(mc.provenance#>>'{auto_extract_source_policy,import_packet_id}'), '')
        ) AS import_packet_id
) AS memory_policy
"#;

/// One admission predicate for every memory-card read lane. Local scopes are
/// constrained by project/workspace/owner/team. Cross-project, global and
/// imported scopes additionally require an explicit role/team-aware read grant.
pub(crate) const MEMORY_CARD_READ_ADMISSION_PREDICATE: &str = r#"
EXISTS (
    SELECT 1
    FROM ami.agents caller
    WHERE caller.code = request.principal_code
      AND caller.status = 'active'
      AND caller.workspace_id = p.workspace_id
      AND request.principal_code IS NOT NULL
      AND mc.project_id = request.project_id
      AND mc.namespace_id = request.namespace_id
      AND p.project_id = request.project_id
      AND p.status = 'active'
      AND n.namespace_id = request.namespace_id
      AND n.project_id = p.project_id
      AND (
          request.at_epoch_ms IS NOT NULL
          OR (mc.status = 'active' AND mc.truth_state = 'current')
      )
      AND mc.verification_state <> 'quarantined'
      AND memory_policy.scope_allowed_text = 'true'
      AND memory_policy.visibility_scope IN (
          'agent_private',
          'team_shared',
          'project_shared',
          'cross_project_linked',
          'org_global',
          'imported'
      )
      AND memory_policy.sensitivity_class IN (
          'public',
          'internal',
          'confidential',
          'restricted',
          'secret'
      )
      AND (
          memory_policy.top_visibility_scope IS NULL
          OR memory_policy.recorded_visibility_scope IS NULL
          OR memory_policy.top_visibility_scope = memory_policy.recorded_visibility_scope
      )
      AND (
          memory_policy.top_sensitivity_class IS NULL
          OR memory_policy.recorded_sensitivity_class IS NULL
          OR memory_policy.top_sensitivity_class = memory_policy.recorded_sensitivity_class
      )
      AND (
          memory_policy.source_sensitivity_class IS NULL
          OR CASE memory_policy.source_sensitivity_class
              WHEN 'public' THEN 0
              WHEN 'internal' THEN 1
              WHEN 'confidential' THEN 2
              WHEN 'restricted' THEN 3
              WHEN 'secret' THEN 4
              ELSE 99
          END
          <=
          CASE memory_policy.sensitivity_class
              WHEN 'public' THEN 0
              WHEN 'internal' THEN 1
              WHEN 'confidential' THEN 2
              WHEN 'restricted' THEN 3
              WHEN 'secret' THEN 4
              ELSE -1
          END
      )
      AND (
          memory_policy.source_visibility_scope IS NULL
          OR CASE memory_policy.source_visibility_scope
              WHEN 'agent_private' THEN memory_policy.visibility_scope = 'agent_private'
              WHEN 'team_shared' THEN memory_policy.visibility_scope IN ('agent_private', 'team_shared')
              WHEN 'project_shared' THEN memory_policy.visibility_scope IN ('agent_private', 'team_shared', 'project_shared')
              WHEN 'cross_project_linked' THEN memory_policy.visibility_scope IN ('agent_private', 'team_shared', 'project_shared', 'cross_project_linked')
              WHEN 'org_global' THEN memory_policy.visibility_scope IN ('agent_private', 'team_shared', 'project_shared', 'cross_project_linked', 'org_global')
              WHEN 'imported' THEN
                  memory_policy.visibility_scope = 'imported'
                  OR (
                      memory_policy.import_packet_id IS NOT NULL
                      AND EXISTS (
                          SELECT 1
                          FROM ami.import_packets promoted_packet
                          WHERE promoted_packet.import_packet_id::text = memory_policy.import_packet_id
                            AND promoted_packet.target_project_id = p.project_id
                            AND promoted_packet.status = 'verified'
                            AND (
                                memory_policy.source_project_code IS NULL
                                OR EXISTS (
                                    SELECT 1 FROM ami.projects source_project
                                    WHERE source_project.code = memory_policy.source_project_code
                                      AND source_project.project_id = promoted_packet.source_project_id
                                )
                            )
                      )
                  )
              ELSE FALSE
          END
      )
      AND CASE p.visibility_scope
          WHEN 'agent_private' THEN memory_policy.visibility_scope = 'agent_private'
          WHEN 'team_shared' THEN memory_policy.visibility_scope IN ('agent_private', 'team_shared')
          WHEN 'project_shared' THEN memory_policy.visibility_scope IN ('agent_private', 'team_shared', 'project_shared', 'imported')
          WHEN 'cross_project_linked' THEN memory_policy.visibility_scope IN ('agent_private', 'team_shared', 'project_shared', 'cross_project_linked', 'imported')
          WHEN 'org_global' THEN memory_policy.visibility_scope IN ('agent_private', 'team_shared', 'project_shared', 'cross_project_linked', 'org_global', 'imported')
          WHEN 'imported' THEN memory_policy.visibility_scope = 'imported'
          ELSE FALSE
      END
      AND (
          memory_policy.visibility_scope <> 'agent_private'
          OR (
              (memory_policy.owner_agent_code IS NOT NULL OR memory_policy.owner_agent_id IS NOT NULL)
              AND (memory_policy.owner_agent_code IS NULL OR memory_policy.owner_agent_code = caller.code)
              AND (memory_policy.owner_agent_id IS NULL OR memory_policy.owner_agent_id = caller.agent_id::text)
          )
      )
      AND (
          memory_policy.visibility_scope <> 'team_shared'
          OR (
              caller.team_id IS NOT NULL
              AND EXISTS (
                  SELECT 1 FROM ami.teams active_team
                  WHERE active_team.team_id = caller.team_id
                    AND active_team.workspace_id = caller.workspace_id
                    AND active_team.status = 'active'
              )
              AND (memory_policy.team_id IS NULL OR memory_policy.team_id = caller.team_id::text)
              AND (
                  memory_policy.team_code IS NULL
                  OR memory_policy.team_code = (
                      SELECT caller_team.code FROM ami.teams caller_team
                      WHERE caller_team.team_id = caller.team_id
                  )
              )
              AND (
                  memory_policy.team_id = caller.team_id::text
                  OR memory_policy.team_code = (
                      SELECT caller_team.code FROM ami.teams caller_team
                      WHERE caller_team.team_id = caller.team_id
                  )
                  OR EXISTS (
                      SELECT 1
                      FROM ami.agents owner_agent
                      WHERE owner_agent.status = 'active'
                        AND owner_agent.team_id = caller.team_id
                        AND (memory_policy.owner_agent_id IS NULL OR owner_agent.agent_id::text = memory_policy.owner_agent_id)
                        AND (memory_policy.owner_agent_code IS NULL OR owner_agent.code = memory_policy.owner_agent_code)
                        AND (memory_policy.owner_agent_id IS NOT NULL OR memory_policy.owner_agent_code IS NOT NULL)
                  )
              )
              AND (
                  memory_policy.owner_agent_id IS NULL
                  AND memory_policy.owner_agent_code IS NULL
                  OR EXISTS (
                      SELECT 1
                      FROM ami.agents owner_agent
                      WHERE owner_agent.status = 'active'
                        AND owner_agent.team_id = caller.team_id
                        AND (memory_policy.owner_agent_id IS NULL OR owner_agent.agent_id::text = memory_policy.owner_agent_id)
                        AND (memory_policy.owner_agent_code IS NULL OR owner_agent.code = memory_policy.owner_agent_code)
                  )
              )
          )
      )
      AND (
          memory_policy.visibility_scope <> 'cross_project_linked'
          OR memory_policy.source_project_code IS NULL
          OR memory_policy.source_project_code = p.code
          OR EXISTS (
              SELECT 1
              FROM ami.projects source_project
              JOIN ami.project_relations relation
                ON relation.source_project_id = source_project.project_id
              WHERE source_project.code = memory_policy.source_project_code
                AND relation.target_project_id = p.project_id
                AND relation.relation_status = 'active'
                AND relation.visibility_scope = 'cross_project_linked'
                AND relation.access_mode IN ('local_plus_related', 'explicit_foreign')
                AND relation.requires_approval = FALSE
          )
      )
      AND (
          memory_policy.visibility_scope <> 'imported'
          OR (
              memory_policy.import_packet_id IS NOT NULL
              AND EXISTS (
                  SELECT 1
                  FROM ami.import_packets import_packet
                  WHERE import_packet.import_packet_id::text = memory_policy.import_packet_id
                    AND import_packet.target_project_id = p.project_id
                    AND import_packet.status IN ('verified', 'borrowed_unverified')
                    AND (
                        memory_policy.source_project_code IS NULL
                        OR EXISTS (
                            SELECT 1
                            FROM ami.projects source_project
                            WHERE source_project.code = memory_policy.source_project_code
                              AND source_project.project_id = import_packet.source_project_id
                        )
                    )
              )
          )
      )
      AND (
          memory_policy.sensitivity_class IN ('public', 'internal')
          OR
          CASE COALESCE(caller.metadata->>'sensitivity_clearance', 'internal')
              WHEN 'public' THEN 0
              WHEN 'internal' THEN 1
              WHEN 'confidential' THEN 2
              WHEN 'restricted' THEN 3
              WHEN 'secret' THEN 4
              ELSE -1
          END
          >=
          CASE memory_policy.sensitivity_class
              WHEN 'public' THEN 0
              WHEN 'internal' THEN 1
              WHEN 'confidential' THEN 2
              WHEN 'restricted' THEN 3
              WHEN 'secret' THEN 4
              ELSE 99
          END
      )
      AND (
          memory_policy.visibility_scope IN ('agent_private', 'team_shared', 'project_shared')
          OR (
              memory_policy.visibility_scope IN ('cross_project_linked', 'org_global', 'imported')
              AND (
                  SELECT access_policy.can_read
                  FROM ami.access_policies access_policy
                  WHERE access_policy.workspace_id = caller.workspace_id
                    AND access_policy.object_class = 'fact'
                    AND access_policy.scope_type = memory_policy.visibility_scope
                    AND access_policy.status = 'active'
                    AND (access_policy.project_id = p.project_id OR access_policy.project_id IS NULL)
                    AND (access_policy.team_id IS NULL OR access_policy.team_id = caller.team_id)
                    AND (access_policy.team_id IS NULL OR EXISTS (
                        SELECT 1 FROM ami.teams active_policy_team
                        WHERE active_policy_team.team_id = access_policy.team_id
                          AND active_policy_team.workspace_id = caller.workspace_id
                          AND active_policy_team.status = 'active'
                    ))
                    AND (access_policy.role_id IS NULL OR access_policy.role_id = caller.role_id)
                    AND (access_policy.role_id IS NULL OR EXISTS (
                        SELECT 1 FROM ami.agent_roles active_policy_role
                        WHERE active_policy_role.role_id = access_policy.role_id
                          AND active_policy_role.workspace_id = caller.workspace_id
                          AND active_policy_role.status = 'active'
                    ))
                  ORDER BY
                    (access_policy.project_id IS NOT NULL) DESC,
                    (
                        CASE WHEN access_policy.team_id IS NOT NULL THEN 1 ELSE 0 END
                        + CASE WHEN access_policy.role_id IS NOT NULL THEN 1 ELSE 0 END
                    ) DESC,
                    access_policy.precedence DESC,
                    access_policy.created_at DESC
                  LIMIT 1
              ) IS TRUE
          )
      )
)
"#;

/// Canonical policy projection for raw memory-item retrieval. Unknown or
/// missing item kinds are denied by MEMORY_ITEM_READ_ADMISSION_PREDICATE.
pub(crate) const MEMORY_ITEM_POLICY_LATERAL_SQL: &str = r#"
CROSS JOIN LATERAL (
    SELECT
        COALESCE(NULLIF(btrim(to_jsonb(mi)->>'visibility_scope'), ''), NULLIF(btrim((to_jsonb(mi)->'metadata')->>'visibility_scope'), '')) AS visibility_scope,
        COALESCE(NULLIF(btrim(to_jsonb(mi)->>'sensitivity_class'), ''), NULLIF(btrim((to_jsonb(mi)->'metadata')->>'sensitivity_class'), '')) AS sensitivity_class,
        NULLIF(btrim((to_jsonb(mi)->'metadata')->>'visibility_scope'), '') AS top_visibility_scope,
        NULLIF(btrim((to_jsonb(mi)->'metadata')#>>'{stage2_runtime,policy_and_scope_filter,visibility_scope}'), '') AS recorded_visibility_scope,
        NULLIF(btrim((to_jsonb(mi)->'metadata')#>>'{auto_extract_source_policy,visibility_scope}'), '') AS source_visibility_scope,
        NULLIF(btrim((to_jsonb(mi)->'metadata')->>'sensitivity_class'), '') AS top_sensitivity_class,
        NULLIF(btrim((to_jsonb(mi)->'metadata')#>>'{stage2_runtime,policy_and_scope_filter,sensitivity_class}'), '') AS recorded_sensitivity_class,
        NULLIF(btrim((to_jsonb(mi)->'metadata')#>>'{auto_extract_source_policy,sensitivity_class}'), '') AS source_sensitivity_class,
        (to_jsonb(mi)->'metadata')#>>'{stage2_runtime,policy_and_scope_filter,scope_allowed}' AS scope_allowed_text,
        COALESCE(
            NULLIF(btrim(to_jsonb(mi)->>'owner_agent_id'), ''),
            NULLIF(btrim((to_jsonb(mi)->'metadata')->>'owner_agent_id'), ''),
            NULLIF(btrim((to_jsonb(mi)->'metadata')#>>'{stage2_runtime,policy_and_scope_filter,owner_agent_id}'), ''),
            NULLIF(btrim((to_jsonb(mi)->'metadata')#>>'{auto_extract_source_policy,owner_agent_id}'), '')
        ) AS owner_agent_id,
        COALESCE(
            NULLIF(btrim((to_jsonb(mi)->'metadata')->>'owner_agent_code'), ''),
            NULLIF(btrim((to_jsonb(mi)->'metadata')#>>'{stage2_runtime,policy_and_scope_filter,owner_agent_code}'), ''),
            NULLIF(btrim((to_jsonb(mi)->'metadata')#>>'{auto_extract_source_policy,owner_agent_code}'), '')
        ) AS owner_agent_code,
        COALESCE(
            NULLIF(btrim((to_jsonb(mi)->'metadata')->>'team_code'), ''),
            NULLIF(btrim((to_jsonb(mi)->'metadata')#>>'{auto_extract_source_policy,team_code}'), '')
        ) AS team_code,
        COALESCE(
            NULLIF(btrim((to_jsonb(mi)->'metadata')->>'team_id'), ''),
            NULLIF(btrim((to_jsonb(mi)->'metadata')#>>'{auto_extract_source_policy,team_id}'), '')
        ) AS team_id,
        COALESCE(
            NULLIF(btrim((to_jsonb(mi)->'metadata')->>'source_project_code'), ''),
            (SELECT source_project.code
             FROM ami.projects source_project
             WHERE source_project.project_id::text = COALESCE(
                 NULLIF(btrim(to_jsonb(mi)->>'source_project_id'), ''),
                 NULLIF(btrim((to_jsonb(mi)->'metadata')->>'source_project_id'), '')
             ))
        ) AS source_project_code,
        COALESCE(
            NULLIF(btrim(to_jsonb(mi)->>'source_project_id'), ''),
            NULLIF(btrim((to_jsonb(mi)->'metadata')->>'source_project_id'), '')
        ) AS source_project_id,
        COALESCE(
            NULLIF(btrim(to_jsonb(mi)->>'import_packet_id'), ''),
            NULLIF(btrim((to_jsonb(mi)->'metadata')->>'import_packet_id'), ''),
            NULLIF(btrim((to_jsonb(mi)->'metadata')#>>'{stage2_runtime,policy_and_scope_filter,import_packet_id}'), ''),
            NULLIF(btrim((to_jsonb(mi)->'metadata')#>>'{auto_extract_source_policy,import_packet_id}'), '')
        ) AS import_packet_id
) AS item_policy
"#;

/// Item-level admission for raw-evidence content, temporal counts, and
/// exclusion diagnostics. It is applied in SQL before ranking, LIMIT, or
/// aggregation so denied items cannot leak either payloads or metadata.
pub(crate) const MEMORY_ITEM_READ_ADMISSION_PREDICATE: &str = r#"
EXISTS (
    SELECT 1
    FROM ami.agents caller
    WHERE caller.code = request.principal_code
      AND caller.status = 'active'
      AND caller.workspace_id = p.workspace_id
      AND mi.project_id = request.project_id
      AND mi.namespace_id = request.namespace_id
      AND p.project_id = request.project_id
      AND p.status = 'active'
      AND n.namespace_id = request.namespace_id
      AND n.project_id = p.project_id
      AND CASE mi.item_kind
          WHEN 'task' THEN 'task'
          WHEN 'fact' THEN 'fact'
          WHEN 'artifact' THEN 'artifact'
          WHEN 'policy' THEN 'policy'
          WHEN 'skill' THEN 'procedure'
          WHEN 'restore_pack' THEN 'raw_log'
          ELSE NULL
      END IS NOT NULL
      AND item_policy.visibility_scope IN (
          'agent_private', 'team_shared', 'project_shared',
          'cross_project_linked', 'org_global', 'imported'
      )
      AND item_policy.sensitivity_class IN (
          'public', 'internal', 'confidential', 'restricted', 'secret'
      )
      AND (
          item_policy.top_visibility_scope IS NULL
          OR item_policy.top_visibility_scope = item_policy.visibility_scope
      )
      AND (
          item_policy.recorded_visibility_scope IS NULL
          OR item_policy.recorded_visibility_scope = item_policy.visibility_scope
      )
      AND (
          item_policy.top_sensitivity_class IS NULL
          OR item_policy.top_sensitivity_class = item_policy.sensitivity_class
      )
      AND (
          item_policy.recorded_sensitivity_class IS NULL
          OR item_policy.recorded_sensitivity_class = item_policy.sensitivity_class
      )
      AND (
          item_policy.scope_allowed_text IS DISTINCT FROM 'false'
      )
      AND (
          mi.derivation_kind NOT IN ('extract', 'summary', 'merge')
          OR item_policy.scope_allowed_text = 'true'
      )
      AND (
          item_policy.source_visibility_scope IS NULL
          OR (
              item_policy.source_visibility_scope = 'agent_private'
              AND item_policy.visibility_scope = 'agent_private'
          )
          OR (
              item_policy.source_visibility_scope = 'team_shared'
              AND item_policy.visibility_scope IN ('team_shared', 'agent_private')
          )
          OR (
              item_policy.source_visibility_scope = 'project_shared'
              AND item_policy.visibility_scope IN ('project_shared', 'team_shared', 'agent_private')
          )
          OR (
              item_policy.source_visibility_scope = 'cross_project_linked'
              AND item_policy.visibility_scope IN (
                  'cross_project_linked', 'project_shared', 'team_shared', 'agent_private'
              )
          )
          OR (
              item_policy.source_visibility_scope = 'org_global'
              AND item_policy.visibility_scope IN (
                  'org_global', 'cross_project_linked', 'project_shared', 'team_shared', 'agent_private'
              )
          )
          OR (
              item_policy.source_visibility_scope = 'imported'
              AND item_policy.visibility_scope = 'imported'
          )
      )
      AND (
          item_policy.source_sensitivity_class IS NULL
          OR CASE item_policy.source_sensitivity_class
              WHEN 'public' THEN 0
              WHEN 'internal' THEN 1
              WHEN 'confidential' THEN 2
              WHEN 'restricted' THEN 3
              WHEN 'secret' THEN 4
              ELSE 99
          END
          <= CASE item_policy.sensitivity_class
              WHEN 'public' THEN 0
              WHEN 'internal' THEN 1
              WHEN 'confidential' THEN 2
              WHEN 'restricted' THEN 3
              WHEN 'secret' THEN 4
              ELSE -1
          END
      )
      AND CASE p.visibility_scope
          WHEN 'agent_private' THEN item_policy.visibility_scope = 'agent_private'
          WHEN 'team_shared' THEN item_policy.visibility_scope IN ('agent_private', 'team_shared')
          WHEN 'project_shared' THEN item_policy.visibility_scope IN (
              'agent_private', 'team_shared', 'project_shared', 'imported'
          )
          WHEN 'cross_project_linked' THEN item_policy.visibility_scope IN (
              'agent_private', 'team_shared', 'project_shared', 'cross_project_linked', 'imported'
          )
          WHEN 'org_global' THEN item_policy.visibility_scope IN (
              'agent_private', 'team_shared', 'project_shared', 'cross_project_linked', 'org_global', 'imported'
          )
          WHEN 'imported' THEN item_policy.visibility_scope = 'imported'
          ELSE FALSE
      END
      AND (
          item_policy.visibility_scope <> 'agent_private'
          OR (
              (item_policy.owner_agent_code IS NOT NULL OR item_policy.owner_agent_id IS NOT NULL)
              AND (item_policy.owner_agent_code IS NULL OR item_policy.owner_agent_code = caller.code)
              AND (item_policy.owner_agent_id IS NULL OR item_policy.owner_agent_id = caller.agent_id::text)
          )
      )
      AND (
          item_policy.visibility_scope <> 'team_shared'
          OR (
              caller.team_id IS NOT NULL
              AND EXISTS (
                  SELECT 1 FROM ami.teams active_team
                  WHERE active_team.team_id = caller.team_id
                    AND active_team.workspace_id = caller.workspace_id
                    AND active_team.status = 'active'
              )
              AND (item_policy.team_id IS NULL OR item_policy.team_id = caller.team_id::text)
              AND (
                  item_policy.team_code IS NULL
                  OR item_policy.team_code = (
                      SELECT caller_team.code FROM ami.teams caller_team
                      WHERE caller_team.team_id = caller.team_id
                  )
              )
              AND (
                  item_policy.team_id = caller.team_id::text
                  OR item_policy.team_code = (
                      SELECT caller_team.code FROM ami.teams caller_team
                      WHERE caller_team.team_id = caller.team_id
                  )
                  OR EXISTS (
                      SELECT 1
                      FROM ami.agents owner_agent
                      WHERE owner_agent.status = 'active'
                        AND owner_agent.team_id = caller.team_id
                        AND (item_policy.owner_agent_id IS NULL OR owner_agent.agent_id::text = item_policy.owner_agent_id)
                        AND (item_policy.owner_agent_code IS NULL OR owner_agent.code = item_policy.owner_agent_code)
                        AND (item_policy.owner_agent_id IS NOT NULL OR item_policy.owner_agent_code IS NOT NULL)
                  )
              )
              AND (
                  (item_policy.owner_agent_id IS NULL AND item_policy.owner_agent_code IS NULL)
                  OR EXISTS (
                      SELECT 1
                      FROM ami.agents owner_agent
                      WHERE owner_agent.status = 'active'
                        AND owner_agent.team_id = caller.team_id
                        AND (item_policy.owner_agent_id IS NULL OR owner_agent.agent_id::text = item_policy.owner_agent_id)
                        AND (item_policy.owner_agent_code IS NULL OR owner_agent.code = item_policy.owner_agent_code)
                  )
              )
          )
      )
      AND (
          item_policy.visibility_scope <> 'cross_project_linked'
          OR (
              item_policy.source_project_code IS NOT NULL
              AND (
                  item_policy.source_project_code = p.code
                  OR EXISTS (
                      SELECT 1
                      FROM ami.projects source_project
                      JOIN ami.project_relations relation
                        ON relation.source_project_id = source_project.project_id
                      WHERE source_project.code = item_policy.source_project_code
                        AND relation.target_project_id = p.project_id
                        AND relation.relation_status = 'active'
                        AND relation.visibility_scope = 'cross_project_linked'
                        AND relation.access_mode IN ('local_plus_related', 'explicit_foreign')
                        AND relation.requires_approval = FALSE
                  )
              )
          )
      )
      AND (
          item_policy.visibility_scope <> 'imported'
          OR (
              item_policy.import_packet_id IS NOT NULL
              AND EXISTS (
                  SELECT 1
                  FROM ami.import_packets import_packet
                  WHERE import_packet.import_packet_id::text = item_policy.import_packet_id
                    AND import_packet.target_project_id = p.project_id
                    AND import_packet.status IN ('verified', 'borrowed_unverified')
                    AND (
                        item_policy.source_project_code IS NULL
                        OR EXISTS (
                            SELECT 1
                            FROM ami.projects source_project
                            WHERE source_project.code = item_policy.source_project_code
                              AND source_project.project_id = import_packet.source_project_id
                        )
                    )
              )
          )
      )
      AND (
          item_policy.sensitivity_class IN ('public', 'internal')
          OR CASE COALESCE(caller.metadata->>'sensitivity_clearance', 'internal')
              WHEN 'public' THEN 0
              WHEN 'internal' THEN 1
              WHEN 'confidential' THEN 2
              WHEN 'restricted' THEN 3
              WHEN 'secret' THEN 4
              ELSE -1
          END >= CASE item_policy.sensitivity_class
              WHEN 'public' THEN 0
              WHEN 'internal' THEN 1
              WHEN 'confidential' THEN 2
              WHEN 'restricted' THEN 3
              WHEN 'secret' THEN 4
              ELSE 99
          END
      )
      AND (
          request.at_epoch_ms IS NOT NULL
          OR (
              mi.truth_state NOT IN ('superseded', 'retracted')
              AND mi.consolidation_status NOT IN ('pruned', 'compacted')
          )
      )
      AND (to_jsonb(mi)->>'status') IS DISTINCT FROM 'quarantined'
      AND mi.verification_state <> 'quarantined'
      AND mi.trust_state NOT IN ('quarantined', 'disputed')
      AND (
          item_policy.visibility_scope IN ('agent_private', 'team_shared', 'project_shared')
          OR (
              item_policy.visibility_scope IN ('cross_project_linked', 'org_global', 'imported')
              AND (
                  SELECT access_policy.can_read
                  FROM ami.access_policies access_policy
                  WHERE access_policy.workspace_id = caller.workspace_id
                    AND access_policy.object_class = CASE mi.item_kind
                        WHEN 'task' THEN 'task'
                        WHEN 'fact' THEN 'fact'
                        WHEN 'artifact' THEN 'artifact'
                        WHEN 'policy' THEN 'policy'
                        WHEN 'skill' THEN 'procedure'
                        WHEN 'restore_pack' THEN 'raw_log'
                        ELSE NULL
                    END
                    AND access_policy.scope_type = item_policy.visibility_scope
                    AND access_policy.status = 'active'
                    AND (access_policy.project_id = p.project_id OR access_policy.project_id IS NULL)
                    AND (access_policy.team_id IS NULL OR access_policy.team_id = caller.team_id)
                    AND (access_policy.team_id IS NULL OR EXISTS (
                        SELECT 1 FROM ami.teams active_policy_team
                        WHERE active_policy_team.team_id = access_policy.team_id
                          AND active_policy_team.workspace_id = caller.workspace_id
                          AND active_policy_team.status = 'active'
                    ))
                    AND (access_policy.role_id IS NULL OR access_policy.role_id = caller.role_id)
                    AND (access_policy.role_id IS NULL OR EXISTS (
                        SELECT 1 FROM ami.agent_roles active_policy_role
                        WHERE active_policy_role.role_id = access_policy.role_id
                          AND active_policy_role.workspace_id = caller.workspace_id
                          AND active_policy_role.status = 'active'
                    ))
                  ORDER BY
                    (access_policy.project_id IS NOT NULL) DESC,
                    (
                        CASE WHEN access_policy.team_id IS NOT NULL THEN 1 ELSE 0 END
                        + CASE WHEN access_policy.role_id IS NOT NULL THEN 1 ELSE 0 END
                    ) DESC,
                    access_policy.precedence DESC,
                    access_policy.created_at DESC
                  LIMIT 1
              ) IS TRUE
          )
      )
)
"#;

pub async fn memory_card_read_allowed(
    client: &Client,
    principal_code: &str,
    project_id: Uuid,
    namespace_id: Uuid,
    memory_card_id: Uuid,
) -> Result<bool> {
    if principal_code.trim().is_empty() {
        return Ok(false);
    }
    let query = format!(
        r#"
        WITH request AS (
            SELECT $1::uuid AS project_id, $2::uuid AS namespace_id, $3::text AS principal_code, NULL::bigint AS at_epoch_ms
        )
        SELECT EXISTS (
            SELECT 1
            FROM ami.memory_cards mc
            JOIN ami.projects p ON p.project_id = mc.project_id
            JOIN ami.namespaces n ON n.namespace_id = mc.namespace_id
            CROSS JOIN request
            {policy_lateral}
            WHERE mc.memory_card_id = $4
              AND {admission}
        )
        "#,
        policy_lateral = MEMORY_CARD_POLICY_LATERAL_SQL,
        admission = MEMORY_CARD_READ_ADMISSION_PREDICATE,
    );
    let row = client
        .query_one(
            &query,
            &[&project_id, &namespace_id, &principal_code, &memory_card_id],
        )
        .await
        .context("failed to evaluate memory-card read admission")?;
    Ok(row.get(0))
}

#[cfg(test)]
mod tests {
    use super::{
        MEMORY_CARD_DELETE_AUTHORITY_PREDICATE, MEMORY_CARD_POLICY_LATERAL_SQL,
        MEMORY_CARD_READ_ADMISSION_PREDICATE,
    };

    #[test]
    fn memory_principal_codes_are_canonical_and_bounded() {
        assert_eq!(
            super::validate_memory_principal_code("amai-mcp-v1-vscode").unwrap(),
            "amai-mcp-v1-vscode"
        );
        for invalid in [
            "",
            " Amai",
            "AMAI",
            "agent code",
            "agent\ncode",
            &"a".repeat(129),
        ] {
            assert!(
                super::validate_memory_principal_code(invalid).is_err(),
                "principal code must reject non-canonical value {invalid:?}"
            );
        }
    }

    #[test]
    fn memory_read_admission_is_fail_closed_for_identity_policy_and_provenance() {
        for required in [
            "caller.status = 'active'",
            "caller.workspace_id = p.workspace_id",
            "memory_policy.scope_allowed_text = 'true'",
            "memory_policy.sensitivity_class IN",
            "owner_agent_id",
            "caller.team_id IS NOT NULL",
            "access_policy.role_id IS NULL OR access_policy.role_id = caller.role_id",
            "access_policy.team_id IS NULL OR access_policy.team_id = caller.team_id",
            "access_policy.status = 'active'",
            "import_packet.status IN ('verified', 'borrowed_unverified')",
        ] {
            assert!(
                MEMORY_CARD_READ_ADMISSION_PREDICATE.contains(required),
                "read admission predicate missing required guard: {required}"
            );
        }
        assert!(MEMORY_CARD_READ_ADMISSION_PREDICATE.contains("active_team.status = 'active'"));
        assert!(
            MEMORY_CARD_READ_ADMISSION_PREDICATE.contains("active_policy_team.status = 'active'")
        );
        assert!(
            MEMORY_CARD_READ_ADMISSION_PREDICATE.contains("active_policy_role.status = 'active'")
        );
        assert!(
            MEMORY_CARD_DELETE_AUTHORITY_PREDICATE.contains("active_policy_team.status = 'active'")
        );
        assert!(
            MEMORY_CARD_DELETE_AUTHORITY_PREDICATE.contains("active_policy_role.status = 'active'")
        );
        assert!(MEMORY_CARD_POLICY_LATERAL_SQL.contains("scope_allowed_text"));
        assert!(MEMORY_CARD_POLICY_LATERAL_SQL.contains("sensitivity_class"));
    }
}

/// Write admission for MCP-created memory cards. Local project scopes retain
/// their existing workspace semantics; cross-project/global scopes require an
/// explicit role/team-aware can_write grant, and imported/quarantine scopes are
/// reserved for controlled transfer/quarantine workflows.
pub async fn memory_principal_can_write_scope(
    client: &Client,
    principal_code: &str,
    project_id: Uuid,
    namespace_id: Uuid,
) -> Result<bool> {
    if principal_code.trim().is_empty() {
        return Ok(false);
    }
    let row = client
        .query_one(
            r#"
            SELECT EXISTS (
                SELECT 1
                FROM ami.agents caller
                JOIN ami.projects p ON p.workspace_id = caller.workspace_id
                JOIN ami.namespaces n ON n.project_id = p.project_id
                WHERE caller.code = $1
                  AND caller.status = 'active'
                  AND p.project_id = $2
                  AND p.status = 'active'
                  AND n.namespace_id = $3
                  AND CASE p.visibility_scope
                      WHEN 'agent_private' THEN TRUE
                      WHEN 'team_shared' THEN (
                          caller.team_id IS NOT NULL
                          AND EXISTS (
                              SELECT 1 FROM ami.teams active_team
                              WHERE active_team.team_id = caller.team_id
                                AND active_team.workspace_id = caller.workspace_id
                                AND active_team.status = 'active'
                          )
                      )
                      WHEN 'project_shared' THEN TRUE
                      WHEN 'cross_project_linked' THEN (
                          SELECT access_policy.can_write
                          FROM ami.access_policies access_policy
                          WHERE access_policy.workspace_id = caller.workspace_id
                            AND access_policy.object_class = 'fact'
                            AND access_policy.scope_type = p.visibility_scope
                            AND access_policy.status = 'active'
                            AND (access_policy.project_id = p.project_id OR access_policy.project_id IS NULL)
                            AND (access_policy.team_id IS NULL OR access_policy.team_id = caller.team_id)
                            AND (access_policy.team_id IS NULL OR EXISTS (
                                SELECT 1 FROM ami.teams active_policy_team
                                WHERE active_policy_team.team_id = access_policy.team_id
                                  AND active_policy_team.workspace_id = caller.workspace_id
                                  AND active_policy_team.status = 'active'
                            ))
                            AND (access_policy.role_id IS NULL OR access_policy.role_id = caller.role_id)
                            AND (access_policy.role_id IS NULL OR EXISTS (
                                SELECT 1 FROM ami.agent_roles active_policy_role
                                WHERE active_policy_role.role_id = access_policy.role_id
                                  AND active_policy_role.workspace_id = caller.workspace_id
                                  AND active_policy_role.status = 'active'
                            ))
                          ORDER BY
                            (access_policy.project_id IS NOT NULL) DESC,
                            (
                                CASE WHEN access_policy.team_id IS NOT NULL THEN 1 ELSE 0 END
                                + CASE WHEN access_policy.role_id IS NOT NULL THEN 1 ELSE 0 END
                            ) DESC,
                            access_policy.precedence DESC,
                            access_policy.created_at DESC
                          LIMIT 1
                      ) IS TRUE
                      WHEN 'org_global' THEN (
                          SELECT access_policy.can_write
                          FROM ami.access_policies access_policy
                          WHERE access_policy.workspace_id = caller.workspace_id
                            AND access_policy.object_class = 'fact'
                            AND access_policy.scope_type = p.visibility_scope
                            AND access_policy.status = 'active'
                            AND (access_policy.project_id = p.project_id OR access_policy.project_id IS NULL)
                            AND (access_policy.team_id IS NULL OR access_policy.team_id = caller.team_id)
                            AND (access_policy.team_id IS NULL OR EXISTS (
                                SELECT 1 FROM ami.teams active_policy_team
                                WHERE active_policy_team.team_id = access_policy.team_id
                                  AND active_policy_team.workspace_id = caller.workspace_id
                                  AND active_policy_team.status = 'active'
                            ))
                            AND (access_policy.role_id IS NULL OR access_policy.role_id = caller.role_id)
                            AND (access_policy.role_id IS NULL OR EXISTS (
                                SELECT 1 FROM ami.agent_roles active_policy_role
                                WHERE active_policy_role.role_id = access_policy.role_id
                                  AND active_policy_role.workspace_id = caller.workspace_id
                                  AND active_policy_role.status = 'active'
                            ))
                          ORDER BY
                            (access_policy.project_id IS NOT NULL) DESC,
                            (
                                CASE WHEN access_policy.team_id IS NOT NULL THEN 1 ELSE 0 END
                                + CASE WHEN access_policy.role_id IS NOT NULL THEN 1 ELSE 0 END
                            ) DESC,
                            access_policy.precedence DESC,
                            access_policy.created_at DESC
                          LIMIT 1
                      ) IS TRUE
                      ELSE FALSE
                  END
            )
            "#,
            &[&principal_code, &project_id, &namespace_id],
        )
        .await
        .context("failed to evaluate memory-principal write admission")?;
    Ok(row.get(0))
}

/// Shared owner-or-most-specific-policy predicate for memory-card deletion admission.
const MEMORY_CARD_DELETE_AUTHORITY_PREDICATE: &str = r#"
EXISTS (
    SELECT 1
    FROM ami.agents deleter
    WHERE deleter.code = request.principal_code
      AND deleter.status = 'active'
      AND deleter.workspace_id = p.workspace_id
      AND (
          (
              (memory_policy.owner_agent_code IS NOT NULL OR memory_policy.owner_agent_id IS NOT NULL)
              AND (memory_policy.owner_agent_code IS NULL OR memory_policy.owner_agent_code = deleter.code)
              AND (memory_policy.owner_agent_id IS NULL OR memory_policy.owner_agent_id = deleter.agent_id::text)
          )
          OR (
              SELECT access_policy.can_delete
              FROM ami.access_policies access_policy
              WHERE access_policy.workspace_id = deleter.workspace_id
                AND access_policy.object_class = 'fact'
                AND access_policy.scope_type = memory_policy.visibility_scope
                AND access_policy.status = 'active'
                AND (access_policy.project_id = p.project_id OR access_policy.project_id IS NULL)
                AND (access_policy.team_id IS NULL OR access_policy.team_id = deleter.team_id)
                AND (access_policy.team_id IS NULL OR EXISTS (
                    SELECT 1 FROM ami.teams active_policy_team
                    WHERE active_policy_team.team_id = access_policy.team_id
                      AND active_policy_team.workspace_id = deleter.workspace_id
                      AND active_policy_team.status = 'active'
                ))
                AND (access_policy.role_id IS NULL OR access_policy.role_id = deleter.role_id)
                AND (access_policy.role_id IS NULL OR EXISTS (
                    SELECT 1 FROM ami.agent_roles active_policy_role
                    WHERE active_policy_role.role_id = access_policy.role_id
                      AND active_policy_role.workspace_id = deleter.workspace_id
                      AND active_policy_role.status = 'active'
                ))
              ORDER BY
                (access_policy.project_id IS NOT NULL) DESC,
                (
                    CASE WHEN access_policy.team_id IS NOT NULL THEN 1 ELSE 0 END
                    + CASE WHEN access_policy.role_id IS NOT NULL THEN 1 ELSE 0 END
                ) DESC,
                access_policy.precedence DESC,
                access_policy.created_at DESC
              LIMIT 1
          ) IS TRUE
      )
)
"#;

/// Test helper for exercising the shared delete-admission predicate independently.
#[cfg(test)]
pub async fn memory_card_delete_allowed(
    client: &Client,
    principal_code: &str,
    project_id: Uuid,
    namespace_id: Uuid,
    memory_card_id: Uuid,
) -> Result<bool> {
    if principal_code.trim().is_empty() {
        return Ok(false);
    }
    let query = format!(
        r#"
        WITH request AS (
            SELECT $1::uuid AS project_id, $2::uuid AS namespace_id, $3::text AS principal_code, NULL::bigint AS at_epoch_ms
        )
        SELECT EXISTS (
            SELECT 1
            FROM ami.memory_cards mc
            JOIN ami.projects p ON p.project_id = mc.project_id
            JOIN ami.namespaces n ON n.namespace_id = mc.namespace_id
            CROSS JOIN request
            {policy_lateral}
            WHERE mc.memory_card_id = $4
              AND {read_admission}
              AND {delete_admission}
        )
        "#,
        policy_lateral = MEMORY_CARD_POLICY_LATERAL_SQL,
        read_admission = MEMORY_CARD_READ_ADMISSION_PREDICATE,
        delete_admission = MEMORY_CARD_DELETE_AUTHORITY_PREDICATE,
    );
    let row = client
        .query_one(
            &query,
            &[&project_id, &namespace_id, &principal_code, &memory_card_id],
        )
        .await
        .context("failed to evaluate memory-card delete admission")?;
    Ok(row.get(0))
}

#[derive(Debug, Clone, Copy)]
pub enum MemoryCardForgetSource {
    Cli,
    Mcp,
}

impl MemoryCardForgetSource {
    fn as_str(self) -> &'static str {
        match self {
            Self::Cli => "cli_memory_forget",
            Self::Mcp => "mcp_memory_forget",
        }
    }
}

/// The single audited forget path for MCP and CLI callers. Identity registration,
/// project/namespace binding, read admission, and owner-or-can_delete admission all
/// fail closed before the card is transitioned to retracted/inactive.
pub async fn forget_memory_card_with_admission(
    client: &Client,
    principal_code: &str,
    project_code: &str,
    namespace_code: &str,
    memory_card_id: Uuid,
    reason: Option<&str>,
    source: MemoryCardForgetSource,
) -> Result<String> {
    let principal_code = validate_memory_principal_code(principal_code)?;
    match source {
        MemoryCardForgetSource::Cli => {
            let registered = ensure_cli_memory_principal(client).await?;
            if registered != principal_code {
                anyhow::bail!(
                    "memory access denied: CLI principal does not match the canonical registry"
                );
            }
        }
        MemoryCardForgetSource::Mcp => {
            ensure_mcp_memory_principal(client, &principal_code).await?;
        }
    }
    let project =
        super::postgres_project_namespace::get_project_by_code(client, project_code).await?;
    let namespace = super::postgres_project_namespace::get_namespace_by_code(
        client,
        project.project_id,
        namespace_code,
    )
    .await?;
    let reason = reason
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("user_requested_retraction")
        .chars()
        .take(500)
        .collect::<String>();
    retract_memory_card_atomically(
        client,
        &principal_code,
        project.project_id,
        namespace.namespace_id,
        memory_card_id,
        &reason,
        source,
    )
    .await
    .with_context(|| {
        format!("memory forget failed for {project_code}/{namespace_code}/{memory_card_id}")
    })?;
    Ok(reason)
}

async fn retract_memory_card_atomically(
    client: &Client,
    principal_code: &str,
    project_id: Uuid,
    namespace_id: Uuid,
    memory_card_id: Uuid,
    reason: &str,
    source: MemoryCardForgetSource,
) -> Result<()> {
    let now_epoch_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .context("system clock before unix epoch")?
        .as_millis() as i64;
    let query = format!(
        r#"
        WITH request AS (
            SELECT $1::uuid AS project_id, $2::uuid AS namespace_id,
                   $3::text AS principal_code, NULL::bigint AS at_epoch_ms
        ),
        authorized_card AS MATERIALIZED (
            SELECT mc.memory_card_id, mc.project_id, mc.namespace_id,
                   mc.truth_state, mc.verification_state, mc.status, mc.valid_to_epoch_ms
            FROM ami.memory_cards mc
            JOIN ami.projects p ON p.project_id = mc.project_id
            JOIN ami.namespaces n ON n.namespace_id = mc.namespace_id
            CROSS JOIN request
            {policy_lateral}
            WHERE mc.memory_card_id = $4
              AND {read_admission}
              AND {delete_admission}
            FOR UPDATE OF mc
        ),
        updated AS (
            UPDATE ami.memory_cards mc
            SET truth_state = 'retracted',
                status = 'inactive',
                last_verified_at_epoch_ms = $5,
                valid_to_epoch_ms = CASE
                    WHEN authorized_card.valid_to_epoch_ms IS NULL
                        THEN COALESCE(mc.valid_to_epoch_ms, $5)
                    ELSE mc.valid_to_epoch_ms
                END
            FROM authorized_card
            WHERE mc.memory_card_id = authorized_card.memory_card_id
              AND authorized_card.truth_state = 'current'
              AND authorized_card.status = 'active'
            RETURNING mc.memory_card_id
        ),
        audited AS (
            INSERT INTO ami.memory_card_transitions (
                project_id, namespace_id, memory_card_id,
                from_truth_state, to_truth_state,
                from_verification_state, to_verification_state,
                from_status, to_status, transition_reason, transition_source,
                recorded_at_epoch_ms, effective_at_epoch_ms
            )
            SELECT authorized_card.project_id, authorized_card.namespace_id,
                   authorized_card.memory_card_id,
                   authorized_card.truth_state, 'retracted',
                   authorized_card.verification_state, authorized_card.verification_state,
                   authorized_card.status, 'inactive', $6, $7, $5, $5
            FROM authorized_card
            JOIN updated ON updated.memory_card_id = authorized_card.memory_card_id
            WHERE authorized_card.truth_state IS DISTINCT FROM 'retracted'
               OR authorized_card.status IS DISTINCT FROM 'inactive'
            RETURNING memory_card_transition_id
        )
        SELECT
            (SELECT COUNT(*)::bigint FROM authorized_card) AS authorized_count,
            (SELECT COUNT(*)::bigint FROM updated) AS updated_count,
            (SELECT COUNT(*)::bigint FROM audited) AS audited_count
        "#,
        policy_lateral = MEMORY_CARD_POLICY_LATERAL_SQL,
        read_admission = MEMORY_CARD_READ_ADMISSION_PREDICATE,
        delete_admission = MEMORY_CARD_DELETE_AUTHORITY_PREDICATE,
    );
    let row = client
        .query_one(
            &query,
            &[
                &project_id,
                &namespace_id,
                &principal_code,
                &memory_card_id,
                &now_epoch_ms,
                &reason,
                &source.as_str(),
            ],
        )
        .await
        .context("failed to atomically authorize, retract, and audit memory card")?;
    let authorized_count: i64 = row.get("authorized_count");
    let updated_count: i64 = row.get("updated_count");
    let audited_count: i64 = row.get("audited_count");
    if authorized_count != 1 {
        anyhow::bail!(
            "memory forget denied: caller is not authorized for this active card in the requested scope"
        );
    }
    if updated_count != 1 || audited_count != 1 {
        anyhow::bail!(
            "memory forget failed closed: card state changed or the audited retraction transition was not materialized"
        );
    }
    Ok(())
}

#[cfg(test)]
mod mcp_principal_mode_tests {
    use super::parse_mcp_principal_mode;

    #[test]
    fn strict_mcp_principal_mode_requires_exact_opt_in() {
        assert_eq!(parse_mcp_principal_mode(Some("1")).unwrap(), true);
        assert_eq!(parse_mcp_principal_mode(None).unwrap(), false);
        assert_eq!(parse_mcp_principal_mode(Some("")).unwrap(), false);
        assert_eq!(parse_mcp_principal_mode(Some("0")).unwrap(), false);
        assert!(parse_mcp_principal_mode(Some("true")).is_err());
        assert!(parse_mcp_principal_mode(Some("yes")).is_err());
        assert!(parse_mcp_principal_mode(Some(" 1")).is_err());
    }
}
