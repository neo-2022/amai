use super::*;

pub async fn connect_admin(cfg: &AppConfig) -> Result<Client> {
    connect(&cfg.postgres_dsn).await
}

pub async fn connect_app(cfg: &AppConfig) -> Result<Client> {
    connect(&cfg.app_postgres_dsn).await
}

pub async fn connect_indexer_writer_if_configured() -> Result<Option<Client>> {
    let dsn = std::env::var("AMI_INDEXER_POSTGRES_DSN")
        .ok()
        .filter(|value| !value.trim().is_empty());
    let Some(dsn) = dsn else {
        if std::env::var("AMI_REQUIRE_INDEXER_POSTGRES_DSN").as_deref() == Ok("1") {
            anyhow::bail!(
                "AMI_REQUIRE_INDEXER_POSTGRES_DSN=1 but AMI_INDEXER_POSTGRES_DSN is not configured"
            );
        }
        return Ok(None);
    };
    let parsed = dsn.parse::<PostgresConfig>().with_context(|| {
        format!(
            "invalid dedicated code-index writer DSN {}",
            safe_postgres_descriptor(&dsn)
        )
    })?;
    let expected_user = std::env::var("AMI_INDEXER_DB_USER")
        .context("AMI_INDEXER_DB_USER is required with AMI_INDEXER_POSTGRES_DSN")?;
    let expected_password = std::env::var("AMI_INDEXER_DB_PASSWORD")
        .context("AMI_INDEXER_DB_PASSWORD is required with AMI_INDEXER_POSTGRES_DSN")?;
    let expected_database = std::env::var("AMI_PG_DB")
        .context("AMI_PG_DB is required with AMI_INDEXER_POSTGRES_DSN")?;
    anyhow::ensure!(
        parsed.get_user() == Some(expected_user.as_str())
            && parsed.get_password() == Some(expected_password.as_bytes())
            && parsed.get_dbname() == Some(expected_database.as_str()),
        "dedicated code-index writer DSN user/password/database does not match its declared identity"
    );
    let client = connect(&dsn)
        .await
        .context("failed to connect with the dedicated least-privilege code-index writer DSN")?;
    client
        .batch_execute(&format!(
            "SET application_name = 'amai-indexer-writer:{}'",
            std::process::id()
        ))
        .await
        .context("failed to tag the dedicated code-index writer session for live provenance")?;
    let role_state = client
        .query_one(
            r#"
            SELECT current_user::text,
                   current_database()::text,
                   role.rolsuper,
                   role.rolcreatedb,
                   role.rolcreaterole,
                   role.rolreplication,
                   role.rolbypassrls,
                   role.rolinherit,
                   EXISTS (
                       SELECT 1 FROM pg_auth_members membership
                       WHERE membership.member = role.oid OR membership.roleid = role.oid
                   ) AS has_role_memberships,
                   has_schema_privilege(current_user, 'ami', 'CREATE') AS can_create_in_ami,
                   has_table_privilege(current_user, 'ami.code_chunks', 'TRUNCATE') AS can_truncate_code_chunks,
                   EXISTS (
                       SELECT 1
                       FROM pg_class c
                       INNER JOIN pg_namespace n ON n.oid = c.relnamespace
                       WHERE n.nspname = 'ami'
                         AND c.relkind IN ('r', 'p', 'v', 'm', 'f')
                         AND (
                             has_table_privilege(current_user, c.oid, 'UPDATE')
                             OR has_table_privilege(current_user, c.oid, 'TRUNCATE')
                             OR has_table_privilege(current_user, c.oid, 'REFERENCES')
                             OR has_table_privilege(current_user, c.oid, 'TRIGGER')
                             OR has_table_privilege(current_user, c.oid, 'SELECT')
                                <> (c.relname IN ('projects', 'namespaces', 'code_documents', 'code_symbols', 'code_chunks'))
                             OR has_table_privilege(current_user, c.oid, 'INSERT')
                                <> (c.relname IN ('namespaces', 'code_documents', 'code_symbols', 'code_chunks'))
                             OR has_table_privilege(current_user, c.oid, 'DELETE')
                                <> (c.relname IN ('code_documents', 'code_symbols', 'code_chunks'))
                         )
                   ) AS has_unexpected_table_privileges,
                   EXISTS (
                       SELECT 1
                       FROM information_schema.column_privileges privilege
                       WHERE privilege.table_schema = 'ami'
                         AND privilege.grantee IN (current_user, 'PUBLIC')
                         AND privilege.privilege_type = 'UPDATE'
                         AND NOT (
                             (privilege.table_name = 'projects' AND privilege.column_name = 'updated_at')
                             OR (privilege.table_name = 'namespaces' AND privilege.column_name IN ('display_name', 'retrieval_mode', 'updated_at'))
                             OR (privilege.table_name = 'code_documents' AND privilege.column_name IN (
                                 'project_id', 'repo_root', 'absolute_path', 'language', 'source_kind',
                                 'git_commit_sha', 'file_sha256', 'line_count', 'byte_count', 'content',
                                 'metrics', 'structure', 'imports', 'exports', 'diagnostics', 'metadata', 'indexed_at'
                             ))
                         )
                   ) AS has_unexpected_column_privileges,
                   EXISTS (
                       SELECT 1
                       FROM pg_class c
                       INNER JOIN pg_namespace n ON n.oid = c.relnamespace
                       WHERE n.nspname = 'ami'
                         AND c.relkind = 'S'
                         AND (
                             has_sequence_privilege(current_user, c.oid, 'USAGE')
                             OR has_sequence_privilege(current_user, c.oid, 'UPDATE')
                         )
                   ) AS has_unexpected_sequence_privileges,
                   EXISTS (
                       SELECT 1
                       FROM pg_default_acl defaults
                       CROSS JOIN LATERAL aclexplode(COALESCE(defaults.defaclacl, '{}'::aclitem[])) acl
                       WHERE (defaults.defaclnamespace = 0 OR defaults.defaclnamespace = 'ami'::regnamespace)
                         AND (
                             acl.grantee = role.oid
                             OR (
                                 acl.grantee = 0
                                 AND acl.privilege_type IN ('INSERT', 'UPDATE', 'DELETE', 'TRUNCATE', 'REFERENCES', 'TRIGGER', 'USAGE')
                             )
                         )
                   ) AS has_default_privileges,
                   has_database_privilege(current_user, current_database(), 'CREATE') AS can_create_in_database,
                   EXISTS (
                       SELECT 1 FROM pg_shdepend ownership
                       WHERE ownership.refclassid = 'pg_authid'::regclass
                         AND ownership.refobjid = role.oid
                         AND ownership.deptype = 'o'
                         AND ownership.dbid = (SELECT oid FROM pg_database WHERE datname = current_database())
                   ) AS owns_database_objects,
                   EXISTS (
                       SELECT 1
                       FROM pg_class c
                       INNER JOIN pg_namespace n ON n.oid = c.relnamespace
                       WHERE n.nspname = 'ami'
                         AND c.relkind IN ('r', 'p')
                         AND c.relname IN ('projects', 'namespaces', 'code_documents', 'code_symbols', 'code_chunks')
                         AND (c.relrowsecurity OR c.relforcerowsecurity)
                   ) AS has_unexpected_row_security,
                   role.rolcanlogin
            FROM pg_roles role
            WHERE role.rolname = current_user
            "#,
            &[],
        )
        .await
        .context("failed to verify dedicated code-index writer role capabilities")?;
    anyhow::ensure!(
        role_state.get::<_, String>(0) == expected_user
            && role_state.get::<_, String>(1) == expected_database,
        "connected code-index writer identity differs from its declared database identity"
    );
    for index in 2..=7 {
        anyhow::ensure!(
            !role_state.get::<_, bool>(index),
            "dedicated code-index writer role has elevated PostgreSQL capability at flag {index}"
        );
    }
    let unexpected_capability_flags = (8..=17)
        .filter(|index| role_state.get::<_, bool>(*index))
        .collect::<Vec<_>>();
    if unexpected_capability_flags.contains(&12) {
        let column_privileges = client
            .query(
                r#"
                SELECT 'actual'::text, c.relname, a.attname
                FROM pg_class c
                INNER JOIN pg_namespace n ON n.oid = c.relnamespace
                INNER JOIN pg_attribute a ON a.attrelid = c.oid
                WHERE n.nspname = 'ami'
                  AND c.relkind IN ('r', 'p')
                  AND a.attnum > 0
                  AND NOT a.attisdropped
                  AND has_column_privilege(current_user, c.oid, a.attnum, 'UPDATE')
                UNION ALL
                SELECT 'expected'::text, expected.table_name, expected.column_name
                FROM (VALUES
                    ('projects', 'updated_at'),
                    ('namespaces', 'display_name'),
                    ('namespaces', 'retrieval_mode'),
                    ('namespaces', 'updated_at'),
                    ('code_documents', 'project_id'),
                    ('code_documents', 'repo_root'),
                    ('code_documents', 'absolute_path'),
                    ('code_documents', 'language'),
                    ('code_documents', 'source_kind'),
                    ('code_documents', 'git_commit_sha'),
                    ('code_documents', 'file_sha256'),
                    ('code_documents', 'line_count'),
                    ('code_documents', 'byte_count'),
                    ('code_documents', 'content'),
                    ('code_documents', 'metrics'),
                    ('code_documents', 'structure'),
                    ('code_documents', 'imports'),
                    ('code_documents', 'exports'),
                    ('code_documents', 'diagnostics'),
                    ('code_documents', 'metadata'),
                    ('code_documents', 'indexed_at')
                ) AS expected(table_name, column_name)
                ORDER BY 1, 2, 3
                "#,
                &[],
            )
            .await
            .context("failed to diagnose dedicated writer column grants")?;
        let mut actual = std::collections::BTreeSet::new();
        let mut expected = std::collections::BTreeSet::new();
        for row in column_privileges {
            let value = format!("{}.{}", row.get::<_, String>(1), row.get::<_, String>(2));
            match row.get::<_, String>(0).as_str() {
                "actual" => {
                    actual.insert(value);
                }
                "expected" => {
                    expected.insert(value);
                }
                _ => unreachable!("column privilege query emits only actual/expected"),
            }
        }
        let actual_only = actual.difference(&expected).cloned().collect::<Vec<_>>();
        let expected_only = expected.difference(&actual).cloned().collect::<Vec<_>>();
        tracing::error!(
            ?actual_only,
            ?expected_only,
            "dedicated writer column privilege mismatch"
        );
    }
    anyhow::ensure!(
        unexpected_capability_flags.is_empty() && role_state.get::<_, bool>(18),
        "dedicated code-index writer role has unexpected memberships, schema/database CREATE, table/column/sequence/default privileges, TRUNCATE, object ownership, row-level security on code-index tables, or LOGIN state (flags={unexpected_capability_flags:?}, login={})",
        role_state.get::<_, bool>(18)
    );
    Ok(Some(client))
}

