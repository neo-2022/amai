#[cfg(test)]
mod integration_tests {
    use crate::config::AppConfig;
    use crate::postgres::{
        MemoryCardForgetSource, configured_cli_memory_principal_code, ensure_mcp_memory_principal,
        forget_memory_card_with_admission, get_memory_card, memory_card_delete_allowed,
        memory_card_read_allowed, memory_principal_can_write_scope,
    };
    use anyhow::Result;
    use serde_json::{Value, json};
    use tokio_postgres::Client;
    use uuid::Uuid;

    async fn create_project(
        client: &Client,
        workspace_id: Uuid,
        code: &str,
        visibility_scope: &str,
        suffix: &str,
    ) -> Result<(Uuid, Uuid)> {
        let display_name = format!("Memory access test {code}");
        let repo_root = format!("/tmp/amai-memory-access-{suffix}-{code}");
        let project_id: Uuid = client
            .query_one(
                r#"
                INSERT INTO ami.projects (
                    workspace_id, code, display_name, repo_root, visibility_scope, status
                )
                VALUES ($1, $2, $3, $4, $5, 'active')
                RETURNING project_id
                "#,
                &[
                    &workspace_id,
                    &code,
                    &display_name,
                    &repo_root,
                    &visibility_scope,
                ],
            )
            .await?
            .get(0);
        let namespace_code = "continuity";
        let namespace_name = "Continuity";
        let namespace_id: Uuid = client
            .query_one(
                r#"
                INSERT INTO ami.namespaces (project_id, code, display_name, retrieval_mode)
                VALUES ($1, $2, $3, 'local_strict')
                RETURNING namespace_id
                "#,
                &[&project_id, &namespace_code, &namespace_name],
            )
            .await?
            .get(0);
        Ok((project_id, namespace_id))
    }

    async fn create_agent(
        client: &Client,
        workspace_id: Uuid,
        code: &str,
        team_id: Option<Uuid>,
        role_id: Option<Uuid>,
    ) -> Result<Uuid> {
        let display_name = format!("Memory access agent {code}");
        let metadata = json!({});
        let agent_id: Uuid = client
            .query_one(
                r#"
                INSERT INTO ami.agents (
                    code, display_name, workspace_id, team_id, role_id,
                    visibility_scope, status, metadata
                )
                VALUES ($1, $2, $3, $4, $5, 'agent_private', 'active', $6)
                RETURNING agent_id
                "#,
                &[
                    &code,
                    &display_name,
                    &workspace_id,
                    &team_id,
                    &role_id,
                    &metadata,
                ],
            )
            .await?
            .get(0);
        Ok(agent_id)
    }

    async fn create_test_card(
        client: &Client,
        project_id: Uuid,
        namespace_id: Uuid,
        title: &str,
        scope: Option<&str>,
        sensitivity: Option<&str>,
        owner_agent_code: Option<&str>,
        team_id: Option<Uuid>,
        team_code: Option<&str>,
        scope_allowed: Option<bool>,
        verification_state: &str,
    ) -> Result<Uuid> {
        let mut provenance: Value = json!({});
        if let Some(scope) = scope {
            provenance["visibility_scope"] = json!(scope);
            provenance["stage2_runtime"]["policy_and_scope_filter"]["visibility_scope"] =
                json!(scope);
        }
        if let Some(sensitivity) = sensitivity {
            provenance["sensitivity_class"] = json!(sensitivity);
            provenance["stage2_runtime"]["policy_and_scope_filter"]["sensitivity_class"] =
                json!(sensitivity);
        }
        if let Some(owner_agent_code) = owner_agent_code {
            provenance["owner_agent_code"] = json!(owner_agent_code);
        }
        if let Some(team_id) = team_id {
            provenance["team_id"] = json!(team_id.to_string());
        }
        if let Some(team_code) = team_code {
            provenance["team_code"] = json!(team_code);
        }
        if let Some(scope_allowed) = scope_allowed {
            provenance["stage2_runtime"]["policy_and_scope_filter"]["scope_allowed"] =
                json!(scope_allowed);
        }
        let memory_card_id: Uuid = client
            .query_one(
                r#"
                INSERT INTO ami.memory_cards (
                    project_id, namespace_id, title, summary, body, provenance,
                    verification_state, derivation_kind, candidate_class, source_kind
                )
                VALUES ($1, $2, $3, $3, $3, $4, $5, 'operator_write', 'fact', 'mcp_agent_remember')
                RETURNING memory_card_id
                "#,
                &[
                    &project_id,
                    &namespace_id,
                    &title,
                    &provenance,
                    &verification_state,
                ],
            )
            .await?
            .get(0);
        Ok(memory_card_id)
    }

    async fn create_policy(
        client: &Client,
        workspace_id: Uuid,
        project_id: Uuid,
        code: &str,
        scope: &str,
        team_id: Option<Uuid>,
        role_id: Option<Uuid>,
        precedence: i32,
        can_read: bool,
    ) -> Result<Uuid> {
        let display_name = format!("Memory access policy {code}");
        let access_policy_id: Uuid = client
            .query_one(
                r#"
                INSERT INTO ami.access_policies (
                    workspace_id, team_id, project_id, role_id, code, display_name,
                    object_class, scope_type, precedence, can_read, status
                )
                VALUES ($1, $2, $3, $4, $5, $6, 'fact', $7, $8, $9, 'active')
                RETURNING access_policy_id
                "#,
                &[
                    &workspace_id,
                    &team_id,
                    &project_id,
                    &role_id,
                    &code,
                    &display_name,
                    &scope,
                    &precedence,
                    &can_read,
                ],
            )
            .await?
            .get(0);
        Ok(access_policy_id)
    }

    #[tokio::test]
    async fn cli_forget_retracts_owned_cards_and_fails_closed_for_foreign_scope_or_owner()
    -> Result<()> {
        let cfg = AppConfig::from_env().expect("isolated test configuration");
        let client = crate::postgres::connect_admin(&cfg)
            .await
            .expect("isolated test database connection");
        client.batch_execute("BEGIN").await?;

        let result: Result<()> = async {
            let suffix = Uuid::new_v4().simple().to_string();
            let cli_code = configured_cli_memory_principal_code()?;
            anyhow::ensure!(!cli_code.is_empty(), "CLI principal must come from the registry");
            let workspace_id: Uuid = client
                .query_one(
                    "SELECT workspace_id FROM ami.workspaces WHERE code = 'default' AND status = 'active'",
                    &[],
                )
                .await?
                .get(0);
            let owner_project_code = format!("memory-cli-forget-owner-{suffix}");
            let foreign_project_code = format!("memory-cli-forget-foreign-{suffix}");
            let (owner_project_id, owner_namespace_id) =
                create_project(&client, workspace_id, &owner_project_code, "project_shared", &suffix).await?;
            let (_foreign_project_id, _foreign_namespace_id) =
                create_project(&client, workspace_id, &foreign_project_code, "project_shared", &suffix).await?;
            let cli_owned_card = create_test_card(
                &client,
                owner_project_id,
                owner_namespace_id,
                "CLI-owned forget fixture",
                Some("project_shared"),
                Some("internal"),
                Some(&cli_code),
                None,
                None,
                Some(true),
                "verified",
            )
            .await?;
            let wrong_scope_result = forget_memory_card_with_admission(
                &client,
                &cli_code,
                &foreign_project_code,
                "continuity",
                cli_owned_card,
                Some("wrong project must be denied"),
                MemoryCardForgetSource::Cli,
            )
            .await;
            anyhow::ensure!(wrong_scope_result.is_err(), "a card from another project must not be forgotten through this scope");
            let still_current = get_memory_card(&client, cli_owned_card).await?;
            anyhow::ensure!(still_current.truth_state == "current" && still_current.status == "active");

            let reason = forget_memory_card_with_admission(
                &client,
                &cli_code,
                &owner_project_code,
                "continuity",
                cli_owned_card,
                Some("obsolete CLI-owned fact"),
                MemoryCardForgetSource::Cli,
            )
            .await?;
            anyhow::ensure!(reason == "obsolete CLI-owned fact");
            let retracted = get_memory_card(&client, cli_owned_card).await?;
            anyhow::ensure!(retracted.truth_state == "retracted" && retracted.status == "inactive");
            let transition_count: i64 = client
                .query_one(
                    "SELECT COUNT(*)::bigint FROM ami.memory_card_transitions WHERE memory_card_id = $1 AND transition_source = 'cli_memory_forget' AND transition_reason = $2 AND to_truth_state = 'retracted' AND to_status = 'inactive'",
                    &[&cli_owned_card, &reason],
                )
                .await?
                .get(0);
            anyhow::ensure!(transition_count == 1, "CLI forget must write exactly one audited retraction transition");
            let repeated_forget = forget_memory_card_with_admission(
                &client,
                &cli_code,
                &owner_project_code,
                "continuity",
                cli_owned_card,
                Some("duplicate retraction must fail closed"),
                MemoryCardForgetSource::Cli,
            )
            .await;
            anyhow::ensure!(repeated_forget.is_err(), "an already retracted card must not be transitioned twice");
            let transition_count_after_retry: i64 = client
                .query_one(
                    "SELECT COUNT(*)::bigint FROM ami.memory_card_transitions WHERE memory_card_id = $1 AND transition_source = 'cli_memory_forget' AND to_truth_state = 'retracted' AND to_status = 'inactive'",
                    &[&cli_owned_card],
                )
                .await?
                .get(0);
            anyhow::ensure!(transition_count_after_retry == 1, "a denied repeated forget must not append another audit transition");

            let stranger_code = format!("memory-cli-forget-stranger-{suffix}");
            create_agent(&client, workspace_id, &stranger_code, None, None).await?;
            let stranger_card = create_test_card(
                &client,
                owner_project_id,
                owner_namespace_id,
                "Foreign-owner forget fixture",
                Some("project_shared"),
                Some("internal"),
                Some(&stranger_code),
                None,
                None,
                Some(true),
                "verified",
            )
            .await?;
            let denied_result = forget_memory_card_with_admission(
                &client,
                &cli_code,
                &owner_project_code,
                "continuity",
                stranger_card,
                Some("must not cross owner boundary"),
                MemoryCardForgetSource::Cli,
            )
            .await;
            anyhow::ensure!(denied_result.is_err(), "CLI must not forget another agent's card without can_delete policy");
            let untouched = get_memory_card(&client, stranger_card).await?;
            anyhow::ensure!(untouched.truth_state == "current" && untouched.status == "active");

            let role_code = format!("memory-cli-forget-role-{suffix}");
            let role_name = format!("Memory CLI forget role {suffix}");
            let role_id: Uuid = client
                .query_one(
                    "INSERT INTO ami.agent_roles (workspace_id, code, display_name, status) VALUES ($1, $2, $3, 'active') RETURNING role_id",
                    &[&workspace_id, &role_code, &role_name],
                )
                .await?
                .get(0);
            client
                .execute(
                    "UPDATE ami.agents SET role_id = $2 WHERE code = $1",
                    &[&cli_code, &role_id],
                )
                .await?;
            let broad_allow_code = format!("memory-cli-forget-broad-allow-{suffix}");
            client
                .execute(
                    r#"
                    INSERT INTO ami.access_policies (
                        workspace_id, code, display_name, object_class, scope_type,
                        precedence, can_read, can_delete, status
                    )
                    VALUES ($1, $2, $3, 'fact', 'project_shared', 100000, TRUE, TRUE, 'active')
                    "#,
                    &[&workspace_id, &broad_allow_code, &format!("Broad delete allow {suffix}")],
                )
                .await?;
            let specific_deny_code = format!("memory-cli-forget-specific-deny-{suffix}");
            client
                .execute(
                    r#"
                    INSERT INTO ami.access_policies (
                        workspace_id, project_id, role_id, code, display_name,
                        object_class, scope_type, precedence, can_read, can_delete, status
                    )
                    VALUES ($1, $2, $3, $4, $5, 'fact', 'project_shared', 1, TRUE, FALSE, 'active')
                    "#,
                    &[
                        &workspace_id,
                        &owner_project_id,
                        &role_id,
                        &specific_deny_code,
                        &format!("Specific role-bound delete deny {suffix}"),
                    ],
                )
                .await?;
            let specific_deny_result = forget_memory_card_with_admission(
                &client,
                &cli_code,
                &owner_project_code,
                "continuity",
                stranger_card,
                Some("specific deny must beat broad allow"),
                MemoryCardForgetSource::Cli,
            )
            .await;
            anyhow::ensure!(
                specific_deny_result.is_err(),
                "a project/role-specific delete deny must outrank a broad workspace allow"
            );
            let still_denied = get_memory_card(&client, stranger_card).await?;
            anyhow::ensure!(still_denied.truth_state == "current" && still_denied.status == "active");

            let specific_allow_code = format!("memory-cli-forget-specific-allow-{suffix}");
            client
                .execute(
                    r#"
                    INSERT INTO ami.access_policies (
                        workspace_id, project_id, role_id, code, display_name,
                        object_class, scope_type, precedence, can_read, can_delete, status
                    )
                    VALUES ($1, $2, $3, $4, $5, 'fact', 'project_shared', 2, TRUE, TRUE, 'active')
                    "#,
                    &[
                        &workspace_id,
                        &owner_project_id,
                        &role_id,
                        &specific_allow_code,
                        &format!("Specific role-bound delete allow {suffix}"),
                    ],
                )
                .await?;
            let granted_reason = forget_memory_card_with_admission(
                &client,
                &cli_code,
                &owner_project_code,
                "continuity",
                stranger_card,
                Some("explicit can_delete grant"),
                MemoryCardForgetSource::Cli,
            )
            .await?;
            anyhow::ensure!(granted_reason == "explicit can_delete grant");
            let granted_card = get_memory_card(&client, stranger_card).await?;
            anyhow::ensure!(granted_card.truth_state == "retracted" && granted_card.status == "inactive");
            let grant_transition_count: i64 = client
                .query_one(
                    "SELECT COUNT(*)::bigint FROM ami.memory_card_transitions WHERE memory_card_id = $1 AND transition_source = 'cli_memory_forget' AND transition_reason = $2 AND to_truth_state = 'retracted' AND to_status = 'inactive'",
                    &[&stranger_card, &granted_reason],
                )
                .await?
                .get(0);
            anyhow::ensure!(grant_transition_count == 1, "explicit can_delete must write an audited retraction transition");

            // A policy row can remain active after its bound role is disabled. That
            // must not preserve can_delete authority for a foreign-owned card.
            client
                .execute(
                    "UPDATE ami.access_policies SET can_delete = FALSE WHERE code = $1",
                    &[&broad_allow_code],
                )
                .await?;
            let role_guard_card = create_test_card(
                &client,
                owner_project_id,
                owner_namespace_id,
                "Inactive-role delete guard fixture",
                Some("project_shared"),
                Some("internal"),
                Some(&stranger_code),
                None,
                None,
                Some(true),
                "verified",
            )
            .await?;
            let role_guard_code = format!("memory-cli-forget-disabled-role-{suffix}");
            let role_guard_id: Uuid = client
                .query_one(
                    "INSERT INTO ami.agent_roles (workspace_id, code, display_name, status) VALUES ($1, $2, $3, 'active') RETURNING role_id",
                    &[&workspace_id, &role_guard_code, &format!("Disabled role guard {suffix}")],
                )
                .await?
                .get(0);
            client
                .execute(
                    "UPDATE ami.agents SET role_id = $2, team_id = NULL WHERE code = $1",
                    &[&cli_code, &role_guard_id],
                )
                .await?;
            let role_guard_policy_code = format!("memory-cli-forget-disabled-role-policy-{suffix}");
            client
                .execute(
                    r#"
                    INSERT INTO ami.access_policies (
                        workspace_id, project_id, role_id, code, display_name,
                        object_class, scope_type, precedence, can_read, can_delete, status
                    )
                    VALUES ($1, $2, $3, $4, $5, 'fact', 'project_shared', 10, TRUE, TRUE, 'active')
                    "#,
                    &[
                        &workspace_id,
                        &owner_project_id,
                        &role_guard_id,
                        &role_guard_policy_code,
                        &format!("Disabled-role can_delete grant {suffix}"),
                    ],
                )
                .await?;
            client
                .execute(
                    "UPDATE ami.agent_roles SET status = 'disabled' WHERE role_id = $1",
                    &[&role_guard_id],
                )
                .await?;
            let inactive_role_result = forget_memory_card_with_admission(
                &client,
                &cli_code,
                &owner_project_code,
                "continuity",
                role_guard_card,
                Some("disabled role must not retain delete access"),
                MemoryCardForgetSource::Cli,
            )
            .await;
            anyhow::ensure!(inactive_role_result.is_err(), "a disabled role must not authorize forget even when its policy row remains active");
            let inactive_role_card = get_memory_card(&client, role_guard_card).await?;
            anyhow::ensure!(inactive_role_card.truth_state == "current" && inactive_role_card.status == "active");

            // The same invariant applies to a team-bound grant after the team is disabled.
            let team_guard_card = create_test_card(
                &client,
                owner_project_id,
                owner_namespace_id,
                "Inactive-team delete guard fixture",
                Some("project_shared"),
                Some("internal"),
                Some(&stranger_code),
                None,
                None,
                Some(true),
                "verified",
            )
            .await?;
            let team_guard_code = format!("memory-cli-forget-disabled-team-{suffix}");
            let team_guard_id: Uuid = client
                .query_one(
                    "INSERT INTO ami.teams (workspace_id, code, display_name, status) VALUES ($1, $2, $3, 'active') RETURNING team_id",
                    &[&workspace_id, &team_guard_code, &format!("Disabled team guard {suffix}")],
                )
                .await?
                .get(0);
            let team_guard_role_code = format!("memory-cli-forget-team-role-{suffix}");
            let team_guard_role_id: Uuid = client
                .query_one(
                    "INSERT INTO ami.agent_roles (workspace_id, code, display_name, status) VALUES ($1, $2, $3, 'active') RETURNING role_id",
                    &[&workspace_id, &team_guard_role_code, &format!("Team guard role {suffix}")],
                )
                .await?
                .get(0);
            client
                .execute(
                    "UPDATE ami.agents SET role_id = $2, team_id = $3 WHERE code = $1",
                    &[&cli_code, &team_guard_role_id, &team_guard_id],
                )
                .await?;
            let team_guard_policy_code = format!("memory-cli-forget-disabled-team-policy-{suffix}");
            client
                .execute(
                    r#"
                    INSERT INTO ami.access_policies (
                        workspace_id, project_id, team_id, code, display_name,
                        object_class, scope_type, precedence, can_read, can_delete, status
                    )
                    VALUES ($1, $2, $3, $4, $5, 'fact', 'project_shared', 10, TRUE, TRUE, 'active')
                    "#,
                    &[
                        &workspace_id,
                        &owner_project_id,
                        &team_guard_id,
                        &team_guard_policy_code,
                        &format!("Disabled-team can_delete grant {suffix}"),
                    ],
                )
                .await?;
            client
                .execute(
                    "UPDATE ami.teams SET status = 'disabled' WHERE team_id = $1",
                    &[&team_guard_id],
                )
                .await?;
            let inactive_team_result = forget_memory_card_with_admission(
                &client,
                &cli_code,
                &owner_project_code,
                "continuity",
                team_guard_card,
                Some("disabled team must not retain delete access"),
                MemoryCardForgetSource::Cli,
            )
            .await;
            anyhow::ensure!(inactive_team_result.is_err(), "a disabled team must not authorize forget even when its policy row remains active");
            let inactive_team_card = get_memory_card(&client, team_guard_card).await?;
            anyhow::ensure!(inactive_team_card.truth_state == "current" && inactive_team_card.status == "active");

            let mcp_code = "amai-mcp-v1-hermes";
            ensure_mcp_memory_principal(&client, mcp_code).await?;
            let mcp_owned_card = create_test_card(
                &client,
                owner_project_id,
                owner_namespace_id,
                "MCP-owned forget fixture",
                Some("project_shared"),
                Some("internal"),
                Some(mcp_code),
                None,
                None,
                Some(true),
                "verified",
            )
            .await?;
            let mcp_reason = forget_memory_card_with_admission(
                &client,
                mcp_code,
                &owner_project_code,
                "continuity",
                mcp_owned_card,
                Some("MCP shared forget path"),
                MemoryCardForgetSource::Mcp,
            )
            .await?;
            anyhow::ensure!(mcp_reason == "MCP shared forget path");
            let mcp_retracted = get_memory_card(&client, mcp_owned_card).await?;
            anyhow::ensure!(mcp_retracted.truth_state == "retracted" && mcp_retracted.status == "inactive");
            let mcp_transition_count: i64 = client
                .query_one(
                    "SELECT COUNT(*)::bigint FROM ami.memory_card_transitions WHERE memory_card_id = $1 AND transition_source = 'mcp_memory_forget' AND transition_reason = $2 AND to_truth_state = 'retracted' AND to_status = 'inactive'",
                    &[&mcp_owned_card, &mcp_reason],
                )
                .await?
                .get(0);
            anyhow::ensure!(mcp_transition_count == 1, "MCP and CLI must share the audited forget transition path");
            Ok(())
        }
        .await;
        let rollback = client.batch_execute("ROLLBACK").await;
        result?;
        rollback?;
        Ok(())
    }