async fn ensure_configured_indexer_writer_role(client: &Client, cfg: &AppConfig) -> Result<()> {
    let dsn = std::env::var("AMI_INDEXER_POSTGRES_DSN").ok();
    let user = std::env::var("AMI_INDEXER_DB_USER").ok();
    let password = std::env::var("AMI_INDEXER_DB_PASSWORD").ok();
    match (dsn, user, password) {
        (None, None, None) => {
            if std::env::var("AMI_REQUIRE_INDEXER_POSTGRES_DSN").as_deref() == Ok("1") {
                anyhow::bail!(
                    "AMI_REQUIRE_INDEXER_POSTGRES_DSN=1 but the dedicated code-index writer credentials are not configured"
                );
            }
            Ok(())
        }
        (Some(dsn), Some(user), Some(password))
            if !dsn.trim().is_empty() && !user.trim().is_empty() && !password.trim().is_empty() =>
        {
            let parsed = dsn.parse::<PostgresConfig>().with_context(|| {
                format!(
                    "invalid AMI_INDEXER_POSTGRES_DSN {}",
                    safe_postgres_descriptor(&dsn)
                )
            })?;
            anyhow::ensure!(
                parsed.get_dbname() == Some(cfg.pg_db.as_str()),
                "AMI_INDEXER_POSTGRES_DSN must target configured database {}",
                cfg.pg_db
            );
            anyhow::ensure!(
                parsed.get_user() == Some(user.as_str()),
                "AMI_INDEXER_POSTGRES_DSN username must match AMI_INDEXER_DB_USER"
            );
            anyhow::ensure!(
                parsed.get_password() == Some(password.as_bytes()),
                "AMI_INDEXER_POSTGRES_DSN password must match AMI_INDEXER_DB_PASSWORD"
            );
            ensure_indexer_writer_role(client, &cfg.pg_db, &user, &password).await
        }
        _ => anyhow::bail!(
            "configure AMI_INDEXER_POSTGRES_DSN, AMI_INDEXER_DB_USER and AMI_INDEXER_DB_PASSWORD together"
        ),
    }
}

/// Защита боевой БД: в тестовой сборке любое подключение к Postgres обязано идти в amai_test.
/// Прямой `cargo test` с боевым .env иначе создаёт тысячи тестовых проектов в agent_memory_index.
/// Запуск: scripts/test_isolated.sh <фильтр>. Осознанное исключение: AMAI_ALLOW_NON_ISOLATED_TESTS=1.
#[cfg(test)]
fn assert_test_dsn_is_isolated(dsn: &str) {
    let target = dsn.split('?').next().unwrap_or(dsn);
    if std::env::var("AMAI_ALLOW_NON_ISOLATED_TESTS").as_deref() != Ok("1")
        && !target.ends_with("/amai_test")
    {
        panic!(
            "тест отказался подключаться к {}: допускается только БД amai_test. \
             Запускайте тесты через scripts/test_isolated.sh",
            safe_postgres_descriptor(dsn)
        );
    }
}

async fn connect(dsn: &str) -> Result<Client> {
    #[cfg(test)]
    assert_test_dsn_is_isolated(dsn);
    let config: PostgresConfig = dsn
        .parse()
        .with_context(|| format!("invalid postgres dsn {}", safe_postgres_descriptor(dsn)))?;
    let masked_descriptor = safe_postgres_descriptor_from_config(&config);
    let ssl_mode = config.get_ssl_mode();
    match ssl_mode {
        SslMode::Disable => {
            let (client, connection) = config.connect(NoTls).await.with_context(|| {
                format!("failed to connect to postgres via {masked_descriptor}")
            })?;
            tokio::spawn(async move {
                if let Err(error) = connection.await {
                    tracing::error!(?error, "postgres connection task ended with error");
                }
            });
            Ok(client)
        }
        _ => {
            let connector = build_tls_connector().with_context(|| {
                format!("failed to initialize postgres TLS for {masked_descriptor}")
            })?;
            let (client, connection) = config.connect(connector).await.with_context(|| {
                format!("failed to connect to postgres via {masked_descriptor}")
            })?;
            tokio::spawn(async move {
                if let Err(error) = connection.await {
                    tracing::error!(?error, "postgres connection task ended with error");
                }
            });
            Ok(client)
        }
    }
}

fn build_tls_connector() -> Result<MakeTlsConnector> {
    let connector = NativeTlsConnector::builder()
        .build()
        .context("failed to build native TLS connector")?;
    Ok(MakeTlsConnector::new(connector))
}

pub(super) fn safe_postgres_descriptor(dsn: &str) -> String {
    dsn.parse::<PostgresConfig>()
        .map(|config| safe_postgres_descriptor_from_config(&config))
        .unwrap_or_else(|_| "postgres://[redacted-invalid-dsn]".to_string())
}

fn safe_postgres_descriptor_from_config(config: &PostgresConfig) -> String {
    let user = config.get_user().unwrap_or("unknown");
    let dbname = config.get_dbname().unwrap_or("postgres");
    let ssl_mode = match config.get_ssl_mode() {
        SslMode::Disable => "disable",
        SslMode::Prefer => "prefer",
        SslMode::Require => "require",
        _ => "unknown",
    };
    let host = config
        .get_hosts()
        .first()
        .map(postgres_host_label)
        .unwrap_or_else(|| "localhost".to_string());
    let port = config.get_ports().first().copied().unwrap_or(5432);
    format!(
        "postgres://{}:***@{}:{}/{}?sslmode={}",
        user, host, port, dbname, ssl_mode
    )
}

fn postgres_host_label(host: &Host) -> String {
    match host {
        Host::Tcp(host) => host.clone(),
        #[cfg(unix)]
        Host::Unix(path) => format!("unix:{}", path.display()),
    }
}

pub async fn bootstrap_schema(client: &Client, cfg: &AppConfig) -> Result<()> {
    // This lookup index is a performance prerequisite for exact Qdrant→PostgreSQL hydration.
    // Keep its upgrade path independent from the broad bootstrap-currentness sentinel: an
    // already-current database must be able to acquire it without replaying all bootstrap DDL.
    ensure_code_index_point_id_unique_index(client).await?;
    ensure_code_index_hydration_index(client).await?;
    let cache_key = bootstrap_schema_cache_key(cfg);
    if bootstrap_schema_cache_contains(&cache_key)
        && bootstrap_schema_is_current(client).await?
        && app_role_is_current(client, cfg).await?
    {
        ensure_evidence_trigger_owner_role(client).await?;
        ensure_memory_item_freshness_schema(client).await?;
        ensure_registered_memory_principals(client).await?;
        return Ok(());
    }
    super::with_postgres_advisory_lock(
        client,
        BOOTSTRAP_SCHEMA_ADVISORY_LOCK_KEY,
        "failed to acquire postgres schema bootstrap advisory lock",
        "failed to release postgres schema bootstrap advisory lock",
        || async {
            let schema_was_current = bootstrap_schema_is_current(client).await?;
            if !schema_was_current {
                client
                    .batch_execute("BEGIN")
                    .await
                    .context("failed to begin bounded postgres schema bootstrap transaction")?;
                if let Err(error) = client
                    .batch_execute(
                        "SET LOCAL statement_timeout = '300s'; SET LOCAL lock_timeout = '10s';",
                    )
                    .await
                {
                    let _ = client.batch_execute("ROLLBACK").await;
                    return Err(error)
                        .context("failed to configure bounded postgres schema bootstrap");
                }
                if let Err(error) = client
                    .batch_execute(include_str!("../../sql/000_bootstrap.sql"))
                    .await
                {
                    let rollback = client.batch_execute("ROLLBACK").await;
                    if let Err(rollback_error) = rollback {
                        return Err(error).context(format!(
                            "failed to apply postgres schema and rollback failed: {rollback_error}"
                        ));
                    }
                    return Err(error).context("failed to apply postgres schema");
                }
                if let Err(error) =
                    ensure_evidence_trigger_owner_role_in_transaction(client).await
                {
                    let rollback = client.batch_execute("ROLLBACK").await;
                    if let Err(rollback_error) = rollback {
                        return Err(error).context(format!(
                            "failed to provision evidence-trigger owner and rollback schema bootstrap failed: {rollback_error}"
                        ));
                    }
                    return Err(error).context("failed to provision evidence-trigger owner inside schema bootstrap transaction");
                }
                client
                    .batch_execute("COMMIT")
                    .await
                    .context("failed to commit postgres schema bootstrap transaction")?;
            } else {
                // A current schema may still have privilege drift; repair it without replaying DDL.
                ensure_evidence_trigger_owner_role(client).await?;
            }
            ensure_memory_item_freshness_schema(client).await?;
            ensure_registered_memory_principals(client).await?;
            if !app_role_is_current(client, cfg).await? {
                ensure_app_role(client, cfg).await?;
            }
            ensure_configured_indexer_writer_role(client, cfg).await?;
            if bootstrap_schema_is_current(client).await?
                && app_role_is_current(client, cfg).await?
            {
                bootstrap_schema_cache_insert(cache_key.clone());
            }
            Ok(())
        },
    )
    .await
}

const CODE_INDEX_HYDRATION_INDEX_ADVISORY_LOCK_KEY: i64 = 0x434f4445494e4458;

async fn code_index_hydration_index_is_current(client: &Client) -> Result<bool> {
    let row = client
        .query_one(
            r#"
            SELECT EXISTS (
                SELECT 1
                FROM pg_index index_meta
                JOIN pg_class index_class ON index_class.oid = index_meta.indexrelid
                JOIN pg_am access_method ON access_method.oid = index_class.relam
                WHERE index_meta.indexrelid = to_regclass('ami.idx_ami_chunks_qdrant_hydration_scope')
                  AND index_meta.indrelid = to_regclass('ami.code_chunks')
                  AND index_meta.indisvalid
                  AND index_meta.indisready
                  AND NOT index_meta.indisunique
                  AND index_meta.indnkeyatts = 5
                  AND index_meta.indnatts = 5
                  AND access_method.amname = 'btree'
                  AND ARRAY(
                      SELECT pg_get_indexdef(index_meta.indexrelid, key_position, true)
                      FROM generate_series(1, index_meta.indnkeyatts) AS key_position
                      ORDER BY key_position
                  ) = ARRAY[
                      'qdrant_point_id',
                      'project_id',
                      'namespace_id',
                      'document_id',
                      'qdrant_collection_alias'
                  ]::text[]
                  AND pg_get_expr(index_meta.indpred, index_meta.indrelid) = '(qdrant_point_id IS NOT NULL)'
            )
            "#,
            &[],
        )
        .await
        .context("failed to inspect scoped Qdrant hydration index")?;
    Ok(row.get(0))
}

async fn ensure_code_index_hydration_index(client: &Client) -> Result<()> {
    let table_exists: bool = client
        .query_one("SELECT to_regclass('ami.code_chunks') IS NOT NULL", &[])
        .await
        .context("failed to check code chunk table before hydration-index upgrade")?
        .get(0);
    // Fresh databases create this index in 000_bootstrap.sql later in the same bootstrap.
    if !table_exists || code_index_hydration_index_is_current(client).await? {
        return Ok(());
    }

    super::with_postgres_advisory_lock(
        client,
        CODE_INDEX_HYDRATION_INDEX_ADVISORY_LOCK_KEY,
        "failed to acquire scoped Qdrant hydration-index upgrade lock",
        "failed to release scoped Qdrant hydration-index upgrade lock",
        || async {
            if code_index_hydration_index_is_current(client).await? {
                return Ok(());
            }
            let index_exists: bool = client
                .query_one(
                    "SELECT to_regclass('ami.idx_ami_chunks_qdrant_hydration_scope') IS NOT NULL",
                    &[],
                )
                .await
                .context("failed to inspect stale scoped Qdrant hydration index")?
                .get(0);
            if index_exists {
                // A failed CONCURRENTLY build can leave an invalid index with this name.
                // Remove only that non-constraint lookup index, outside any transaction.
                client
                    .batch_execute(
                        "DROP INDEX CONCURRENTLY IF EXISTS ami.idx_ami_chunks_qdrant_hydration_scope",
                    )
                    .await
                    .context("failed to remove invalid or mismatched scoped Qdrant hydration index")?;
            }
            client
                .batch_execute(
                    "CREATE INDEX CONCURRENTLY idx_ami_chunks_qdrant_hydration_scope ON ami.code_chunks (qdrant_point_id, project_id, namespace_id, document_id, qdrant_collection_alias) WHERE qdrant_point_id IS NOT NULL",
                )
                .await
                .context("failed to create scoped Qdrant hydration index concurrently")?;
            if !code_index_hydration_index_is_current(client).await? {
                anyhow::bail!("scoped Qdrant hydration index was created but failed structural validation");
            }
            Ok(())
        },
    )
    .await
}