    #[tokio::test]
    async fn memory_read_admission_enforces_identity_scope_sensitivity_and_policy() {
        let cfg = AppConfig::from_env().expect("isolated test configuration");
        let client = crate::postgres::connect_admin(&cfg)
            .await
            .expect("isolated test database connection");
        client
            .batch_execute("BEGIN")
            .await
            .expect("begin isolated transaction");

        let result = async {
            let suffix = Uuid::new_v4().simple().to_string();
            client
                .execute(
                    "DELETE FROM ami.agents WHERE code = 'amai-mcp-v1-vscode'",
                    &[],
                )
                .await?;
            ensure_mcp_memory_principal(&client, "amai-mcp-v1-vscode").await?;
            let principal_status: String = client
                .query_one(
                    "SELECT status FROM ami.agents WHERE code = 'amai-mcp-v1-vscode'",
                    &[],
                )
                .await?
                .get(0);
            assert_eq!(principal_status, "active");
            let unknown_principal_code = format!("not-registered-memory-principal-{suffix}");
            let default_workspace_id: Uuid = client
                .query_one(
                    "SELECT workspace_id FROM ami.workspaces WHERE code = 'default' AND status = 'active'",
                    &[],
                )
                .await?
                .get(0);
            client
                .execute(
                    "INSERT INTO ami.agents (code, display_name, workspace_id, visibility_scope, status) VALUES ($1, $2, $3, 'agent_private', 'active')",
                    &[&unknown_principal_code, &unknown_principal_code, &default_workspace_id],
                )
                .await?;
            assert!(
                ensure_mcp_memory_principal(&client, &unknown_principal_code)
                    .await
                    .is_err(),
                "an existing but unregistered principal must not be impersonated"
            );
            let workspace_code = format!("amai-memory-read-{suffix}");
            let workspace_name = format!("Amai memory read test {suffix}");
            let workspace_id: Uuid = client
                .query_one(
                    "INSERT INTO ami.workspaces (code, display_name, status) VALUES ($1, $2, 'active') RETURNING workspace_id",
                    &[&workspace_code, &workspace_name],
                )
                .await?
                .get(0);
            let foreign_workspace_code = format!("amai-memory-foreign-{suffix}");
            let foreign_workspace_name = format!("Amai foreign workspace {suffix}");
            let foreign_workspace_id: Uuid = client
                .query_one(
                    "INSERT INTO ami.workspaces (code, display_name, status) VALUES ($1, $2, 'active') RETURNING workspace_id",
                    &[&foreign_workspace_code, &foreign_workspace_name],
                )
                .await?
                .get(0);
            client
                .execute(
                    "DELETE FROM ami.agents WHERE code = 'amai-mcp-v1-hermes'",
                    &[],
                )
                .await?;
            client
                .execute(
                    "INSERT INTO ami.agents (code, display_name, workspace_id, visibility_scope, status) VALUES ('amai-mcp-v1-hermes', $1, $2, 'agent_private', 'active')",
                    &[&format!("Misbound registered Hermes {suffix}"), &foreign_workspace_id],
                )
                .await?;
            assert!(
                ensure_mcp_memory_principal(&client, "amai-mcp-v1-hermes")
                    .await
                    .is_err(),
                "registered principal codes bound to a foreign workspace must be rejected"
            );

            let team_a_code = format!("memory-team-a-{suffix}");
            let team_a_name = format!("Memory team A {suffix}");
            let team_a_id: Uuid = client
                .query_one(
                    "INSERT INTO ami.teams (workspace_id, code, display_name, status) VALUES ($1, $2, $3, 'active') RETURNING team_id",
                    &[&workspace_id, &team_a_code, &team_a_name],
                )
                .await?
                .get(0);
            let team_b_code = format!("memory-team-b-{suffix}");
            let team_b_name = format!("Memory team B {suffix}");
            let team_b_id: Uuid = client
                .query_one(
                    "INSERT INTO ami.teams (workspace_id, code, display_name, status) VALUES ($1, $2, $3, 'active') RETURNING team_id",
                    &[&workspace_id, &team_b_code, &team_b_name],
                )
                .await?
                .get(0);
            let role_a_code = format!("memory-role-a-{suffix}");
            let role_a_name = format!("Memory role A {suffix}");
            let role_a_id: Uuid = client
                .query_one(
                    "INSERT INTO ami.agent_roles (workspace_id, code, display_name, status) VALUES ($1, $2, $3, 'active') RETURNING role_id",
                    &[&workspace_id, &role_a_code, &role_a_name],
                )
                .await?
                .get(0);
            let role_b_code = format!("memory-role-b-{suffix}");
            let role_b_name = format!("Memory role B {suffix}");
            let role_b_id: Uuid = client
                .query_one(
                    "INSERT INTO ami.agent_roles (workspace_id, code, display_name, status) VALUES ($1, $2, $3, 'active') RETURNING role_id",
                    &[&workspace_id, &role_b_code, &role_b_name],
                )
                .await?
                .get(0);

            let principal_code = format!("memory-reader-{suffix}");
            let principal_id = create_agent(
                &client,
                workspace_id,
                &principal_code,
                Some(team_a_id),
                Some(role_a_id),
            )
            .await?;
            let stranger_code = format!("memory-stranger-{suffix}");
            let _stranger_id = create_agent(
                &client,
                workspace_id,
                &stranger_code,
                Some(team_b_id),
                Some(role_b_id),
            )
            .await?;
            let foreign_principal_code = format!("memory-foreign-reader-{suffix}");
            create_agent(
                &client,
                foreign_workspace_id,
                &foreign_principal_code,
                None,
                None,
            )
            .await?;

            let (project_id, namespace_id) = create_project(
                &client,
                workspace_id,
                &format!("amai-memory-project-{suffix}"),
                "project_shared",
                &suffix,
            )
            .await?;
            assert!(
                memory_principal_can_write_scope(
                    &client,
                    &principal_code,
                    project_id,
                    namespace_id
                )
                .await?
            );
            assert!(
                !memory_principal_can_write_scope(
                    &client,
                    &foreign_principal_code,
                    project_id,
                    namespace_id
                )
                .await?,
                "a principal from another workspace must not write into this scope",
            );

            // Explicit cross-project grants tied to a disabled role/team must not
            // survive deactivation. Exercise both read and write admission lanes.
            let guarded_project_code = format!("amai-memory-guarded-cross-project-{suffix}");
            let (guarded_project_id, guarded_namespace_id) = create_project(
                &client,
                workspace_id,
                &guarded_project_code,
                "cross_project_linked",
                &suffix,
            )
            .await?;
            let guarded_card = create_test_card(
                &client,
                guarded_project_id,
                guarded_namespace_id,
                "cross-project role/team guard",
                Some("cross_project_linked"),
                Some("internal"),
                Some(&principal_code),
                None,
                None,
                Some(true),
                "verified",
            )
            .await?;
            let role_guard_policy_code = format!("memory-role-active-grant-{suffix}");
            client
                .execute(
                    r#"
                    INSERT INTO ami.access_policies (
                        workspace_id, project_id, role_id, code, display_name,
                        object_class, scope_type, precedence, can_read, can_write, status
                    )
                    VALUES ($1, $2, $3, $4, $5, 'fact', 'cross_project_linked', 100, TRUE, TRUE, 'active')
                    "#,
                    &[
                        &workspace_id,
                        &guarded_project_id,
                        &role_a_id,
                        &role_guard_policy_code,
                        &format!("Role-bound cross-project grant {suffix}"),
                    ],
                )
                .await?;
            assert!(memory_principal_can_write_scope(&client, &principal_code, guarded_project_id, guarded_namespace_id).await?);
            assert!(memory_card_read_allowed(&client, &principal_code, guarded_project_id, guarded_namespace_id, guarded_card).await?);
            client
                .execute("UPDATE ami.agent_roles SET status = 'disabled' WHERE role_id = $1", &[&role_a_id])
                .await?;
            assert!(!memory_principal_can_write_scope(&client, &principal_code, guarded_project_id, guarded_namespace_id).await?, "disabled role must not retain cross-project write authority");
            assert!(!memory_card_read_allowed(&client, &principal_code, guarded_project_id, guarded_namespace_id, guarded_card).await?, "disabled role must not retain cross-project read authority");
            client
                .execute("UPDATE ami.agent_roles SET status = 'active' WHERE role_id = $1", &[&role_a_id])
                .await?;
            client
                .execute("UPDATE ami.access_policies SET status = 'disabled' WHERE code = $1", &[&role_guard_policy_code])
                .await?;

            let team_guard_policy_code = format!("memory-team-active-grant-{suffix}");
            client
                .execute(
                    r#"
                    INSERT INTO ami.access_policies (
                        workspace_id, project_id, team_id, code, display_name,
                        object_class, scope_type, precedence, can_read, can_write, status
                    )
                    VALUES ($1, $2, $3, $4, $5, 'fact', 'cross_project_linked', 100, TRUE, TRUE, 'active')
                    "#,
                    &[
                        &workspace_id,
                        &guarded_project_id,
                        &team_a_id,
                        &team_guard_policy_code,
                        &format!("Team-bound cross-project grant {suffix}"),
                    ],
                )
                .await?;
            assert!(memory_principal_can_write_scope(&client, &principal_code, guarded_project_id, guarded_namespace_id).await?);
            assert!(memory_card_read_allowed(&client, &principal_code, guarded_project_id, guarded_namespace_id, guarded_card).await?);
            client
                .execute("UPDATE ami.teams SET status = 'disabled' WHERE team_id = $1", &[&team_a_id])
                .await?;
            assert!(!memory_principal_can_write_scope(&client, &principal_code, guarded_project_id, guarded_namespace_id).await?, "disabled team must not retain cross-project write authority");
            assert!(!memory_card_read_allowed(&client, &principal_code, guarded_project_id, guarded_namespace_id, guarded_card).await?, "disabled team must not retain cross-project read authority");
            client
                .execute("UPDATE ami.teams SET status = 'active' WHERE team_id = $1", &[&team_a_id])
                .await?;

            assert!(
                !memory_card_read_allowed(
                    &client,
                    "memory-missing-principal",
                    project_id,
                    namespace_id,
                    Uuid::new_v4()
                )
                .await?
            );

            let shared_card = create_test_card(
                &client,
                project_id,
                namespace_id,
                "needle",
                Some("project_shared"),
                Some("internal"),
                Some(&principal_code),
                None,
                None,
                Some(true),
                "verified",
            )
            .await?;
            assert!(
                memory_card_read_allowed(
                    &client,
                    &principal_code,
                    project_id,
                    namespace_id,
                    shared_card
                )
                .await?
            );
            assert!(
                memory_card_read_allowed(
                    &client,
                    &stranger_code,
                    project_id,
                    namespace_id,
                    shared_card
                )
                .await?
            );
            assert!(
                memory_card_delete_allowed(
                    &client,
                    &principal_code,
                    project_id,
                    namespace_id,
                    shared_card
                )
                .await?
            );
            assert!(
                !memory_card_delete_allowed(
                    &client,
                    &stranger_code,
                    project_id,
                    namespace_id,
                    shared_card
                )
                .await?
            );
            let delete_policy_code = format!("memory-delete-role-{suffix}");
            let delete_policy_name = format!("Memory delete role {suffix}");
            client
                .execute(
                    r#"
                    INSERT INTO ami.access_policies (
                        workspace_id, project_id, role_id, code, display_name,
                        object_class, scope_type, precedence, can_read, can_delete, status
                    )
                    VALUES ($1, $2, $3, $4, $5, 'fact', 'project_shared', 100, TRUE, TRUE, 'active')
                    "#,
                    &[
                        &workspace_id,
                        &project_id,
                        &role_b_id,
                        &delete_policy_code,
                        &delete_policy_name,
                    ],
                )
                .await?;
            assert!(
                memory_card_delete_allowed(
                    &client,
                    &stranger_code,
                    project_id,
                    namespace_id,
                    shared_card
                )
                .await?,
                "explicit role-bound can_delete grant must authorize forget",
            );

            let source_sensitivity_downgrade_card = create_test_card(
                &client,
                project_id,
                namespace_id,
                "source sensitivity downgrade",
                Some("project_shared"),
                Some("internal"),
                Some(&principal_code),
                None,
                None,
                Some(true),
                "verified",
            )
            .await?;
            client
                .execute(
                    "UPDATE ami.memory_cards SET provenance = provenance || jsonb_build_object('auto_extract_source_policy', jsonb_build_object('sensitivity_class', 'confidential')) WHERE memory_card_id = $1",
                    &[&source_sensitivity_downgrade_card],
                )
                .await?;
            assert!(
                !memory_card_read_allowed(
                    &client,
                    &principal_code,
                    project_id,
                    namespace_id,
                    source_sensitivity_downgrade_card,
                )
                .await?,
                "source-policy sensitivity must not be downgraded by effective card metadata",
            );
            let source_scope_narrowing_card = create_test_card(
                &client,
                project_id,
                namespace_id,
                "source scope narrowing",
                Some("agent_private"),
                Some("internal"),
                Some(&principal_code),
                None,
                None,
                Some(true),
                "verified",
            )
            .await?;
            client
                .execute(
                    "UPDATE ami.memory_cards SET provenance = provenance || jsonb_build_object('auto_extract_source_policy', jsonb_build_object('visibility_scope', 'project_shared', 'sensitivity_class', 'internal')) WHERE memory_card_id = $1",
                    &[&source_scope_narrowing_card],
                )
                .await?;
            assert!(
                memory_card_read_allowed(
                    &client,
                    &principal_code,
                    project_id,
                    namespace_id,
                    source_scope_narrowing_card,
                )
                .await?,
                "narrowing a source policy to an owner-private card must remain readable by its owner",
            );
            assert!(
                !memory_card_read_allowed(
                    &client,
                    &stranger_code,
                    project_id,
                    namespace_id,
                    source_scope_narrowing_card,
                )
                .await?,
                "narrowing a source policy to owner-private must not expose it to other agents",
            );

            let source_scope_widening_card = create_test_card(
                &client,
                project_id,
                namespace_id,
                "source scope widening",
                Some("project_shared"),
                Some("internal"),
                Some(&principal_code),
                None,
                None,
                Some(true),
                "verified",
            )
            .await?;
            client
                .execute(
                    "UPDATE ami.memory_cards SET provenance = provenance || jsonb_build_object('auto_extract_source_policy', jsonb_build_object('visibility_scope', 'agent_private', 'sensitivity_class', 'internal')) WHERE memory_card_id = $1",
                    &[&source_scope_widening_card],
                )
                .await?;
            assert!(
                !memory_card_read_allowed(
                    &client,
                    &principal_code,
                    project_id,
                    namespace_id,
                    source_scope_widening_card,
                )
                .await?,
                "source-policy scope must not be widened by effective card metadata",
            );

            let private_card = create_test_card(
                &client,
                project_id,
                namespace_id,
                "private note",
                Some("agent_private"),
                Some("internal"),
                Some(&principal_code),
                None,
                None,
                Some(true),
                "verified",
            )
            .await?;
            assert!(
                memory_card_read_allowed(
                    &client,
                    &principal_code,
                    project_id,
                    namespace_id,
                    private_card
                )
                .await?
            );
            assert!(
                !memory_card_read_allowed(
                    &client,
                    &stranger_code,
                    project_id,
                    namespace_id,
                    private_card
                )
                .await?
            );

            let private_writer_project_code = format!("amai-memory-private-writer-{suffix}");
            let (private_writer_project_id, private_writer_namespace_id) = create_project(
                &client,
                workspace_id,
                &private_writer_project_code,
                "agent_private",
                &suffix,
            )
            .await?;
            let writer_provenance = json!({
                "source_event_ids": [format!("mcp_remember:{suffix}")],
                "source_kind": "mcp_agent_remember",
                "derivation_kind": "extract",
                "owner_agent_code": principal_code,
                "owner_agent_id": principal_id,
                "visibility_scope": "agent_private",
                "sensitivity_class": "internal"
            });
            let writer_created_private_card = crate::postgres::create_memory_card(
                &client,
                &private_writer_project_code,
                "continuity",
                "private writer card",
                "private writer summary",
                "private writer body",
                &[],
                &writer_provenance,
                None,
                None,
                None,
                Some("current"),
                Some("verified"),
                Some("active"),
                Some(1),
                Some(1),
                Some(1),
                None,
                Some(1),
            )
            .await?;
            assert!(
                memory_card_read_allowed(
                    &client,
                    &principal_code,
                    private_writer_project_id,
                    private_writer_namespace_id,
                    writer_created_private_card.memory_card_id,
                )
                .await?
            );
            assert!(
                !memory_card_read_allowed(
                    &client,
                    &stranger_code,
                    private_writer_project_id,
                    private_writer_namespace_id,
                    writer_created_private_card.memory_card_id,
                )
                .await?
            );
            assert!(
                memory_card_delete_allowed(
                    &client,
                    &principal_code,
                    private_writer_project_id,
                    private_writer_namespace_id,
                    writer_created_private_card.memory_card_id,
                )
                .await?
            );
            assert!(
                !memory_card_delete_allowed(
                    &client,
                    &stranger_code,
                    private_writer_project_id,
                    private_writer_namespace_id,
                    writer_created_private_card.memory_card_id,
                )
                .await?
            );

            let team_card = create_test_card(
                &client,
                project_id,
                namespace_id,
                "team note",
                Some("team_shared"),
                Some("internal"),
                Some(&principal_code),
                Some(team_a_id),
                Some(&team_a_code),
                Some(true),
                "verified",
            )
            .await?;
            assert!(
                memory_card_read_allowed(
                    &client,
                    &principal_code,
                    project_id,
                    namespace_id,
                    team_card
                )
                .await?
            );
            assert!(
                !memory_card_read_allowed(
                    &client,
                    &stranger_code,
                    project_id,
                    namespace_id,
                    team_card
                )
                .await?
            );

            let confidential_card = create_test_card(
                &client,
                project_id,
                namespace_id,
                "confidential note",
                Some("project_shared"),
                Some("confidential"),
                Some(&principal_code),
                None,
                None,
                Some(true),
                "verified",
            )
            .await?;
            assert!(
                !memory_card_read_allowed(
                    &client,
                    &principal_code,
                    project_id,
                    namespace_id,
                    confidential_card
                )
                .await?
            );
            client
                .execute(
                    "UPDATE ami.agents SET metadata = '{\"sensitivity_clearance\":\"confidential\"}'::jsonb WHERE agent_id = $1",
                    &[&principal_id],
                )
                .await?;
            assert!(
                memory_card_read_allowed(
                    &client,
                    &principal_code,
                    project_id,
                    namespace_id,
                    confidential_card
                )
                .await?
            );
            client
                .execute(
                    "UPDATE ami.agents SET metadata = '{}'::jsonb WHERE agent_id = $1",
                    &[&principal_id],
                )
                .await?;

            let unknown_sensitivity_card = create_test_card(
                &client,
                project_id,
                namespace_id,
                "unknown sensitivity",
                Some("project_shared"),
                Some("topsecret"),
                Some(&principal_code),
                None,
                None,
                Some(true),
                "verified",
            )
            .await?;
            assert!(
                !memory_card_read_allowed(
                    &client,
                    &principal_code,
                    project_id,
                    namespace_id,
                    unknown_sensitivity_card
                )
                .await?
            );
            let missing_policy_card = create_test_card(
                &client,
                project_id,
                namespace_id,
                "missing policy metadata",
                None,
                None,
                None,
                None,
                None,
                None,
                "verified",
            )
            .await?;
            assert!(
                !memory_card_read_allowed(
                    &client,
                    &principal_code,
                    project_id,
                    namespace_id,
                    missing_policy_card
                )
                .await?
            );
            let quarantined_card = create_test_card(
                &client,
                project_id,
                namespace_id,
                "quarantined note",
                Some("quarantine"),
                Some("internal"),
                Some(&principal_code),
                None,
                None,
                Some(true),
                "verified",
            )
            .await?;
            assert!(
                !memory_card_read_allowed(
                    &client,
                    &principal_code,
                    project_id,
                    namespace_id,
                    quarantined_card
                )
                .await?
            );

            let inconsistent_policy_card = create_test_card(
                &client,
                project_id,
                namespace_id,
                "inconsistent scope",
                Some("project_shared"),
                Some("internal"),
                Some(&principal_code),
                None,
                None,
                Some(true),
                "verified",
            )
            .await?;
            client
                .execute(
                    "UPDATE ami.memory_cards SET provenance = jsonb_set(provenance, '{stage2_runtime,policy_and_scope_filter,visibility_scope}', '\"agent_private\"'::jsonb) WHERE memory_card_id = $1",
                    &[&inconsistent_policy_card],
                )
                .await?;
            assert!(
                !memory_card_read_allowed(
                    &client,
                    &principal_code,
                    project_id,
                    namespace_id,
                    inconsistent_policy_card
                )
                .await?
            );

            // A private card with a stronger lexical match must not consume the
            // candidate limit before the caller's access policy is applied.
            create_test_card(
                &client,
                project_id,
                namespace_id,
                "needle needle needle",
                Some("agent_private"),
                Some("internal"),
                Some(&stranger_code),
                None,
                None,
                Some(true),
                "verified",
            )
            .await?;
            let lexical_winner = crate::postgres::search_memory_cards_for_namespace_as_agent(
                &client,
                project_id,
                namespace_id,
                "needle",
                1,
                None,
                &principal_code,
            )
            .await?;
            assert_eq!(lexical_winner.len(), 1);
            assert_eq!(lexical_winner[0].memory_card_id, shared_card);

            let (linked_project_id, linked_namespace_id) = create_project(
                &client,
                workspace_id,
                &format!("amai-memory-linked-{suffix}"),
                "cross_project_linked",
                &suffix,
            )
            .await?;
            assert!(
                !memory_principal_can_write_scope(
                    &client,
                    &principal_code,
                    linked_project_id,
                    linked_namespace_id
                )
                .await?,
                "cross-project writes require an explicit can_write policy",
            );
            let linked_card = create_test_card(
                &client,
                linked_project_id,
                linked_namespace_id,
                "linked memory",
                Some("cross_project_linked"),
                Some("internal"),
                Some(&principal_code),
                None,
                None,
                Some(true),
                "verified",
            )
            .await?;
            assert!(
                !memory_card_read_allowed(
                    &client,
                    &principal_code,
                    linked_project_id,
                    linked_namespace_id,
                    linked_card
                )
                .await?
            );

            create_policy(
                &client,
                workspace_id,
                linked_project_id,
                &format!("linked-wrong-role-{suffix}"),
                "cross_project_linked",
                None,
                Some(role_b_id),
                100,
                true,
            )
            .await?;
            assert!(
                !memory_card_read_allowed(
                    &client,
                    &principal_code,
                    linked_project_id,
                    linked_namespace_id,
                    linked_card
                )
                .await?
            );
            let exact_role_policy = create_policy(
                &client,
                workspace_id,
                linked_project_id,
                &format!("linked-exact-role-{suffix}"),
                "cross_project_linked",
                None,
                Some(role_a_id),
                10,
                true,
            )
            .await?;
            client
                .execute(
                    "UPDATE ami.access_policies SET can_write = TRUE WHERE access_policy_id = $1",
                    &[&exact_role_policy],
                )
                .await?;
            assert!(
                memory_principal_can_write_scope(
                    &client,
                    &principal_code,
                    linked_project_id,
                    linked_namespace_id
                )
                .await?,
                "matching role-bound can_write grant must authorize cross-project writes",
            );
            assert!(
                memory_card_read_allowed(
                    &client,
                    &principal_code,
                    linked_project_id,
                    linked_namespace_id,
                    linked_card
                )
                .await?
            );
            let linked_broad_policy = create_policy(
                &client,
                workspace_id,
                linked_project_id,
                &format!("linked-broad-allow-{suffix}"),
                "cross_project_linked",
                None,
                None,
                500,
                true,
            )
            .await?;
            client
                .execute(
                    "UPDATE ami.access_policies SET can_write = TRUE WHERE access_policy_id = $1",
                    &[&linked_broad_policy],
                )
                .await?;
            client
                .execute(
                    "UPDATE ami.access_policies SET can_read = FALSE, can_write = FALSE, precedence = 1 WHERE access_policy_id = $1",
                    &[&exact_role_policy],
                )
                .await?;
            assert!(
                !memory_principal_can_write_scope(
                    &client,
                    &principal_code,
                    linked_project_id,
                    linked_namespace_id
                )
                .await?,
                "a matching role-specific write deny must outrank a broad allow",
            );
            assert!(
                !memory_card_read_allowed(
                    &client,
                    &principal_code,
                    linked_project_id,
                    linked_namespace_id,
                    linked_card
                )
                .await?,
                "a matching role-specific deny must outrank a broad allow",
            );

            let source_project_code = format!("amai-memory-source-bound-{suffix}");
            let (source_project_id, _source_namespace_id) = create_project(
                &client,
                workspace_id,
                &source_project_code,
                "project_shared",
                &suffix,
            )
            .await?;
            let relation_target_code = format!("amai-memory-relation-target-{suffix}");
            let (relation_target_id, relation_target_namespace_id) = create_project(
                &client,
                workspace_id,
                &relation_target_code,
                "cross_project_linked",
                &suffix,
            )
            .await?;
            let relation_card = create_test_card(
                &client,
                relation_target_id,
                relation_target_namespace_id,
                "source-bound linked memory",
                Some("cross_project_linked"),
                Some("internal"),
                Some(&principal_code),
                None,
                None,
                Some(true),
                "verified",
            )
            .await?;
            client
                .execute(
                    "UPDATE ami.memory_cards SET provenance = provenance || jsonb_build_object('source_project_code', $2::text) WHERE memory_card_id = $1",
                    &[&relation_card, &source_project_code],
                )
                .await?;
            create_policy(
                &client,
                workspace_id,
                relation_target_id,
                &format!("source-bound-read-{suffix}"),
                "cross_project_linked",
                None,
                Some(role_a_id),
                100,
                true,
            )
            .await?;
            assert!(
                !memory_card_read_allowed(
                    &client,
                    &principal_code,
                    relation_target_id,
                    relation_target_namespace_id,
                    relation_card,
                )
                .await?,
                "cross-project read without a matching relation must be denied",
            );
            let relation_id: Uuid = client
                .query_one(
                    r#"
                    INSERT INTO ami.project_relations (
                        source_project_id, target_project_id, relation_type, project_link_type,
                        shared_contour, visibility_scope, relation_status, requires_approval, access_mode
                    )
                    VALUES ($1, $2, 'memory_test', 'memory_test', 'memory_test',
                            'cross_project_linked', 'active', TRUE, 'local_plus_related')
                    RETURNING relation_id
                    "#,
                    &[&source_project_id, &relation_target_id],
                )
                .await?
                .get(0);
            assert!(
                !memory_card_read_allowed(
                    &client,
                    &principal_code,
                    relation_target_id,
                    relation_target_namespace_id,
                    relation_card,
                )
                .await?,
                "cross-project relation awaiting approval must be denied",
            );
            client
                .execute(
                    "UPDATE ami.project_relations SET requires_approval = FALSE WHERE relation_id = $1",
                    &[&relation_id],
                )
                .await?;
            assert!(
                memory_card_read_allowed(
                    &client,
                    &principal_code,
                    relation_target_id,
                    relation_target_namespace_id,
                    relation_card,
                )
                .await?,
                "approved active relation plus a matching read grant must authorize recall",
            );

            let (team_linked_project_id, team_linked_namespace_id) = create_project(
                &client,
                workspace_id,
                &format!("amai-memory-team-linked-{suffix}"),
                "cross_project_linked",
                &suffix,
            )
            .await?;
            let team_linked_card = create_test_card(
                &client,
                team_linked_project_id,
                team_linked_namespace_id,
                "team linked memory",
                Some("cross_project_linked"),
                Some("internal"),
                Some(&principal_code),
                None,
                None,
                Some(true),
                "verified",
            )
            .await?;
            create_policy(
                &client,
                workspace_id,
                team_linked_project_id,
                &format!("linked-wrong-team-{suffix}"),
                "cross_project_linked",
                Some(team_b_id),
                None,
                100,
                true,
            )
            .await?;
            assert!(
                !memory_card_read_allowed(
                    &client,
                    &principal_code,
                    team_linked_project_id,
                    team_linked_namespace_id,
                    team_linked_card
                )
                .await?
            );
            create_policy(
                &client,
                workspace_id,
                team_linked_project_id,
                &format!("linked-exact-team-{suffix}"),
                "cross_project_linked",
                Some(team_a_id),
                None,
                100,
                true,
            )
            .await?;
            assert!(
                memory_card_read_allowed(
                    &client,
                    &principal_code,
                    team_linked_project_id,
                    team_linked_namespace_id,
                    team_linked_card
                )
                .await?
            );

            client
                .execute(
                    "UPDATE ami.agents SET status = 'disabled' WHERE agent_id = $1",
                    &[&principal_id],
                )
                .await?;
            assert!(
                !memory_card_read_allowed(
                    &client,
                    &principal_code,
                    project_id,
                    namespace_id,
                    shared_card
                )
                .await?
            );
            client
                .execute(
                    "UPDATE ami.agents SET status = 'active' WHERE agent_id = $1",
                    &[&principal_id],
                )
                .await?;
            Ok::<(), anyhow::Error>(())
        }
        .await;

        let rollback = client.batch_execute("ROLLBACK").await;
        assert!(
            rollback.is_ok(),
            "test transaction must roll back: {rollback:?}"
        );
        result.expect("memory read-admission integration scenario");
    }
}