const CODE_INDEX_POINT_ID_UNIQUE_INDEX_ADVISORY_LOCK_KEY: i64 = 0x434f44454944554e;

async fn code_index_point_id_unique_index_is_current(client: &Client) -> Result<bool> {
    let row = client
        .query_one(
            r#"
            SELECT EXISTS (
                SELECT 1
                FROM pg_index index_meta
                JOIN pg_class index_class ON index_class.oid = index_meta.indexrelid
                JOIN pg_am access_method ON access_method.oid = index_class.relam
                WHERE index_meta.indexrelid = to_regclass('ami.uq_ami_code_chunks_qdrant_point_id_global')
                  AND index_meta.indrelid = to_regclass('ami.code_chunks')
                  AND index_meta.indisvalid
                  AND index_meta.indisready
                  AND index_meta.indisunique
                  AND index_meta.indnkeyatts = 1
                  AND index_meta.indnatts = 1
                  AND access_method.amname = 'btree'
                  AND ARRAY(
                      SELECT pg_get_indexdef(index_meta.indexrelid, key_position, true)
                      FROM generate_series(1, index_meta.indnkeyatts) AS key_position
                      ORDER BY key_position
                  ) = ARRAY['qdrant_point_id']::text[]
                  AND pg_get_expr(index_meta.indpred, index_meta.indrelid) = '(qdrant_point_id IS NOT NULL)'
            )
            "#,
            &[],
        )
        .await
        .context("failed to inspect unique Qdrant point identity index")?;
    Ok(row.get(0))
}

async fn ensure_code_index_point_id_unique_index(client: &Client) -> Result<()> {
    let table_exists: bool = client
        .query_one("SELECT to_regclass('ami.code_chunks') IS NOT NULL", &[])
        .await
        .context("failed to check code chunk table before point-identity index upgrade")?
        .get(0);
    if !table_exists {
        return Ok(());
    }

    super::with_postgres_advisory_lock(
        client,
        CODE_INDEX_POINT_ID_UNIQUE_INDEX_ADVISORY_LOCK_KEY,
        "failed to acquire unique Qdrant point identity index upgrade lock",
        "failed to release unique Qdrant point identity index upgrade lock",
        || async {
            if !code_index_point_id_unique_index_is_current(client).await? {
                let duplicate_rows = client
                    .query(
                        r#"
                        SELECT qdrant_point_id, count(*)::bigint
                        FROM ami.code_chunks
                        WHERE qdrant_point_id IS NOT NULL
                        GROUP BY qdrant_point_id
                        HAVING count(*) > 1
                        ORDER BY count(*) DESC, qdrant_point_id
                        LIMIT 10
                        "#,
                        &[],
                    )
                    .await
                    .context("failed to audit duplicate Qdrant point identities before unique-index creation")?;
                if !duplicate_rows.is_empty() {
                    let examples = duplicate_rows
                        .iter()
                        .map(|row| {
                            format!(
                                "point_id={} rows={}",
                                row.get::<_, Uuid>(0),
                                row.get::<_, i64>(1)
                            )
                        })
                        .collect::<Vec<_>>()
                        .join("; ");
                    anyhow::bail!(
                        "refusing to create unique Qdrant point identity index: existing duplicate mappings detected: {examples}"
                    );
                }

                // Keep the legacy alias-scoped index in place while the stronger
                // collection-global index is being built concurrently. Existing
                // old writers therefore retain their old protection if the new
                // index build loses a race or fails validation.
                let global_index_exists: bool = client
                    .query_one(
                        "SELECT to_regclass('ami.uq_ami_code_chunks_qdrant_point_id_global') IS NOT NULL",
                        &[],
                    )
                    .await
                    .context("failed to inspect existing global Qdrant point identity index")?
                    .get(0);
                if global_index_exists {
                    client
                        .batch_execute(
                            "DROP INDEX CONCURRENTLY IF EXISTS ami.uq_ami_code_chunks_qdrant_point_id_global",
                        )
                        .await
                        .context("failed to remove invalid global Qdrant point identity index")?;
                }
                client
                    .batch_execute(
                        "CREATE UNIQUE INDEX CONCURRENTLY uq_ami_code_chunks_qdrant_point_id_global ON ami.code_chunks (qdrant_point_id) WHERE qdrant_point_id IS NOT NULL",
                    )
                    .await
                    .context("failed to create collection-global unique Qdrant point identity index concurrently")?;
                if !code_index_point_id_unique_index_is_current(client).await? {
                    anyhow::bail!("unique Qdrant point identity index was created but failed structural validation");
                }
            }

            // Only retire the older weaker guard after the global unique index
            // is confirmed valid and ready. There is no write window without a
            // PostgreSQL uniqueness constraint during a successful upgrade.
            client
                .batch_execute(
                    "DROP INDEX CONCURRENTLY IF EXISTS ami.uq_ami_code_chunks_qdrant_collection_point_id",
                )
                .await
                .context("failed to remove legacy alias-scoped Qdrant point identity index after global validation")?;
            Ok(())
        },
    )
    .await
}

const MEMORY_ITEM_FRESHNESS_SCHEMA_ADVISORY_LOCK_KEY: i64 = 0x4d454d4652455348;

/// Idempotently provisions least-privilege principals from the canonical
/// client-target and memory-principal registries. Existing rows are never overwritten.
async fn ensure_registered_memory_principals(client: &Client) -> Result<()> {
    let repo_root = match crate::config::discover_repo_root(None) {
        Ok(root) => root,
        Err(_) => return Ok(()),
    };
    let manifest_path = repo_root.join("config/client_targets.toml");
    if !manifest_path.is_file() {
        return Ok(());
    }
    let content = std::fs::read_to_string(&manifest_path)
        .with_context(|| format!("failed to read {}", manifest_path.display()))?;
    let manifest: toml::Value = toml::from_str(&content)
        .context("failed to parse config/client_targets.toml for MCP principals")?;
    let clients = manifest
        .get("clients")
        .and_then(toml::Value::as_table)
        .ok_or_else(|| anyhow!("config/client_targets.toml is missing [clients]"))?;
    let workspace_id: Uuid = client
        .query_opt(
            "SELECT workspace_id FROM ami.workspaces WHERE code = 'default'",
            &[],
        )
        .await?
        .ok_or_else(|| anyhow!("default workspace is required to provision MCP memory principals"))?
        .get(0);

    for (client_key, target) in clients {
        let configured_code = target
            .get("agent_code")
            .and_then(toml::Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty());
        let fallback_code = format!("amai-mcp-v1-{client_key}");
        let code = super::validate_memory_principal_code(configured_code.unwrap_or(&fallback_code))
            .with_context(|| {
                format!("invalid MCP principal code registered for client {client_key}")
            })?;
        let display_name = target
            .get("display_name")
            .and_then(toml::Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToString::to_string)
            .unwrap_or_else(|| format!("Amai MCP {client_key}"));
        client
            .execute(
                r#"
                INSERT INTO ami.agents (
                    workspace_id, code, display_name, visibility_scope, status
                )
                VALUES ($1, $2, $3, 'agent_private', 'active')
                ON CONFLICT (code) DO NOTHING
                "#,
                &[&workspace_id, &code, &display_name],
            )
            .await
            .with_context(|| format!("failed to provision MCP memory principal {code}"))?;
    }

    let principal_display_names = manifest
        .get("memory_principal_display_names")
        .and_then(toml::Value::as_table);
    if let Some(principals) = manifest
        .get("memory_principals")
        .and_then(toml::Value::as_table)
    {
        for (principal_key, value) in principals {
            let configured_code = value
                .as_str()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .ok_or_else(|| {
                    anyhow!("memory_principals.{principal_key} must be a non-empty code")
                })?;
            let code = super::validate_memory_principal_code(configured_code)
                .with_context(|| format!("invalid memory_principals.{principal_key} code"))?;
            let display_name = match principal_display_names
                .and_then(|names| names.get(principal_key))
            {
                Some(value) => value
                    .as_str()
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .map(ToString::to_string)
                    .ok_or_else(|| {
                        anyhow!("memory_principal_display_names.{principal_key} must be a non-empty display name")
                    })?,
                None => format!("Amai {principal_key} principal"),
            };
            client
                .execute(
                    r#"
                    INSERT INTO ami.agents (
                        workspace_id, code, display_name, visibility_scope, status
                    )
                    VALUES ($1, $2, $3, 'agent_private', 'active')
                    ON CONFLICT (code) DO NOTHING
                    "#,
                    &[&workspace_id, &code, &display_name],
                )
                .await
                .with_context(|| {
                    format!("failed to provision registered memory principal {code}")
                })?;
        }
    }
    Ok(())
}

async fn ensure_memory_item_freshness_schema(client: &Client) -> Result<()> {
    let freshness_tables_exist: bool = client
        .query_one(
            "SELECT to_regclass('ami.memory_items') IS NOT NULL AND to_regclass('ami.forgetting_audit_log') IS NOT NULL",
            &[],
        )
        .await?
        .get(0);
    if !freshness_tables_exist || memory_item_freshness_schema_is_current(client).await? {
        return Ok(());
    }

    super::with_postgres_advisory_lock(
        client,
        MEMORY_ITEM_FRESHNESS_SCHEMA_ADVISORY_LOCK_KEY,
        "failed to acquire memory-item freshness migration lock",
        "failed to release memory-item freshness migration lock",
        || async {
            if !memory_item_freshness_schema_is_current(client).await? {
                client
                    .batch_execute(include_str!("../../sql/001_memory_item_freshness.sql"))
                    .await
                    .context("failed to apply targeted memory-item freshness schema migration")?;
            }
            if !memory_item_freshness_schema_is_current(client).await? {
                anyhow::bail!("memory-item freshness migration did not materialize its complete schema contract");
            }
            Ok(())
        },
    )
    .await
}

pub(super) async fn memory_item_freshness_schema_is_current(client: &Client) -> Result<bool> {
    let row = client
        .query_one(
            r#"
            SELECT
                EXISTS (
                    SELECT 1
                    FROM information_schema.columns
                    WHERE table_schema = 'ami'
                      AND table_name = 'memory_items'
                      AND column_name = 'freshness_updated_at'
                      AND is_nullable = 'NO'
                      AND column_default IS NOT NULL
                )
                AND EXISTS (
                    SELECT 1
                    FROM pg_constraint c
                    JOIN pg_class t ON t.oid = c.conrelid
                    JOIN pg_namespace n ON n.oid = t.relnamespace
                    WHERE n.nspname = 'ami'
                      AND t.relname = 'forgetting_audit_log'
                      AND c.conname = 'forgetting_audit_log_action_check'
                      AND pg_get_constraintdef(c.oid) LIKE '%freshness_decay%'
                )
                AND EXISTS (
                    SELECT 1
                    FROM pg_proc p
                    JOIN pg_namespace n ON n.oid = p.pronamespace
                    WHERE n.nspname = 'ami'
                      AND p.proname = 'touch_memory_item_envelope'
                      AND pg_get_functiondef(p.oid) LIKE '%freshness_updated_at%'
                )
            "#,
            &[],
        )
        .await?;
    Ok(row.get(0))
}

fn bootstrap_schema_cache_key(cfg: &AppConfig) -> String {
    format!("{}::{}", cfg.postgres_dsn, cfg.app_db_user)
}

pub(super) fn bootstrap_schema_cache_contains(cache_key: &str) -> bool {
    BOOTSTRAP_SCHEMA_CACHE
        .get_or_init(|| Mutex::new(HashSet::new()))
        .lock()
        .ok()
        .is_some_and(|guard| guard.contains(cache_key))
}

pub(super) fn bootstrap_schema_cache_insert(cache_key: String) {
    if let Ok(mut guard) = BOOTSTRAP_SCHEMA_CACHE
        .get_or_init(|| Mutex::new(HashSet::new()))
        .lock()
    {
        guard.insert(cache_key);
    }
}

pub(super) async fn bootstrap_schema_is_current(client: &Client) -> Result<bool> {
    let row = client
        .query_one(
            r#"
            SELECT
                to_regclass('ami.workspaces') IS NOT NULL
                AND to_regclass('ami.teams') IS NOT NULL
                AND to_regclass('ami.transfer_policies') IS NOT NULL
                AND to_regclass('ami.import_packets') IS NOT NULL
                AND to_regclass('ami.skill_cards') IS NOT NULL
                AND to_regclass('ami.skill_evidence_bundles') IS NOT NULL
                AND to_regclass('ami.skill_trial_runs') IS NOT NULL
                AND to_regclass('ami.skill_evals') IS NOT NULL
                AND to_regclass('ami.skill_trigger_matches') IS NOT NULL
                AND to_regclass('ami.skill_reuse_logs') IS NOT NULL
                AND to_regclass('ami.projects') IS NOT NULL
                AND to_regclass('ami.project_repo_roots') IS NOT NULL
                AND to_regclass('ami.namespaces') IS NOT NULL
                AND to_regclass('ami.memory_items') IS NOT NULL
                AND to_regclass('ami.memory_envelopes') IS NOT NULL
                AND to_regclass('ami.memory_edges') IS NOT NULL
                AND to_regclass('ami.memory_conflicts') IS NOT NULL
                AND to_regclass('ami.memory_provenance') IS NOT NULL
                AND to_regclass('ami.idx_ami_memory_provenance_source_event') IS NOT NULL
                AND to_regclass('ami.retrieval_traces') IS NOT NULL
                AND to_regclass('ami.restore_packs') IS NOT NULL
                AND to_regclass('ami.policy_rules') IS NOT NULL
                AND to_regclass('ami.quarantine_items') IS NOT NULL
                AND EXISTS (
                    SELECT 1 FROM information_schema.columns
                    WHERE table_schema = 'ami' AND table_name = 'memory_cards'
                      AND column_name = 'strength_updated_at'
                )
                AND EXISTS (
                    SELECT 1
                    FROM pg_attribute a
                    INNER JOIN pg_class c ON c.oid = a.attrelid
                    INNER JOIN pg_namespace n ON n.oid = c.relnamespace
                    WHERE n.nspname = 'ami'
                      AND c.relname = 'quarantine_items'
                      AND a.attname = 'entity_id'
                      AND a.attnum > 0
                      AND NOT a.attisdropped
                      AND format_type(a.atttypid, a.atttypmod) = 'uuid'
                )
                AND EXISTS (
                    SELECT 1
                    FROM information_schema.columns
                    WHERE table_schema = 'ami'
                      AND table_name = 'quarantine_items'
                      AND column_name = 'quarantine_state'
                )
                AND EXISTS (
                    SELECT 1
                    FROM information_schema.columns
                    WHERE table_schema = 'ami'
                      AND table_name = 'quarantine_items'
                      AND column_name = 'evidence'
                )
                AND EXISTS (
                    SELECT 1
                    FROM information_schema.columns
                    WHERE table_schema = 'ami'
                      AND table_name = 'quarantine_items'
                      AND column_name = 'quarantined_at_epoch_ms'
                )
                AND EXISTS (
                    SELECT 1
                    FROM information_schema.columns
                    WHERE table_schema = 'ami'
                      AND table_name = 'quarantine_items'
                      AND column_name = 'released_at_epoch_ms'
                )
                AND EXISTS (
                    SELECT 1
                    FROM information_schema.columns
                    WHERE table_schema = 'ami'
                      AND table_name = 'quarantine_items'
                      AND column_name = 'updated_at'
                )
                AND to_regclass('ami.forgetting_audit_log') IS NOT NULL
                AND to_regclass('ami.lifecycle_transition_events_v1') IS NOT NULL
                AND to_regclass('ami.lifecycle_transition_stats_v1') IS NOT NULL
                AND to_regclass('ami.observability_snapshots') IS NOT NULL
                AND to_regclass('ami.task_nodes') IS NOT NULL
                AND to_regclass('ami.task_events') IS NOT NULL
                AND to_regclass('ami.task_node_edges') IS NOT NULL
                AND to_regclass('ami.task_node_edge_events') IS NOT NULL
                AND to_regclass('ami.evidence_nodes') IS NOT NULL
                AND to_regclass('ami.evidence_nodes_currentness') IS NOT NULL
                AND to_regclass('ami.task_evidence_edges') IS NOT NULL
                AND to_regclass('ami.task_evidence_edges_currentness') IS NOT NULL
                AND to_regclass('ami.task_evidence_edge_events') IS NOT NULL
                AND to_regclass('ami.evidence_graph_migrations') IS NOT NULL
                AND to_regprocedure('ami.capture_evidence_entity(text,uuid,uuid,uuid,uuid)') IS NOT NULL
                AND to_regprocedure('ami.insert_automatic_task_evidence_edge(uuid,uuid,text,text)') IS NOT NULL
                AND to_regprocedure('ami.audit_stale_evidence_entity(text,uuid,uuid,uuid,uuid)') IS NOT NULL
                AND EXISTS (
                    SELECT 1
                    FROM pg_proc function_row
                    JOIN pg_namespace namespace_row ON namespace_row.oid = function_row.pronamespace
                    JOIN pg_roles owner_role ON owner_role.oid = function_row.proowner
                    WHERE namespace_row.nspname = 'ami'
                      AND function_row.proname = 'auto_capture_canonical_evidence'
                      AND owner_role.rolname = 'amai_evidence_trigger_owner'
                      AND function_row.prosecdef
                      AND function_row.proconfig @> ARRAY['search_path=pg_catalog, ami']::text[]
                      AND NOT EXISTS (
                          SELECT 1
                          FROM aclexplode(COALESCE(function_row.proacl, acldefault('f', function_row.proowner))) acl
                          WHERE acl.grantee = 0 AND acl.privilege_type = 'EXECUTE'
                      )
                )
                AND EXISTS (
                    SELECT 1
                    FROM pg_proc function_row
                    JOIN pg_namespace namespace_row ON namespace_row.oid = function_row.pronamespace
                    JOIN pg_roles owner_role ON owner_role.oid = function_row.proowner
                    WHERE namespace_row.nspname = 'ami'
                      AND function_row.proname = 'auto_audit_deleted_evidence_source'
                      AND owner_role.rolname = 'amai_evidence_trigger_owner'
                      AND function_row.prosecdef
                      AND function_row.proconfig @> ARRAY['search_path=pg_catalog, ami']::text[]
                      AND NOT EXISTS (
                          SELECT 1
                          FROM aclexplode(COALESCE(function_row.proacl, acldefault('f', function_row.proowner))) acl
                          WHERE acl.grantee = 0 AND acl.privilege_type = 'EXECUTE'
                      )
                )
                AND (
                    SELECT count(*)
                    FROM pg_trigger trigger_row
                    JOIN pg_class table_row ON table_row.oid = trigger_row.tgrelid
                    JOIN pg_namespace namespace_row ON namespace_row.oid = table_row.relnamespace
                    WHERE namespace_row.nspname = 'ami'
                      AND NOT trigger_row.tgisinternal
                      AND trigger_row.tgname = ANY(ARRAY[
                          'trg_ami_evidence_nodes_auto_link_tasks',
                          'trg_ami_task_nodes_auto_link_evidence_insert',
                          'trg_ami_task_nodes_auto_link_evidence_update',
                          'trg_ami_memory_items_auto_capture_evidence',
                          'trg_ami_memory_provenance_auto_capture_evidence',
                          'trg_ami_code_documents_auto_capture_evidence',
                          'trg_ami_code_symbols_auto_capture_evidence',
                          'trg_ami_memory_items_audit_evidence_delete',
                          'trg_ami_memory_provenance_audit_evidence_delete',
                          'trg_ami_code_documents_audit_evidence_delete',
                          'trg_ami_code_symbols_audit_evidence_delete'
                      ])
                ) = 11
                AND to_regclass('ami.idx_ami_evidence_nodes_entity_scope') IS NOT NULL
                AND to_regclass('ami.idx_ami_task_evidence_edges_task_state') IS NOT NULL
                AND to_regclass('ami.idx_ami_task_evidence_edges_evidence_state') IS NOT NULL
                AND to_regclass('ami.idx_ami_task_evidence_edge_events_scope_time') IS NOT NULL
                AND to_regprocedure('ami.evidence_entity_revision(text,uuid,uuid,uuid,uuid)') IS NOT NULL
                AND to_regprocedure('ami.evidence_node_freshness_state(text,uuid,uuid,uuid,uuid,text)') IS NOT NULL
                AND to_regprocedure('ami.lock_evidence_entity(text,uuid,uuid,uuid,uuid)') IS NOT NULL
                AND to_regclass('ami.idx_ami_task_node_edges_scope_identity') IS NOT NULL
                AND to_regclass('ami.idx_ami_task_node_edges_scope_identity') IS NOT NULL
                AND to_regclass('ami.idx_ami_task_node_edge_events_scope_time') IS NOT NULL
                AND EXISTS (
                    SELECT 1 FROM pg_trigger trigger_row
                    JOIN pg_class table_row ON table_row.oid = trigger_row.tgrelid
                    JOIN pg_namespace namespace_row ON namespace_row.oid = table_row.relnamespace
                    WHERE namespace_row.nspname = 'ami'
                      AND table_row.relname = 'evidence_nodes'
                      AND trigger_row.tgname = 'trg_ami_evidence_nodes_validate_reference'
                      AND NOT trigger_row.tgisinternal
                )
                AND EXISTS (
                    SELECT 1 FROM pg_trigger trigger_row
                    JOIN pg_class table_row ON table_row.oid = trigger_row.tgrelid
                    JOIN pg_namespace namespace_row ON namespace_row.oid = table_row.relnamespace
                    WHERE namespace_row.nspname = 'ami'
                      AND table_row.relname = 'evidence_nodes'
                      AND trigger_row.tgname = 'trg_ami_evidence_nodes_reject_update'
                      AND NOT trigger_row.tgisinternal
                )
                AND EXISTS (
                    SELECT 1 FROM pg_trigger trigger_row
                    JOIN pg_class table_row ON table_row.oid = trigger_row.tgrelid
                    JOIN pg_namespace namespace_row ON namespace_row.oid = table_row.relnamespace
                    WHERE namespace_row.nspname = 'ami'
                      AND table_row.relname = 'evidence_nodes'
                      AND trigger_row.tgname = 'trg_ami_evidence_nodes_reject_delete'
                      AND NOT trigger_row.tgisinternal
                )
                AND EXISTS (
                    SELECT 1 FROM pg_trigger trigger_row
                    JOIN pg_class table_row ON table_row.oid = trigger_row.tgrelid
                    JOIN pg_namespace namespace_row ON namespace_row.oid = table_row.relnamespace
                    WHERE namespace_row.nspname = 'ami'
                      AND table_row.relname = 'task_evidence_edges'
                      AND trigger_row.tgname = 'trg_ami_task_evidence_edges_guard_currentness'
                      AND NOT trigger_row.tgisinternal
                )
                AND EXISTS (
                    SELECT 1 FROM pg_trigger trigger_row
                    JOIN pg_class table_row ON table_row.oid = trigger_row.tgrelid
                    JOIN pg_namespace namespace_row ON namespace_row.oid = table_row.relnamespace
                    WHERE namespace_row.nspname = 'ami'
                      AND table_row.relname = 'code_documents'
                      AND trigger_row.tgname = 'trg_ami_code_documents_auto_capture_evidence'
                      AND trigger_row.tgdeferrable
                      AND trigger_row.tginitdeferred
                      AND NOT trigger_row.tgisinternal
                )
                AND EXISTS (
                    SELECT 1
                    FROM pg_constraint constraint_row
                    JOIN pg_class table_row ON table_row.oid = constraint_row.conrelid
                    JOIN pg_namespace namespace_row ON namespace_row.oid = table_row.relnamespace
                    WHERE namespace_row.nspname = 'ami'
                      AND table_row.relname = 'evidence_nodes'
                      AND constraint_row.conname = 'evidence_nodes_source_event_ids_array'
                )
                AND EXISTS (
                    SELECT 1
                    FROM pg_constraint constraint_row
                    JOIN pg_class table_row ON table_row.oid = constraint_row.conrelid
                    JOIN pg_namespace namespace_row ON namespace_row.oid = table_row.relnamespace
                    WHERE namespace_row.nspname = 'ami'
                      AND table_row.relname = 'evidence_nodes'
                      AND constraint_row.conname = 'evidence_nodes_artifact_refs_array'
                )
                AND EXISTS (
                    SELECT 1
                    FROM pg_constraint constraint_row
                    JOIN pg_class table_row ON table_row.oid = constraint_row.conrelid
                    JOIN pg_namespace namespace_row ON namespace_row.oid = table_row.relnamespace
                    WHERE namespace_row.nspname = 'ami'
                      AND table_row.relname = 'evidence_nodes'
                      AND constraint_row.conname = 'evidence_nodes_message_refs_array'
                )
                AND EXISTS (
                    SELECT 1
                    FROM pg_constraint constraint_row
                    JOIN pg_class table_row ON table_row.oid = constraint_row.conrelid
                    JOIN pg_namespace namespace_row ON namespace_row.oid = table_row.relnamespace
                    WHERE namespace_row.nspname = 'ami'
                      AND table_row.relname = 'evidence_nodes'
                      AND constraint_row.conname = 'evidence_nodes_evidence_span_object'
                )
                AND EXISTS (
                    SELECT 1 FROM pg_trigger trigger_row
                    JOIN pg_class table_row ON table_row.oid = trigger_row.tgrelid
                    JOIN pg_namespace namespace_row ON namespace_row.oid = table_row.relnamespace
                    WHERE namespace_row.nspname = 'ami'
                      AND table_row.relname = 'task_evidence_edges'
                      AND trigger_row.tgname = 'trg_ami_task_evidence_edges_audit_update'
                      AND NOT trigger_row.tgisinternal
                )
                AND EXISTS (
                    SELECT 1 FROM pg_trigger trigger_row
                    JOIN pg_class table_row ON table_row.oid = trigger_row.tgrelid
                    JOIN pg_namespace namespace_row ON namespace_row.oid = table_row.relnamespace
                    WHERE namespace_row.nspname = 'ami'
                      AND table_row.relname = 'task_evidence_edge_events'
                      AND trigger_row.tgname = 'trg_ami_task_evidence_edge_events_reject_update'
                      AND NOT trigger_row.tgisinternal
                )
                AND EXISTS (
                    SELECT 1 FROM pg_trigger trigger_row
                    JOIN pg_class table_row ON table_row.oid = trigger_row.tgrelid
                    JOIN pg_namespace namespace_row ON namespace_row.oid = table_row.relnamespace
                    WHERE namespace_row.nspname = 'ami'
                      AND table_row.relname = 'task_evidence_edge_events'
                      AND trigger_row.tgname = 'trg_ami_task_evidence_edge_events_reject_delete'
                      AND NOT trigger_row.tgisinternal
                )
                AND EXISTS (
                    SELECT 1 FROM pg_constraint constraint_row
                    JOIN pg_class table_row ON table_row.oid = constraint_row.conrelid
                    JOIN pg_namespace namespace_row ON namespace_row.oid = table_row.relnamespace
                    WHERE namespace_row.nspname = 'ami'
                      AND table_row.relname = 'task_evidence_edges'
                      AND constraint_row.conname = 'task_evidence_edges_task_scope_fkey'
                )
                AND EXISTS (
                    SELECT 1 FROM pg_constraint constraint_row
                    JOIN pg_class table_row ON table_row.oid = constraint_row.conrelid
                    JOIN pg_namespace namespace_row ON namespace_row.oid = table_row.relnamespace
                    WHERE namespace_row.nspname = 'ami'
                      AND table_row.relname = 'task_evidence_edges'
                      AND constraint_row.conname = 'task_evidence_edges_evidence_scope_fkey'
                )
                AND EXISTS (
                    SELECT 1 FROM pg_constraint constraint_row
                    JOIN pg_class table_row ON table_row.oid = constraint_row.conrelid
                    JOIN pg_namespace namespace_row ON namespace_row.oid = table_row.relnamespace
                    WHERE namespace_row.nspname = 'ami'
                      AND table_row.relname = 'task_evidence_edge_events'
                      AND constraint_row.conname = 'task_evidence_edge_events_edge_scope_fkey'
                )
                AND EXISTS (
                    SELECT 1 FROM pg_trigger trigger_row
                    JOIN pg_class table_row ON table_row.oid = trigger_row.tgrelid
                    JOIN pg_namespace namespace_row ON namespace_row.oid = table_row.relnamespace
                    WHERE namespace_row.nspname = 'ami'
                      AND table_row.relname = 'task_node_edges'
                      AND trigger_row.tgname = 'trg_ami_task_node_edges_guard_dependency_cycle'
                      AND NOT trigger_row.tgisinternal
                )
                AND EXISTS (
                    SELECT 1 FROM pg_trigger trigger_row
                    JOIN pg_class table_row ON table_row.oid = trigger_row.tgrelid
                    JOIN pg_namespace namespace_row ON namespace_row.oid = table_row.relnamespace
                    WHERE namespace_row.nspname = 'ami'
                      AND table_row.relname = 'task_node_edge_events'
                      AND trigger_row.tgname = 'trg_ami_task_node_edge_events_reject_update'
                      AND NOT trigger_row.tgisinternal
                )
                AND EXISTS (
                    SELECT 1 FROM pg_trigger trigger_row
                    JOIN pg_class table_row ON table_row.oid = trigger_row.tgrelid
                    JOIN pg_namespace namespace_row ON namespace_row.oid = table_row.relnamespace
                    WHERE namespace_row.nspname = 'ami'
                      AND table_row.relname = 'task_node_edge_events'
                      AND trigger_row.tgname = 'trg_ami_task_node_edge_events_reject_delete'
                      AND NOT trigger_row.tgisinternal
                )
                AND EXISTS (
                    SELECT 1 FROM pg_constraint constraint_row
                    JOIN pg_class table_row ON table_row.oid = constraint_row.conrelid
                    JOIN pg_namespace namespace_row ON namespace_row.oid = table_row.relnamespace
                    WHERE namespace_row.nspname = 'ami'
                      AND table_row.relname = 'task_node_edge_events'
                      AND constraint_row.conname = 'task_node_edge_events_edge_scope_fkey'
                )
                AND EXISTS (
                    SELECT 1 FROM information_schema.columns
                    WHERE table_schema = 'ami' AND table_name = 'task_node_edge_events'
                      AND column_name = 'source_event_id' AND is_nullable = 'NO'
                )
                AND EXISTS (
                    SELECT 1 FROM information_schema.columns
                    WHERE table_schema = 'ami' AND table_name = 'evidence_nodes'
                      AND column_name = 'entity_revision' AND is_nullable = 'NO'
                )
                AND EXISTS (
                    SELECT 1 FROM information_schema.columns
                    WHERE table_schema = 'ami' AND table_name = 'task_evidence_edges'
                      AND column_name = 'expected_entity_revision' AND is_nullable = 'NO'
                )
                AND EXISTS (
                    SELECT 1 FROM information_schema.columns
                    WHERE table_schema = 'ami' AND table_name = 'task_evidence_edge_events'
                      AND column_name = 'freshness_state' AND is_nullable = 'NO'
                )
                AND EXISTS (
                    SELECT 1 FROM information_schema.columns
                    WHERE table_schema = 'ami' AND table_name = 'task_node_edges'
                      AND column_name = 'edge_kind' AND is_nullable = 'NO'
                )
                AND EXISTS (
                    SELECT 1 FROM information_schema.columns
                    WHERE table_schema = 'ami' AND table_name = 'task_node_edges'
                      AND column_name = 'evidence_span' AND is_nullable = 'NO'
                )
                AND EXISTS (
                    SELECT 1
                    FROM pg_constraint c
                    JOIN pg_class t ON t.oid = c.conrelid
                    JOIN pg_namespace n ON n.oid = t.relnamespace
                    WHERE n.nspname = 'ami' AND t.relname = 'task_node_edges'
                      AND c.conname = 'task_node_edges_source_scope_fkey'
                )
                AND EXISTS (
                    SELECT 1
                    FROM pg_constraint c
                    JOIN pg_class t ON t.oid = c.conrelid
                    JOIN pg_namespace n ON n.oid = t.relnamespace
                    WHERE n.nspname = 'ami' AND t.relname = 'task_node_edges'
                      AND c.conname = 'task_node_edges_target_scope_fkey'
                )
                AND to_regclass('ami.memory_link_decisions') IS NOT NULL
                AND to_regclass('ami.pending_link_proposals') IS NOT NULL
                AND to_regclass('ami.execctl_task_leases') IS NOT NULL
                AND EXISTS (
                    SELECT 1
                    FROM pg_constraint c
                    INNER JOIN pg_class t ON t.oid = c.conrelid
                    INNER JOIN pg_namespace n ON n.oid = t.relnamespace
                    WHERE n.nspname = 'ami'
                      AND t.relname = 'restore_packs'
                      AND c.conname = 'restore_packs_source_snapshot_id_fkey'
                      AND pg_get_constraintdef(c.oid) LIKE '%ON DELETE RESTRICT%'
                )
                AND EXISTS (
                    SELECT 1
                    FROM pg_constraint c
                    INNER JOIN pg_class t ON t.oid = c.conrelid
                    INNER JOIN pg_namespace n ON n.oid = t.relnamespace
                    WHERE n.nspname = 'ami'
                      AND t.relname = 'restore_packs'
                      AND c.conname = 'restore_packs_workspace_pack_source_snapshot_check'
                      AND pg_get_constraintdef(c.oid) LIKE '%pack_kind <> ''workspace_restore_pack''%'
                      AND pg_get_constraintdef(c.oid) LIKE '% OR %'
                      AND pg_get_constraintdef(c.oid) LIKE '%source_snapshot_id IS NOT NULL%'
                )
                AND NOT EXISTS (
                    SELECT 1
                    FROM pg_constraint c
                    INNER JOIN pg_class t ON t.oid = c.conrelid
                    INNER JOIN pg_namespace n ON n.oid = t.relnamespace
                    WHERE n.nspname = 'ami'
                      AND t.relname = 'restore_packs'
                      AND c.conname LIKE 'restore_packs_workspace_restore_pack_requires_source_snapshot%'
                )
                AND EXISTS (
                    SELECT 1
                    FROM pg_proc p
                    INNER JOIN pg_namespace n ON n.oid = p.pronamespace
                    WHERE n.nspname = 'ami'
                      AND p.proname = 'enforce_import_packet_writeback_gate'
                      AND pg_get_functiondef(p.oid) LIKE '%relation still requires approval%'
                      AND pg_get_functiondef(p.oid) LIKE '%packet transfer policy is not in source workspace%'
                      AND pg_get_functiondef(p.oid) LIKE '%packet transfer policy blocks verified writeback%'
                      AND pg_get_functiondef(p.oid) LIKE '%relation transfer policy is not in source workspace%'
                      AND pg_get_functiondef(p.oid) LIKE '%relation transfer policy still requires human approval%'
                      AND pg_get_functiondef(p.oid) LIKE '%trust_state=verified%'
                      AND pg_get_functiondef(p.oid) LIKE '%access policy does not grant can_promote%'
                      AND pg_get_functiondef(p.oid) LIKE '%access policy does not grant can_approve_transfer%'
                )
                AND EXISTS (
                    SELECT 1
                    FROM pg_trigger tr
                    INNER JOIN pg_class c ON c.oid = tr.tgrelid
                    INNER JOIN pg_namespace n ON n.oid = c.relnamespace
                    INNER JOIN pg_proc p ON p.oid = tr.tgfoid
                    INNER JOIN pg_namespace pn ON pn.oid = p.pronamespace
                    WHERE n.nspname = 'ami'
                      AND c.relname = 'import_packets'
                      AND tr.tgname = 'import_packets_enforce_writeback_gate_trigger'
                      AND NOT tr.tgisinternal
                      AND tr.tgenabled = 'O'
                      AND pn.nspname = 'ami'
                      AND p.proname = 'enforce_import_packet_writeback_gate'
                      AND (tr.tgtype & 1) = 1
                      AND (tr.tgtype & 2) = 2
                      AND (tr.tgtype & 4) = 4
                      AND (tr.tgtype & 16) = 16
                      AND pg_get_triggerdef(tr.oid) LIKE '%UPDATE OF source_project_id, target_project_id, transfer_policy_id, status, trust_state, verification_state, borrowed_status, can_promote_after_verification%'
                )
                AND EXISTS (
                    SELECT 1
                    FROM pg_constraint c
                    INNER JOIN pg_class t ON t.oid = c.conrelid
                    INNER JOIN pg_namespace n ON n.oid = t.relnamespace
                    WHERE n.nspname = 'ami'
                      AND t.relname = 'skill_cards'
                      AND c.conname = 'skill_cards_candidate_class_check'
                      AND pg_get_constraintdef(c.oid) LIKE '%failure_pattern%'
                      AND pg_get_constraintdef(c.oid) LIKE '%failure_playbook%'
                      AND pg_get_constraintdef(c.oid) LIKE '%repair_sequence%'
                      AND pg_get_constraintdef(c.oid) LIKE '%anti_pattern%'
                )
                AND EXISTS (
                    SELECT 1
                    FROM information_schema.columns
                    WHERE table_schema = 'ami'
                      AND table_name = 'lifecycle_transition_events_v1'
                      AND column_name = 'dwell_ms'
                )
                AND EXISTS (
                    SELECT 1
                    FROM information_schema.columns
                    WHERE table_schema = 'ami'
                      AND table_name = 'lifecycle_transition_events_v1'
                      AND column_name = 'freshness_band'
                )
                AND EXISTS (
                    SELECT 1
                    FROM pg_attribute a
                    INNER JOIN pg_class c ON c.oid = a.attrelid
                    INNER JOIN pg_namespace n ON n.oid = c.relnamespace
                    WHERE n.nspname = 'ami'
                      AND c.relname = 'lifecycle_transition_stats_v1'
                      AND a.attname = 'transition_count'
                      AND a.attnum > 0
                      AND NOT a.attisdropped
                      AND format_type(a.atttypid, a.atttypmod) = 'bigint'
                )
                AND EXISTS (
                    SELECT 1
                    FROM pg_attribute a
                    INNER JOIN pg_class c ON c.oid = a.attrelid
                    INNER JOIN pg_namespace n ON n.oid = c.relnamespace
                    WHERE n.nspname = 'ami'
                      AND c.relname = 'lifecycle_transition_stats_v1'
                      AND a.attname = 'total_dwell_ms'
                      AND a.attnum > 0
                      AND NOT a.attisdropped
                      AND format_type(a.atttypid, a.atttypmod) = 'bigint'
                )
                AND EXISTS (
                    SELECT 1
                    FROM pg_attribute a
                    INNER JOIN pg_class c ON c.oid = a.attrelid
                    INNER JOIN pg_namespace n ON n.oid = c.relnamespace
                    WHERE n.nspname = 'ami'
                      AND c.relname = 'lifecycle_transition_stats_v1'
                      AND a.attname = 'avg_dwell_ms'
                      AND a.attnum > 0
                      AND NOT a.attisdropped
                      AND format_type(a.atttypid, a.atttypmod) = 'bigint'
                )
                AND EXISTS (
                    SELECT 1
                    FROM pg_attribute a
                    INNER JOIN pg_class c ON c.oid = a.attrelid
                    INNER JOIN pg_namespace n ON n.oid = c.relnamespace
                    WHERE n.nspname = 'ami'
                      AND c.relname = 'lifecycle_transition_stats_v1'
                      AND a.attname = 'p90_dwell_ms'
                      AND a.attnum > 0
                      AND NOT a.attisdropped
                )
                AND EXISTS (
                    SELECT 1
                    FROM information_schema.columns
                    WHERE table_schema = 'ami'
                      AND table_name = 'memory_items'
                      AND column_name = 'owner_agent_id'
                )
                AND EXISTS (
                    SELECT 1
                    FROM information_schema.columns
                    WHERE table_schema = 'ami'
                      AND table_name = 'memory_items'
                      AND column_name = 'trust_state'
                )
                AND EXISTS (
                    SELECT 1
                    FROM information_schema.columns
                    WHERE table_schema = 'ami'
                      AND table_name = 'memory_items'
                      AND column_name = 'source_event_ids'
                )
                AND EXISTS (
                    SELECT 1
                    FROM information_schema.columns
                    WHERE table_schema = 'ami'
                      AND table_name = 'memory_items'
                      AND column_name = 'message_refs'
                )
                AND EXISTS (
                    SELECT 1
                    FROM information_schema.columns
                    WHERE table_schema = 'ami'
                      AND table_name = 'memory_items'
                      AND column_name = 'evidence_span'
                )
                AND EXISTS (
                    SELECT 1
                    FROM information_schema.columns
                    WHERE table_schema = 'ami'
                      AND table_name = 'memory_items'
                      AND column_name = 'derivation_kind'
                )
                AND EXISTS (
                    SELECT 1
                    FROM information_schema.columns
                    WHERE table_schema = 'ami'
                      AND table_name = 'memory_items'
                      AND column_name = 'ingest_seq'
                )
                AND EXISTS (
                    SELECT 1
                    FROM information_schema.columns
                    WHERE table_schema = 'ami'
                      AND table_name = 'memory_items'
                      AND column_name = 'object_version'
                )
                AND EXISTS (
                    SELECT 1
                    FROM information_schema.columns
                    WHERE table_schema = 'ami'
                      AND table_name = 'memory_items'
                      AND column_name = 'retention_class'
                )
                AND EXISTS (
                    SELECT 1
                    FROM information_schema.columns
                    WHERE table_schema = 'ami'
                      AND table_name = 'memory_items'
                      AND column_name = 'schema_version'
                )
                AND EXISTS (
                    SELECT 1
                    FROM information_schema.columns
                    WHERE table_schema = 'ami'
                      AND table_name = 'memory_provenance'
                      AND column_name = 'message_refs'
                )
                AND EXISTS (
                    SELECT 1
                    FROM information_schema.columns
                    WHERE table_schema = 'ami'
                      AND table_name = 'memory_provenance'
                      AND column_name = 'evidence_span'
                )
                AND EXISTS (
                    SELECT 1
                    FROM information_schema.columns
                    WHERE table_schema = 'ami'
                      AND table_name = 'memory_provenance'
                      AND column_name = 'derivation_kind'
                )
                AND EXISTS (
                    SELECT 1
                    FROM information_schema.columns
                    WHERE table_schema = 'ami'
                      AND table_name = 'memory_provenance'
                      AND column_name = 'schema_version'
                )
                AND EXISTS (
                    SELECT 1
                    FROM information_schema.columns
                    WHERE table_schema = 'ami'
                      AND table_name = 'projects'
                      AND column_name = 'workspace_id'
                )
                AND EXISTS (
                    SELECT 1
                    FROM information_schema.columns
                    WHERE table_schema = 'ami'
                      AND table_name = 'projects'
                      AND column_name = 'visibility_scope'
                )
                AND EXISTS (
                    SELECT 1
                    FROM information_schema.columns
                    WHERE table_schema = 'ami'
                      AND table_name = 'policy_rules'
                      AND column_name = 'rule_payload'
                )
                AND to_regclass('ami.idx_policy_rules_workspace_rule_code') IS NOT NULL
                AND EXISTS (
                    SELECT 1
                    FROM information_schema.columns
                    WHERE table_schema = 'ami'
                      AND table_name = 'project_relations'
                      AND column_name = 'project_link_type'
                )
                AND EXISTS (
                    SELECT 1
                    FROM information_schema.columns
                    WHERE table_schema = 'ami'
                      AND table_name = 'project_relations'
                      AND column_name = 'relation_status'
                )
                AND EXISTS (
                    SELECT 1
                    FROM information_schema.columns
                    WHERE table_schema = 'ami'
                      AND table_name = 'agents'
                      AND column_name = 'workspace_id'
                )
                AND EXISTS (
                    SELECT 1
                    FROM information_schema.columns
                    WHERE table_schema = 'ami'
                      AND table_name = 'observability_snapshots'
                      AND column_name = 'captured_at_epoch_ms'
                )
                AND EXISTS (
                    SELECT 1
                    FROM information_schema.columns
                    WHERE table_schema = 'ami'
                      AND table_name = 'observability_snapshots'
                      AND column_name = 'source_event_id'
                )
                AND EXISTS (
                    SELECT 1
                    FROM information_schema.columns
                    WHERE table_schema = 'ami'
                      AND table_name = 'observability_snapshots'
                      AND column_name = 'event_key'
                )
                AND EXISTS (
                    SELECT 1
                    FROM information_schema.columns
                    WHERE table_schema = 'ami'
                      AND table_name = 'context_packs'
                      AND column_name = 'artifact_state'
                )
                AND to_regclass('ami.idx_ami_observability_snapshots_kind_event_key') IS NOT NULL
                AND to_regclass('ami.idx_ami_observability_working_state_retrieval_thread_captured') IS NOT NULL
                AND to_regclass('ami.idx_ami_observability_legacy_working_state_restore_project_created') IS NOT NULL
            "#,
            &[],
        )
        .await
        .context("failed to validate postgres schema bootstrap sentinel")?;
    let schema_current = row.get::<_, bool>(0);
    if !schema_current {
        return Ok(false);
    }
    let runtime_migrations_current: bool = client
        .query_one(
            "SELECT EXISTS (SELECT 1 FROM ami.evidence_graph_migrations WHERE migration_key = 'automatic-evidence-runtime-v2') AND EXISTS (SELECT 1 FROM ami.evidence_graph_migrations WHERE migration_key = 'automatic-evidence-runtime-v3') AND EXISTS (SELECT 1 FROM ami.evidence_graph_migrations WHERE migration_key = 'automatic-evidence-runtime-v4') AND EXISTS (SELECT 1 FROM ami.evidence_graph_migrations WHERE migration_key = 'automatic-evidence-runtime-v5') AND EXISTS (SELECT 1 FROM ami.evidence_graph_migrations WHERE migration_key = 'automatic-evidence-runtime-v6') AND EXISTS (SELECT 1 FROM ami.evidence_graph_migrations WHERE migration_key = 'automatic-evidence-source-revision-v2') AND EXISTS (SELECT 1 FROM ami.evidence_graph_migrations WHERE migration_key = 'automatic-evidence-batch-link-v1') AND EXISTS (SELECT 1 FROM ami.evidence_graph_migrations WHERE migration_key = 'automatic-evidence-indexed-link-v1')",
            &[],
        )
        .await
        .context("failed to validate automatic evidence graph runtime migrations")?
        .get(0);
    Ok(runtime_migrations_current)
}