#[test]
fn raw_evidence_admission_is_actor_and_item_policy_aware() {
    for required in [
        "caller.code = request.principal_code",
        "caller.workspace_id = p.workspace_id",
        "item_policy.visibility_scope",
        "item_policy.owner_agent_id",
        "item_policy.team_id",
        "access_policy.object_class = CASE mi.item_kind",
        "(to_jsonb(mi)->>'status') IS DISTINCT FROM 'quarantined'",
        "ELSE NULL",
    ] {
        assert!(
            super::MEMORY_ITEM_READ_ADMISSION_PREDICATE.contains(required),
            "raw-evidence admission is missing required guard: {required}"
        );
    }
    assert!(
        super::MEMORY_ITEM_POLICY_LATERAL_SQL.contains("scope_allowed_text"),
        "derived raw items must preserve and enforce source-policy provenance"
    );
}

#[tokio::test]
async fn mcp_principal_workspace_check_is_fail_closed_for_unknown_project() -> anyhow::Result<()> {
    let cfg = crate::config::AppConfig::from_env()?;
    let db = crate::postgres::connect_admin(&cfg).await?;
    let principal_code = super::ensure_cli_memory_principal(&db).await?;
    let project = crate::postgres::get_project_by_code(&db, "amai").await?;

    assert!(
        super::memory_principal_matches_project_workspace(&db, &principal_code, project.project_id)
            .await?,
        "the canonical CLI principal should match the isolated Amai project workspace"
    );
    assert!(
        !super::memory_principal_matches_project_workspace(
            &db,
            &principal_code,
            uuid::Uuid::new_v4()
        )
        .await?,
        "an unregistered project ID must fail closed"
    );
    Ok(())
}