pub(super) async fn app_role_is_current(client: &Client, cfg: &AppConfig) -> Result<bool> {
    let row = client
        .query_one(
            r#"
            WITH app_role(
                role_oid,
                role_name,
                rolsuper,
                rolcreatedb,
                rolcreaterole,
                rolreplication,
                rolbypassrls,
                rolinherit
            ) AS (
                SELECT oid, rolname, rolsuper, rolcreatedb, rolcreaterole,
                       rolreplication, rolbypassrls, rolinherit
                FROM pg_roles
                WHERE rolname = $1
            ),
            current_owner(role_oid) AS (
                SELECT oid
                FROM pg_roles
                WHERE rolname = current_user
            ),
            default_acl AS (
                SELECT d.defaclobjtype, acl.privilege_type
                FROM pg_default_acl d
                INNER JOIN pg_namespace n ON n.oid = d.defaclnamespace
                INNER JOIN current_owner owner ON owner.role_oid = d.defaclrole
                INNER JOIN app_role role ON TRUE
                CROSS JOIN LATERAL aclexplode(COALESCE(d.defaclacl, '{}'::aclitem[])) acl
                WHERE n.nspname = 'ami'
                  AND d.defaclobjtype IN ('r', 'S')
                  AND acl.grantee = role.role_oid
            )
            SELECT COALESCE((
                SELECT
                    NOT (SELECT rolsuper OR rolcreatedb OR rolcreaterole
                                      OR rolreplication OR rolbypassrls OR rolinherit
                         FROM app_role)
                    AND NOT EXISTS (
                        SELECT 1
                        FROM pg_auth_members membership
                        INNER JOIN app_role role
                            ON role.role_oid = membership.member
                            OR role.role_oid = membership.roleid
                    )
                    AND NOT EXISTS (
                        SELECT 1
                        FROM pg_shdepend ownership
                        INNER JOIN app_role role ON role.role_oid = ownership.refobjid
                        WHERE ownership.refclassid = 'pg_authid'::regclass
                          AND ownership.deptype = 'o'
                          AND ownership.dbid = (SELECT oid FROM pg_database WHERE datname = current_database())
                    )
                    AND has_database_privilege(role_name, current_database(), 'CONNECT')
                    AND has_schema_privilege(role_name, 'ami', 'USAGE')
                    AND NOT EXISTS (
                        SELECT 1
                        FROM pg_class c
                        INNER JOIN pg_namespace n ON n.oid = c.relnamespace
                        WHERE n.nspname = 'ami'
                          AND c.relkind IN ('r', 'p', 'v', 'm', 'f')
                          AND (
                              NOT has_table_privilege(role_name, c.oid, 'SELECT')
                              OR has_table_privilege(role_name, c.oid, 'INSERT')
                              OR has_table_privilege(role_name, c.oid, 'UPDATE')
                              OR has_table_privilege(role_name, c.oid, 'DELETE')
                              OR has_table_privilege(role_name, c.oid, 'TRUNCATE')
                              OR has_table_privilege(role_name, c.oid, 'REFERENCES')
                              OR has_table_privilege(role_name, c.oid, 'TRIGGER')
                          )
                    )
                    AND NOT EXISTS (
                        SELECT 1
                        FROM pg_class c
                        INNER JOIN pg_namespace n ON n.oid = c.relnamespace
                        WHERE n.nspname = 'ami'
                          AND c.relkind = 'S'
                          AND (
                              NOT has_sequence_privilege(role_name, c.oid, 'SELECT')
                              OR has_sequence_privilege(role_name, c.oid, 'USAGE')
                              OR has_sequence_privilege(role_name, c.oid, 'UPDATE')
                          )
                    )
                    AND EXISTS (
                        SELECT 1
                        FROM default_acl
                        WHERE defaclobjtype = 'r'
                          AND privilege_type = 'SELECT'
                    )
                    AND NOT EXISTS (
                        SELECT 1
                        FROM default_acl
                        WHERE defaclobjtype = 'r'
                          AND privilege_type IN (
                              'INSERT',
                              'UPDATE',
                              'DELETE',
                              'TRUNCATE',
                              'REFERENCES',
                              'TRIGGER'
                          )
                    )
                    AND EXISTS (
                        SELECT 1
                        FROM default_acl
                        WHERE defaclobjtype = 'S'
                          AND privilege_type = 'SELECT'
                    )
                    AND NOT EXISTS (
                        SELECT 1
                        FROM default_acl
                        WHERE defaclobjtype = 'S'
                          AND privilege_type IN ('USAGE', 'UPDATE')
                    )
                FROM app_role
            ), false)
            "#,
            &[&cfg.app_db_user],
        )
        .await
        .context("failed to validate postgres app role grants")?;
    Ok(row.get::<_, bool>(0))
}

pub(super) fn validate_stage2_basis(
    surface_name: &str,
    derivation_kind: &str,
    source_event_ids: &Value,
    artifact_refs: &Value,
    message_refs: &Value,
    evidence_span: &Value,
) -> Result<()> {
    let has_source_events = source_event_ids
        .as_array()
        .map(|items| !items.is_empty())
        .unwrap_or(false);
    let has_artifact_refs = artifact_refs
        .as_array()
        .map(|items| !items.is_empty())
        .unwrap_or(false);
    let has_message_refs = message_refs
        .as_array()
        .map(|items| !items.is_empty())
        .unwrap_or(false);
    let has_evidence_span = evidence_span
        .as_object()
        .map(|items| !items.is_empty())
        .unwrap_or(false);
    if derivation_kind != "operator_write"
        && !has_source_events
        && !has_artifact_refs
        && !has_message_refs
        && !has_evidence_span
    {
        return Err(anyhow!(
            "{surface_name} requires recorded basis unless derivation_kind=operator_write"
        ));
    }
    Ok(())
}

pub(super) fn conflict_state_to_edge_state(conflict_state: &str) -> &'static str {
    match conflict_state {
        "open" => "active",
        "quarantined" => "quarantined",
        "archived" => "archived",
        "resolved" | "dismissed" => "inactive",
        _ => "active",
    }
}