#[tokio::test]
async fn raw_evidence_principal_admission_queries_execute_in_isolated_db() -> anyhow::Result<()> {
    let cfg = crate::config::AppConfig::from_env()?;
    let db = crate::postgres::connect_admin(&cfg).await?;
    let principal_code = super::ensure_cli_memory_principal(&db).await?;
    let project = crate::postgres::get_project_by_code(&db, "amai").await?;
    let namespace =
        crate::postgres::get_namespace_by_code(&db, project.project_id, "continuity").await?;
    let query = format!("raw-evidence-acl-probe-{}", uuid::Uuid::new_v4());

    let stats = crate::postgres::raw_evidence_search_temporal_stats_for_namespace(
        &db,
        project.project_id,
        namespace.namespace_id,
        &query,
        None,
        &principal_code,
    )
    .await?;
    let hits = crate::postgres::search_raw_evidence_for_namespace(
        &db,
        project.project_id,
        namespace.namespace_id,
        &query,
        1,
        None,
        &principal_code,
    )
    .await?;
    let exclusions = crate::postgres::raw_evidence_temporal_exclusion_diagnostics_for_namespace(
        &db,
        project.project_id,
        namespace.namespace_id,
        &query,
        None,
        1,
        &principal_code,
    )
    .await?;

    assert!(stats.prefilter_match_count >= 0);
    assert!(hits.len() <= 1);
    assert!(exclusions.len() <= 1);
    Ok(())
}