pub(super) fn conflict_state_to_edge_trust_state(
    conflict_state: &str,
    derivation_kind: &str,
) -> &'static str {
    match conflict_state {
        "quarantined" => "quarantined",
        _ if derivation_kind == "operator_write" => "verified",
        _ => "disputed",
    }
}

pub(super) fn sql_ident(input: &str) -> Result<String> {
    if input.is_empty()
        || !input
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
    {
        return Err(anyhow!("unsafe SQL identifier: {input}"));
    }
    Ok(input.to_string())
}

pub(super) fn sql_literal(input: &str) -> String {
    format!("'{}'", input.replace('\'', "''"))
}

#[cfg(test)]
mod isolation_guard_tests {
    use super::assert_test_dsn_is_isolated;

    #[test]
    #[should_panic(expected = "amai_test")]
    fn refuses_production_database() {
        assert_test_dsn_is_isolated("postgresql://u:p@127.0.0.1:55432/agent_memory_index");
    }

    #[test]
    fn allows_isolated_test_database() {
        assert_test_dsn_is_isolated("postgresql://u:p@127.0.0.1:55432/amai_test");
        assert_test_dsn_is_isolated("postgresql://u:p@127.0.0.1:55432/amai_test?sslmode=disable");
    }
}

#[cfg(test)]
mod code_index_hydration_index_upgrade_tests {
    use super::{
        code_index_hydration_index_is_current, code_index_point_id_unique_index_is_current,
        ensure_code_index_hydration_index, ensure_code_index_point_id_unique_index,
    };
    use anyhow::{Context, Result};
    use uuid::Uuid;