#[tokio::test]
async fn skill_card_read_admission_fails_closed_for_unknown_card() -> anyhow::Result<()> {
    let cfg = crate::config::AppConfig::from_env()?;
    let db = crate::postgres::connect_admin(&cfg).await?;
    let principal_code = super::ensure_cli_memory_principal(&db).await?;
    let project = crate::postgres::get_project_by_code(&db, "amai").await?;
    let namespace =
        crate::postgres::get_namespace_by_code(&db, project.project_id, "continuity").await?;

    let allowed = crate::postgres::skill_card_read_allowed(
        &db,
        &principal_code,
        project.project_id,
        namespace.namespace_id,
        uuid::Uuid::new_v4(),
    )
    .await?;
    assert!(!allowed, "unknown skill-card IDs must fail closed");
    Ok(())
}

#[tokio::test]
async fn strict_mcp_principal_mode_refuses_missing_principal_and_legacy_mode_still_provisions()
-> anyhow::Result<()> {
    let cfg = crate::config::AppConfig::from_env()?;
    let dsn_target = cfg
        .postgres_dsn
        .split('?')
        .next()
        .unwrap_or(&cfg.postgres_dsn);
    anyhow::ensure!(
        cfg.pg_db == "amai_test" && dsn_target.ends_with("/amai_test"),
        "principal-mode regression test is allowed only against amai_test"
    );
    let db = crate::postgres::connect_admin(&cfg).await?;
    let connected_database: String = db.query_one("SELECT current_database()", &[]).await?.get(0);
    anyhow::ensure!(
        connected_database == "amai_test",
        "principal-mode regression test connected to a database other than amai_test"
    );
    db.batch_execute("BEGIN").await?;

    let result = async {
        // The Generic principal is statically registered in config/client_targets.toml.
        // Ensure the transactional fixture exists, then remove exactly one row so the
        // strict-mode assertion proves the missing-principal path. All writes roll back.
        let principal_code = "amai-mcp-v1-generic";
        crate::postgres::ensure_mcp_memory_principal_with_mode(&db, principal_code, false).await?;
        let deleted_count = db
            .execute(
                "DELETE FROM ami.agents WHERE code = $1",
                &[&principal_code],
            )
            .await?;
        anyhow::ensure!(
            deleted_count == 1,
            "strict-principal fixture setup must remove exactly one registered principal row"
        );

        let strict_result = crate::postgres::ensure_mcp_memory_principal_with_mode(
            &db,
            principal_code,
            true,
        )
        .await;
        anyhow::ensure!(
            strict_result.is_err(),
            "strict mode must reject a missing registered MCP principal"
        );
        let missing_count: i64 = db
            .query_one(
                "SELECT COUNT(*)::bigint FROM ami.agents WHERE code = $1",
                &[&principal_code],
            )
            .await?
            .get(0);
        anyhow::ensure!(
            missing_count == 0,
            "strict mode must not recreate the missing principal"
        );

        crate::postgres::ensure_mcp_memory_principal_with_mode(&db, principal_code, false).await?;
        let provisioned = db
            .query_opt(
                "SELECT status, workspace_id FROM ami.agents WHERE code = $1",
                &[&principal_code],
            )
            .await?
            .ok_or_else(|| anyhow::anyhow!("legacy mode did not provision the registered principal"))?;
        let status: String = provisioned.get(0);
        let workspace_id: uuid::Uuid = provisioned.get(1);
        let default_workspace_id: uuid::Uuid = db
            .query_one(
                "SELECT workspace_id FROM ami.workspaces WHERE code = 'default' AND status = 'active'",
                &[],
            )
            .await?
            .get(0);
        anyhow::ensure!(
            status == "active" && workspace_id == default_workspace_id,
            "legacy mode must preserve the existing registered-principal provisioning contract"
        );
        Ok(())
    }
    .await;

    let rollback = db.batch_execute("ROLLBACK").await;
    match (result, rollback) {
        (Ok(()), Ok(())) => Ok(()),
        (Err(error), Ok(())) => Err(error),
        (Ok(()), Err(rollback_error)) => Err(rollback_error.into()),
        (Err(error), Err(rollback_error)) => Err(anyhow::anyhow!(
            "principal-mode regression failed: {error:#}; ROLLBACK also failed: {rollback_error}"
        )),
    }
}