    #[tokio::test]
    #[ignore = "requires AMAI_TEST_POSTGRES_DSN pointing only to a disposable amai_test database"]
    async fn unique_point_id_index_rejects_duplicate_mappings_and_upgrade_is_idempotent()
    -> Result<()> {
        let dsn = std::env::var("AMAI_TEST_POSTGRES_DSN")
            .context("AMAI_TEST_POSTGRES_DSN must point to a disposable amai_test database")?;
        let test_config = dsn.parse::<tokio_postgres::Config>()?;
        anyhow::ensure!(
            test_config.get_dbname() == Some("amai_test"),
            "point-ID uniqueness integration test requires database amai_test"
        );
        anyhow::ensure!(
            test_config.get_user() == Some("amai_test"),
            "point-ID uniqueness test requires dedicated user amai_test"
        );
        anyhow::ensure!(
            test_config.get_ports().len() == 1 && test_config.get_ports()[0] == 55433,
            "point-ID uniqueness test is restricted to the dedicated disposable PostgreSQL port 55433"
        );
        let hosts = test_config.get_hosts();
        anyhow::ensure!(
            hosts.len() == 1,
            "point-ID uniqueness test requires one explicit loopback PostgreSQL host"
        );
        match &hosts[0] {
            tokio_postgres::config::Host::Tcp(host) => {
                let address = host.parse::<std::net::IpAddr>()?;
                anyhow::ensure!(
                    address.is_loopback(),
                    "refusing non-loopback PostgreSQL point-ID test host"
                );
            }
            #[cfg(unix)]
            tokio_postgres::config::Host::Unix(_) => {
                anyhow::bail!("point-ID uniqueness test requires explicit TCP loopback host")
            }
        }
        let (mut client, connection) = tokio_postgres::connect(&dsn, tokio_postgres::NoTls).await?;
        tokio::spawn(async move {
            if let Err(error) = connection.await {
                eprintln!("isolated point-ID uniqueness test connection ended: {error}");
            }
        });
        client
            .batch_execute(
                "DROP SCHEMA IF EXISTS ami CASCADE; CREATE SCHEMA ami; CREATE TABLE ami.code_chunks (qdrant_point_id uuid, qdrant_collection_alias text); CREATE UNIQUE INDEX uq_ami_code_chunks_qdrant_collection_point_id ON ami.code_chunks (COALESCE(qdrant_collection_alias, ''::text), qdrant_point_id) WHERE qdrant_point_id IS NOT NULL",
            )
            .await?;

        let duplicate = Uuid::from_u128(0xabc);
        client
            .execute(
                "INSERT INTO ami.code_chunks (qdrant_point_id, qdrant_collection_alias) VALUES ($1, $2), ($1, $3)",
                &[&duplicate, &"collection-a", &"collection-b"],
            )
            .await?;
        let duplicate_error = ensure_code_index_point_id_unique_index(&client)
            .await
            .expect_err("upgrade must fail closed instead of hiding existing duplicate mappings");
        anyhow::ensure!(
            duplicate_error.to_string().contains(&duplicate.to_string()),
            "duplicate audit error must identify the conflicting point ID"
        );
        let legacy_index_preserved: bool = client
            .query_one(
                "SELECT to_regclass('ami.uq_ami_code_chunks_qdrant_collection_point_id') IS NOT NULL",
                &[],
            )
            .await?
            .get(0);
        anyhow::ensure!(
            legacy_index_preserved,
            "failed global duplicate audit must preserve the existing alias-scoped uniqueness guard"
        );
        client
            .execute(
                "DELETE FROM ami.code_chunks WHERE qdrant_point_id = $1",
                &[&duplicate],
            )
            .await?;
        ensure_code_index_point_id_unique_index(&client).await?;
        anyhow::ensure!(code_index_point_id_unique_index_is_current(&client).await?);
        let legacy_index_retired: bool = client
            .query_one(
                "SELECT to_regclass('ami.uq_ami_code_chunks_qdrant_collection_point_id') IS NULL",
                &[],
            )
            .await?
            .get(0);
        anyhow::ensure!(
            legacy_index_retired,
            "legacy alias-scoped index may be removed only after the global index is valid"
        );
        ensure_code_index_point_id_unique_index(&client).await?;

        client
            .execute(
                "INSERT INTO ami.code_chunks (qdrant_point_id, qdrant_collection_alias) VALUES ($1, $2)",
                &[&duplicate, &"collection-a"],
            )
            .await?;
        let duplicate_insert = client
            .execute(
                "INSERT INTO ami.code_chunks (qdrant_point_id, qdrant_collection_alias) VALUES ($1, $2)",
                &[&duplicate, &"collection-a"],
            )
            .await;
        anyhow::ensure!(
            duplicate_insert.is_err(),
            "unique index must reject a second owner for the same collection point ID"
        );
        let cross_alias_duplicate_insert = client
            .execute(
                "INSERT INTO ami.code_chunks (qdrant_point_id, qdrant_collection_alias) VALUES ($1, $2)",
                &[&duplicate, &"collection-b"],
            )
            .await;
        anyhow::ensure!(
            cross_alias_duplicate_insert.is_err(),
            "global unique index must reject the same point ID under a different alias"
        );
        let cross_alias_collision = crate::postgres::ensure_qdrant_point_ids_unclaimed(
            &client,
            "collection-b",
            &[duplicate],
        )
        .await
        .expect_err("point-ID preflight must fail closed across all aliases");
        anyhow::ensure!(
            cross_alias_collision
                .to_string()
                .contains(&duplicate.to_string()),
            "cross-alias ownership error must identify the conflicting point ID"
        );

        // Transaction-scoped reservation locks are visible to other sessions and
        // are released by rollback after a failed/aborted protected operation.
        let lock_key = crate::postgres::qdrant_point_id_advisory_lock_key(duplicate);
        let (second_client, second_connection) =
            tokio_postgres::connect(&dsn, tokio_postgres::NoTls).await?;
        tokio::spawn(async move {
            if let Err(error) = second_connection.await {
                eprintln!("isolated advisory-lock test connection ended: {error}");
            }
        });
        let reservation_transaction = client.transaction().await?;
        reservation_transaction
            .query("SELECT pg_advisory_xact_lock($1)", &[&lock_key])
            .await?;
        let blocked = second_client
            .query_one("SELECT pg_try_advisory_lock($1)", &[&lock_key])
            .await?;
        anyhow::ensure!(
            !blocked.get::<_, bool>(0),
            "second session unexpectedly acquired a reserved point-ID lock"
        );
        reservation_transaction.rollback().await?;
        let released = second_client
            .query_one("SELECT pg_try_advisory_lock($1)", &[&lock_key])
            .await?;
        anyhow::ensure!(
            released.get::<_, bool>(0),
            "transaction rollback must release the point-ID reservation lock"
        );
        let unlocked = second_client
            .query_one("SELECT pg_advisory_unlock($1)", &[&lock_key])
            .await?;
        anyhow::ensure!(
            unlocked.get::<_, bool>(0),
            "second-session test lock must release"
        );

        // Abort a task while it owns a transaction-scoped lock but keep its
        // PostgreSQL Client alive. Dropping Transaction must roll back and free it.
        let (cancel_client, cancel_connection) =
            tokio_postgres::connect(&dsn, tokio_postgres::NoTls).await?;
        tokio::spawn(async move {
            if let Err(error) = cancel_connection.await {
                eprintln!("isolated cancellation-lock test connection ended: {error}");
            }
        });
        let cancel_client = std::sync::Arc::new(tokio::sync::Mutex::new(cancel_client));
        let lock_acquired = std::sync::Arc::new(tokio::sync::Notify::new());
        let task_client = cancel_client.clone();
        let task_lock_acquired = lock_acquired.clone();
        let cancellation_task = tokio::spawn(async move {
            let mut client = task_client.lock().await;
            let transaction = client.transaction().await?;
            transaction
                .query("SELECT pg_advisory_xact_lock($1)", &[&lock_key])
                .await?;
            task_lock_acquired.notify_one();
            std::future::pending::<()>().await;
            Ok::<(), anyhow::Error>(())
        });
        lock_acquired.notified().await;
        cancellation_task.abort();
        let _ = cancellation_task.await;

        let mut acquired_after_cancel = false;
        for _ in 0..500 {
            let probe = second_client
                .query_one("SELECT pg_try_advisory_lock($1)", &[&lock_key])
                .await?;
            if probe.get::<_, bool>(0) {
                acquired_after_cancel = true;
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        anyhow::ensure!(
            acquired_after_cancel,
            "cancelling a task must drop its transaction and release the point-ID lock while the DB client remains alive"
        );
        let unlocked_after_cancel = second_client
            .query_one("SELECT pg_advisory_unlock($1)", &[&lock_key])
            .await?;
        anyhow::ensure!(
            unlocked_after_cancel.get::<_, bool>(0),
            "point-ID lock acquired after cancellation must release cleanly"
        );
        drop(cancel_client);

        client.batch_execute("DROP SCHEMA ami CASCADE").await?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires dedicated loopback PostgreSQL amai_test on port 55433"]
    async fn failed_global_index_build_preserves_legacy_alias_guard_until_retry_succeeds()
    -> Result<()> {
        let dsn = std::env::var("AMAI_TEST_POSTGRES_DSN")
            .context("AMAI_TEST_POSTGRES_DSN must point to disposable amai_test")?;
        let config = dsn.parse::<tokio_postgres::Config>()?;
        anyhow::ensure!(
            config.get_dbname() == Some("amai_test")
                && config.get_user() == Some("amai_test")
                && config.get_ports().len() == 1
                && config.get_ports()[0] == 55433,
            "global-index online-failure test is restricted to amai_test user/database on port 55433"
        );
        anyhow::ensure!(
            config.get_hosts().len() == 1
                && matches!(
                    &config.get_hosts()[0],
                    tokio_postgres::config::Host::Tcp(host)
                        if host.parse::<std::net::IpAddr>().is_ok_and(|ip| ip.is_loopback())
                ),
            "global-index online-failure test requires one literal loopback PostgreSQL host"
        );

        async fn connect_test_db(dsn: &str) -> Result<tokio_postgres::Client> {
            let (client, connection) = tokio_postgres::connect(dsn, tokio_postgres::NoTls).await?;
            tokio::spawn(async move {
                if let Err(error) = connection.await {
                    eprintln!("global-index concurrent-migration test connection ended: {error}");
                }
            });
            Ok(client)
        }

        let admin = connect_test_db(&dsn).await?;
        let mut writer = connect_test_db(&dsn).await?;
        let observer = connect_test_db(&dsn).await?;
        let migration = connect_test_db(&dsn).await?;
        admin.batch_execute(
            "DROP SCHEMA IF EXISTS ami CASCADE; CREATE SCHEMA ami; CREATE TABLE ami.code_chunks (qdrant_point_id uuid, qdrant_collection_alias text); CREATE UNIQUE INDEX uq_ami_code_chunks_qdrant_collection_point_id ON ami.code_chunks (COALESCE(qdrant_collection_alias, ''::text), qdrant_point_id)",
        ).await?;

        let race_point_id = Uuid::from_u128(0xabc_55433);
        let alias_a = String::from("collection-a");
        let alias_b = String::from("collection-b");
        admin.execute(
            "INSERT INTO ami.code_chunks (qdrant_point_id, qdrant_collection_alias) VALUES ($1, $2)",
            &[&race_point_id, &alias_a],
        ).await?;

        // Hold an uncommitted cross-alias duplicate that the migration's initial
        // duplicate scan cannot see. CREATE INDEX CONCURRENTLY must wait for this
        // writer; once committed, the global build must fail while legacy index
        // remains active.
        let writer_transaction = writer.transaction().await?;
        writer_transaction.execute(
            "INSERT INTO ami.code_chunks (qdrant_point_id, qdrant_collection_alias) VALUES ($1, $2)",
            &[&race_point_id, &alias_b],
        ).await?;
        let migration_task =
            tokio::spawn(async move { ensure_code_index_point_id_unique_index(&migration).await });

        let mut create_index_visible = false;
        for _ in 0..1000 {
            let progress: i64 = observer.query_one(
                "SELECT count(*) FROM pg_stat_progress_create_index WHERE relid = 'ami.code_chunks'::regclass AND command = 'CREATE INDEX CONCURRENTLY'",
                &[],
            ).await?.get(0);
            if progress > 0 {
                create_index_visible = true;
                break;
            }
            if migration_task.is_finished() {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        anyhow::ensure!(
            create_index_visible,
            "global concurrent index build did not become visible while the legacy writer transaction was open"
        );
        writer_transaction.commit().await?;
        let migration_result =
            tokio::time::timeout(std::time::Duration::from_secs(30), migration_task)
                .await
                .context("global-index concurrent build failure handling timed out")??;
        anyhow::ensure!(
            migration_result.is_err(),
            "global unique index must fail when a cross-alias duplicate is committed during concurrent build"
        );
        let legacy_index_still_valid: bool = observer.query_one(
            "SELECT EXISTS (SELECT 1 FROM pg_index WHERE indexrelid = to_regclass('ami.uq_ami_code_chunks_qdrant_collection_point_id') AND indisvalid AND indisready AND indisunique)",
            &[],
        ).await?.get(0);
        anyhow::ensure!(
            legacy_index_still_valid,
            "a failed global index build must not remove the legacy alias-scoped unique guard"
        );

        admin
            .execute(
                "DELETE FROM ami.code_chunks WHERE qdrant_point_id = $1",
                &[&race_point_id],
            )
            .await?;
        ensure_code_index_point_id_unique_index(&admin).await?;
        anyhow::ensure!(
            code_index_point_id_unique_index_is_current(&admin).await?,
            "retry after duplicate repair must install and validate the global unique guard"
        );
        let legacy_index_retired: bool = admin
            .query_one(
                "SELECT to_regclass('ami.uq_ami_code_chunks_qdrant_collection_point_id') IS NULL",
                &[],
            )
            .await?
            .get(0);
        anyhow::ensure!(
            legacy_index_retired,
            "legacy index may be retired after the retried global index is valid"
        );
        admin.batch_execute("DROP SCHEMA ami CASCADE").await?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires AMAI_TEST_POSTGRES_DSN pointing only to a disposable amai_test database"]
    async fn concurrent_upgrade_is_idempotent_and_repairs_a_mismatched_index() -> Result<()> {
        let dsn = std::env::var("AMAI_TEST_POSTGRES_DSN")
            .context("AMAI_TEST_POSTGRES_DSN must point to a disposable amai_test database")?;
        let target = dsn.split('?').next().unwrap_or(&dsn);
        anyhow::ensure!(
            target.ends_with("/amai_test"),
            "refusing to run hydration-index upgrade test outside a database named amai_test"
        );
        let (client, connection) = tokio_postgres::connect(&dsn, tokio_postgres::NoTls).await?;
        tokio::spawn(async move {
            if let Err(error) = connection.await {
                eprintln!("isolated hydration-index test connection ended: {error}");
            }
        });

        client
            .batch_execute(
                "DROP SCHEMA IF EXISTS ami CASCADE; CREATE SCHEMA ami; CREATE TABLE ami.code_chunks (qdrant_point_id uuid, project_id uuid, namespace_id uuid, document_id uuid, qdrant_collection_alias text)",
            )
            .await?;
        anyhow::ensure!(!code_index_hydration_index_is_current(&client).await?);

        ensure_code_index_hydration_index(&client).await?;
        anyhow::ensure!(code_index_hydration_index_is_current(&client).await?);
        ensure_code_index_hydration_index(&client).await?;
        anyhow::ensure!(code_index_hydration_index_is_current(&client).await?);

        client
            .batch_execute("DROP INDEX CONCURRENTLY ami.idx_ami_chunks_qdrant_hydration_scope")
            .await?;
        client
            .batch_execute(
                "CREATE INDEX idx_ami_chunks_qdrant_hydration_scope ON ami.code_chunks (project_id)",
            )
            .await?;
        anyhow::ensure!(!code_index_hydration_index_is_current(&client).await?);

        ensure_code_index_hydration_index(&client).await?;
        anyhow::ensure!(code_index_hydration_index_is_current(&client).await?);
        client.batch_execute("DROP SCHEMA ami CASCADE").await?;
        Ok(())
    }
}
