use crate::cli::{
    BootstrapAgentPreflightArgs, BootstrapDisconnectArgs, BootstrapOnboardingArgs,
    BootstrapReconnectArgs, McpConfigArgs,
};
use crate::config;
use crate::continuity;
use crate::dashboard::{
    CLIENT_TURN_PRESSURE_ROTATE_STATUS_LABELS, client_turn_pressure_display_status_label,
};
use crate::mcp;
use crate::observe;
use crate::profiles;
use crate::working_state;
use anyhow::{Context, Result, anyhow, bail};
use dirs::home_dir;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::ffi::OsStr;
use std::fs;
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{SystemTime, UNIX_EPOCH};
use sysinfo::{Disks, System};
use tokio::process::Command;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct InstallState {
    package_version: String,
    repo_revision: String,
    client_key: String,
    client_config: String,
    stack_profile: String,
    installed_at_epoch_seconds: u64,
    #[serde(default)]
    memory_bridge_path: Option<String>,
    #[serde(default)]
    memory_bridge_backup_path: Option<String>,
    #[serde(default)]
    startup_instruction_path: Option<String>,
    #[serde(default)]
    startup_instruction_status: Option<String>,
    #[serde(default)]
    startup_contract_path: Option<String>,
    #[serde(default)]
    startup_contract_status: Option<String>,
    #[serde(default)]
    startup_contract_sha256: Option<String>,
    #[serde(default)]
    client_runtime_path: Option<String>,
    #[serde(default)]
    client_runtime_status: Option<String>,
    #[serde(default)]
    agent_preflight_contract_path: Option<String>,
    #[serde(default)]
    agent_preflight_agent_contract_path: Option<String>,
    #[serde(default)]
    agent_preflight_state_path: Option<String>,
    #[serde(default)]
    agent_preflight_contract_status: Option<String>,
    #[serde(default)]
    agent_preflight_contract_sha256: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ClientLifecycleJournal {
    schema_version: u32,
    transaction_id: String,
    operation: String,
    client_key: String,
    workspace_root: String,
    client_config_path: String,
    phase: String,
    started_at_epoch_ms: u64,
    updated_at_epoch_ms: u64,
}

#[derive(Debug, Clone)]
struct ClientLifecycleTxn {
    state_root: PathBuf,
    journal_path: PathBuf,
    record: ClientLifecycleJournal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct KimiWorkspaceRegistration {
    workspace_root: String,
    active: bool,
    updated_at_epoch_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct KimiWorkspaceRegistry {
    schema_version: u32,
    workspaces: Vec<KimiWorkspaceRegistration>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ClientInstallRecord {
    install_id: String,
    client_key: String,
    workspace_root: String,
    client_config_path: String,
    canonical_config_path: String,
    install_scope: String,
    status: String,
    config_entry_fingerprint: String,
    startup_instruction_path: Option<String>,
    client_runtime_path: Option<String>,
    installed_at_epoch_ms: u64,
    updated_at_epoch_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ClientInstallRegistry {
    schema_version: u32,
    installs: Vec<ClientInstallRecord>,
}

#[derive(Debug, Clone)]
struct InstallMachineSummary {
    cpu_model: String,
    logical_cpus: usize,
    total_memory_gib: f64,
    available_memory_gib: f64,
    memory_type: String,
    available_disk_gib: f64,
}

#[derive(Debug, Clone)]
struct InstallMetricsSummary {
    postgres_query_probe_p95_ms: Option<f64>,
    postgres_connection_usage_ratio: Option<f64>,
    nats_publish_probe_p95_ms: Option<f64>,
    nats_consumer_lag_msgs: Option<f64>,
    qdrant_index_optimize_queue: Option<f64>,
    qdrant_memory_resident_mb: Option<f64>,
    sla_pass: Option<u64>,
    sla_alert: Option<u64>,
    sla_critical: Option<u64>,
    sla_unknown: Option<u64>,
    retrieval_hot_p95_ms: Option<f64>,
    retrieval_cold_p95_ms: Option<f64>,
    load_hot_qps: Option<f64>,
    parser_coverage_ratio: Option<f64>,
    token_savings_percent: Option<f64>,
    token_savings_factor: Option<f64>,
    token_saved_session_total: Option<u64>,
    token_saved_window_total: Option<u64>,
    token_saved_lifetime_total: Option<u64>,
    token_savings_percent_session: Option<f64>,
    token_savings_percent_window: Option<f64>,
    token_savings_percent_lifetime: Option<f64>,
    token_window_label: Option<String>,
    token_headline_title: Option<String>,
    token_headline_value_percent: Option<f64>,
    token_headline_saved_tokens: Option<i64>,
    token_headline_scope_label: Option<String>,
    latest_retrieval_included_reasons: Option<String>,
    latest_retrieval_excluded_reasons: Option<String>,
}

struct DisconnectSummary {
    repo_root: PathBuf,
    install_state_before: Option<InstallState>,
    client_key: String,
    client_display_name: String,
    client_resolution_mode: String,
    client_detection_reason: String,
    client_config: PathBuf,
    backup_file: Option<PathBuf>,
    startup_instructions_removed: Option<StartupInstructionsInstallSummary>,
    client_runtime_removed: Option<ClientRuntimeInstallSummary>,
    config_remove_result: mcp::RemoveConfigResult,
}

#[derive(Default)]
struct FullRemoveSummary {
    systemd_user_unit_removed: bool,
    stack_down_succeeded: bool,
    state_tree_removed: bool,
    install_state_removed: bool,
    repo_root_removed: bool,
    support_root_removed: bool,
    vscode_bridge_removed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct StartupArtifactAudit {
    pub status: String,
    pub client_key: String,
    pub startup_instruction_path: Option<PathBuf>,
    pub startup_instruction_exists: bool,
    pub startup_instruction_contains_expected_sha: Option<bool>,
    pub startup_instruction_contains_required_before_tool_call: Option<bool>,
    pub startup_instruction_contains_missing_fail_closed: Option<bool>,
    pub startup_instruction_contains_sha_mismatch_fail_closed: Option<bool>,
    pub startup_instruction_contains_startup_next_action: Option<bool>,
    pub startup_instruction_contains_required_return_task: Option<bool>,
    pub startup_instruction_contains_resume_required_action_kind: Option<bool>,
    pub startup_instruction_contains_execctl_resume_contract_summary: Option<bool>,
    pub startup_instruction_contains_execctl_resume_obligation: Option<bool>,
    pub startup_instruction_contains_execctl_active_lease_summary: Option<bool>,
    pub startup_instruction_contains_lease_owner_state: Option<bool>,
    pub startup_instruction_contains_previous_session_owner_value: Option<bool>,
    pub startup_instruction_contains_previous_session_owner_follow: Option<bool>,
    pub startup_instruction_contains_no_silent_drop: Option<bool>,
    pub startup_instruction_contains_runtime_state_artifact: Option<bool>,
    pub startup_instruction_contains_runtime_state_artifact_version: Option<bool>,
    pub startup_instruction_contains_runtime_state_written_by_tool: Option<bool>,
    pub startup_instruction_contains_runtime_state_source_summary_field: Option<bool>,
    pub startup_instruction_contains_project_task_tree: Option<bool>,
    pub startup_instruction_contains_project_task_tree_summary: Option<bool>,
    pub startup_instruction_contains_project_task_ledger: Option<bool>,
    pub startup_instruction_contains_project_task_ledger_summary: Option<bool>,
    pub startup_instruction_contains_startup_execution_gate: Option<bool>,
    pub startup_instruction_contains_startup_state_fallback_cli: Option<bool>,
    pub startup_instruction_contains_gate_field_enforcement: Option<bool>,
    pub startup_instruction_contains_gate_semantics_consistent: Option<bool>,
    pub startup_contract_path: Option<PathBuf>,
    pub startup_contract_exists: bool,
    pub startup_contract_sha_matches_current_contract: Option<bool>,
    pub install_state_sha_matches_current_contract: Option<bool>,
    pub startup_contract_enforces_fail_closed: Option<bool>,
    pub startup_contract_contains_startup_execution_gate_field: Option<bool>,
    pub startup_contract_contains_startup_next_action_field: Option<bool>,
    pub startup_contract_contains_required_return_task_field: Option<bool>,
    pub startup_contract_contains_resume_required_action_kind: Option<bool>,
    pub startup_contract_contains_active_lease_owner_state_field: Option<bool>,
    pub startup_contract_contains_previous_session_owner_value: Option<bool>,
    pub startup_contract_contains_previous_session_owner_follow: Option<bool>,
    pub startup_contract_contains_no_silent_drop: Option<bool>,
    pub startup_contract_contains_runtime_state_artifact: Option<bool>,
    pub startup_contract_contains_runtime_state_artifact_version: Option<bool>,
    pub startup_contract_contains_startup_execution_gate: Option<bool>,
    pub startup_contract_contains_startup_state_fallback_cli: Option<bool>,
    pub startup_contract_contains_gate_semantics_consistent_field: Option<bool>,
    pub startup_contract_requires_gate_semantics_consistent_true: Option<bool>,
    pub startup_contract_contains_gate_field_enforcement: Option<bool>,
    pub startup_contract_enforces_gate_field_semantics: Option<bool>,
}

#[derive(Debug, Clone)]
struct MemoryBridgeInstallSummary {
    installed: bool,
    bridge_path: PathBuf,
    backup_path: Option<PathBuf>,
    status: String,
}

pub async fn run(args: &BootstrapOnboardingArgs) -> Result<()> {
    let repo_root = discover_repo_root(args.cwd.as_deref())?;
    let workspace_root = resolve_workspace_root(&repo_root, args.workspace_root.as_deref())?;
    let remote_mode = args.ssh_destination.is_some();
    if cfg!(windows) && !remote_mode {
        bail!(
            "Local Windows bootstrap install is not supported yet. Use WSL2 for a local stack or pass --ssh-destination for a remote Amai host."
        );
    }
    let client_prompt_allowed = env::var("AMAI_ALLOW_CLIENT_PROMPT").unwrap_or_default() == "1"
        || (!args.yes && interactive_prompt_allowed());
    let client_resolution = resolve_client_target_with_roots(
        &repo_root,
        &workspace_root,
        &args.client,
        client_prompt_allowed,
    )?;
    let package_version = env!("CARGO_PKG_VERSION").to_string();
    let repo_revision = current_repo_revision(&repo_root).await;
    let mut local_preflight_report: Option<profiles::PreflightReport> = None;
    let mut local_machine_summary: Option<InstallMachineSummary> = None;
    let mut local_metrics_summary: Option<InstallMetricsSummary> = None;
    let mut local_memory_bridge_summary: Option<MemoryBridgeInstallSummary> = None;

    let target = client_resolution.target.clone();
    let output = resolve_output_path(&workspace_root, &target, args.output.as_ref())?;
    let lifecycle_enabled = matches!(
        client_resolution.client_key.as_str(),
        "codex" | "continue" | "cline" | "opencode" | "kimi-code"
    );
    let needs_startup_rules_lock = target
        .startup_instructions
        .as_ref()
        .is_some_and(|startup| startup.mode == "managed_append_block");
    let _workspace_lock = if lifecycle_enabled || needs_startup_rules_lock {
        Some(crate::atomic_file::lock_nonblocking(
            &client_workspace_lock_path(client_workspace_lock_key(&client_resolution), &workspace_root)?,
        )?)
    } else {
        None
    };
    preflight_workspace_managed_paths(&workspace_root, &client_resolution.client_key)?;
    preflight_workspace_config_symlink(&output, &workspace_root, &target.install_scope)?;
    if lifecycle_enabled {
        preflight_client_runtime_artifacts(
            &workspace_root,
            &repo_root,
            &client_resolution.client_key,
        )?;
    }
    preflight_startup_instructions(&workspace_root, &repo_root, &client_resolution)?;
    if client_resolution.client_key == "kimi-code" {
        let kimi_home = kimi_home_dir()?;
        if ["amai-session-hook.disabled", "amai-continuity.disabled"]
            .iter()
            .any(|name| kimi_home.join(name).exists())
        {
            bail!(
                "Kimi global continuity hook is explicitly disabled under {}; remove the Amai kill switch before connecting",
                kimi_home.display()
            );
        }
    }
    let config_args = McpConfigArgs {
        client: client_resolution.client_key.clone(),
        server_name: "amai".to_string(),
        launcher_platform: args.launcher_platform.clone(),
        ssh_destination: args.ssh_destination.clone(),
        remote_repo_root: args.remote_repo_root.clone(),
        command: None,
        cwd: Some(repo_root.clone()),
        project_root: Some(workspace_root.clone()),
        output: Some(output.clone()),
    };
    let install_state_before = load_install_state(&repo_root)?;
    let config_existed_before = mcp::client_config_contains_server(&config_args)?;
    let existing_install_record = if lifecycle_enabled {
        lookup_client_install_record(&client_resolution.client_key, &workspace_root, &output)?
    } else {
        None
    };
    let existing_journal = if lifecycle_enabled {
        existing_client_lifecycle_journal(&client_resolution.client_key, &workspace_root, &output)?
    } else {
        None
    };
    if existing_journal
        .as_ref()
        .is_some_and(|journal| journal.operation != "connect")
    {
        bail!(
            "unfinished {} transaction exists for {}; resume that operation before connecting",
            existing_journal.as_ref().unwrap().operation,
            client_resolution.client_key
        );
    }
    if let Some(marker) = match client_resolution.client_key.as_str() {
        "kimi-code" => Some(".kimi-code/amai-continuity.in-progress"),
        "opencode" => Some(".opencode/plugins/amai-continuity.in-progress"),
        _ => None,
    } {
        validate_in_progress_marker_for_journal(
            &workspace_root,
            marker,
            existing_journal.as_ref(),
            "connect",
        )?;
    }
    let rendered_entry_fingerprint = if lifecycle_enabled {
        Some(mcp::rendered_client_config_server_fingerprint(
            &config_args,
        )?)
    } else {
        None
    };
    let existing_entry_fingerprint = if lifecycle_enabled && config_existed_before {
        Some(
            mcp::client_config_server_fingerprint(&config_args)?.ok_or_else(|| {
                anyhow!(
                    "MCP config reports Amai present but its entry could not be fingerprinted: {}",
                    output.display()
                )
            })?,
        )
    } else {
        None
    };
    if lifecycle_enabled && target.install_scope == "user_global" {
        let canonical_config = canonical_config_path_identity(&output)?;
        let conflicts = active_global_config_conflicts(
            &client_resolution.client_key,
            &workspace_root,
            &canonical_config,
        )?;
        if !conflicts.is_empty() {
            bail!(
                "{} uses one user-global MCP entry already bound to another active workspace ({}); refusing to silently replace that workspace binding",
                client_resolution.client_key,
                conflicts
                    .iter()
                    .map(|record| record.workspace_root.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
    }

    if lifecycle_enabled && config_existed_before {
        if let Some(record) = existing_install_record.as_ref() {
            if record.config_entry_fingerprint
                != existing_entry_fingerprint.clone().unwrap_or_default()
            {
                bail!(
                    "existing Amai MCP entry in {} differs from the recorded managed entry; preserve it and reconcile manually",
                    output.display()
                );
            }
        } else {
            let legacy_state_matches = install_state_before.as_ref().is_some_and(|state| {
                legacy_install_state_matches(
                    state,
                    &client_resolution.client_key,
                    &repo_root,
                    &workspace_root,
                    &output,
                )
            });
            let legacy_entry_matches = legacy_state_matches
                && mcp::client_config_server_matches_known_legacy(&config_args, &repo_root)?;
            let resumable_entry_matches = existing_journal
                .as_ref()
                .is_some_and(|journal| journal.operation == "connect")
                && existing_entry_fingerprint.as_deref() == rendered_entry_fingerprint.as_deref();
            if !legacy_entry_matches && !resumable_entry_matches {
                bail!(
                    "refusing to overwrite unregistered existing Amai MCP entry in {}; no matching managed-entry fingerprint, exact legacy install state, or verified resumable transaction exists",
                    output.display()
                );
            }
        }
    }

    let local_dashboard_url = (!remote_mode).then(|| {
        let bind = env::var("AMI_OBSERVE_BIND").unwrap_or_else(|_| "0.0.0.0:9464".to_string());
        observe::human_dashboard_base_url(&bind)
    });

    if !remote_mode && !args.client_only {
        let report = profiles::preflight_report(&repo_root, &args.stack_profile)?;
        if env::var("AMAI_PREFLIGHT_ALREADY_SHOWN").unwrap_or_default() != "1" {
            profiles::print_preflight_report(&report);
        }
        confirm_local_installation(args, &repo_root, &client_resolution, &report)?;
        local_preflight_report = Some(report);
        local_machine_summary = Some(collect_install_machine_summary(&repo_root)?);
        ensure_local_config_files(&repo_root)?;
        dotenvy::from_path_override(repo_root.join(".env"))
            .context("failed to load generated .env for onboarding")?;

        if !args.skip_stack {
            check_dependency(&repo_root, "docker", &["--version"]).await?;
        }
        let cargo_bin = check_dependency(&repo_root, "cargo", &["--version"]).await?;
        let rustc_bin = check_dependency(&repo_root, "rustc", &["--version"]).await?;

        if !args.skip_release_build {
            let mut build_release =
                command_in(&repo_root, cargo_bin.as_os_str(), ["build", "--release"]);
            build_release.env("RUSTC", &rustc_bin);
            run_command("cargo build --release", build_release).await?;
        }

        if !args.skip_stack {
            let mut bootstrap_stack = script_command(
                &repo_root,
                "scripts/bootstrap_stack.sh",
                ["--stack-profile", args.stack_profile.as_str()],
            );
            bootstrap_stack.env("AMAI_SKIP_STACK_PREFLIGHT", "1");
            run_command("bootstrap stack", bootstrap_stack).await?;
            run_command(
                "install managed stack autostart",
                script_command(&repo_root, "scripts/install_stack_autostart.sh", []),
            )
            .await?;
        }

        local_memory_bridge_summary = Some(install_memory_bridge(&repo_root)?);

        if let Ok(cfg) = config::AppConfig::from_env() {
            local_metrics_summary = collect_install_metrics_summary(&cfg).await.ok();
        }
    }

    let mut lifecycle_txn = if lifecycle_enabled {
        Some(ClientLifecycleTxn::begin(
            &client_resolution.client_key,
            &workspace_root,
            &output,
            "connect",
        )?)
    } else {
        None
    };
    let marker_paths = match client_resolution.client_key.as_str() {
        "kimi-code" => Some((
            ".kimi-code/amai-continuity.disabled",
            ".kimi-code/amai-continuity.in-progress",
        )),
        "opencode" => Some((
            ".opencode/plugins/amai-continuity.disabled",
            ".opencode/plugins/amai-continuity.in-progress",
        )),
        _ => None,
    };
    if let Some((disabled_marker, in_progress_marker)) = marker_paths {
        validate_workspace_marker(&workspace_root, disabled_marker, "disabled")?;
        validate_workspace_marker(&workspace_root, in_progress_marker, "in-progress")?;
        let transaction_id = lifecycle_txn
            .as_ref()
            .ok_or_else(|| anyhow!("native client lifecycle journal is missing"))?
            .transaction_id()
            .to_string();
        write_workspace_marker(
            &workspace_root,
            in_progress_marker,
            "in-progress",
            &transaction_id,
            true,
        )?;
        lifecycle_txn
            .as_mut()
            .expect("transaction checked")
            .set_phase("in_progress_marker_written")?;
    }
    let kimi_hook_config_path = if client_resolution.client_key == "kimi-code" {
        let script_path = resolve_kimi_code_session_hook_script(&repo_root)?;
        let path = ensure_kimi_code_session_hook(&script_path)?;
        lifecycle_txn
            .as_mut()
            .expect("Kimi lifecycle transaction exists")
            .set_phase("global_session_hook_installed")?;
        Some(path)
    } else {
        None
    };

    let backup = maybe_backup_user_global(&output, &target.install_scope)?;
    let config_fingerprint = if lifecycle_enabled {
        Some(mcp::write_client_config_guarded(
            &config_args,
            existing_entry_fingerprint.as_deref(),
            !config_existed_before,
        )?)
    } else {
        mcp::write_client_config(&config_args)?;
        None
    };
    if let Some(txn) = lifecycle_txn.as_mut() {
        txn.set_phase("client_config_written")?;
    }
    let startup_contract_summary = install_startup_contract_artifact(&workspace_root, &repo_root)?;
    let agent_preflight_summary = install_agent_preflight_artifacts(&workspace_root, &repo_root)?;
    if let Some(txn) = lifecycle_txn.as_mut() {
        txn.set_phase("workspace_contracts_written")?;
    }
    let mut startup_instructions_summary =
        install_startup_instructions(&workspace_root, &repo_root, &client_resolution)?;
    if let Some(txn) = lifecycle_txn.as_mut() {
        txn.set_phase("startup_instructions_written")?;
    }
    let client_runtime_summary = if let Some(path) = kimi_hook_config_path {
        if let Some(summary) = startup_instructions_summary.as_mut() {
            summary.status = "managed_kimi_code_session_hook_installed".to_string();
            summary.auto_start_ready = true;
            summary.reason = "Kimi Code SessionStart hook dispatches only to an explicitly registered active workspace and uses the exact Kimi session ID".to_string();
        }
        Some(ClientRuntimeInstallSummary {
            status: "managed_kimi_code_session_hook_installed".to_string(),
            output_path: path,
            install_scope: "user_global".to_string(),
            reason: "global SessionStart hook is installed; project routing is controlled by the workspace registry and fail-closed markers".to_string(),
        })
    } else {
        install_client_runtime_artifacts(
            &workspace_root,
            &repo_root,
            &output,
            &client_resolution,
            startup_instructions_summary.as_mut(),
        )?
    };
    if let Some(txn) = lifecycle_txn.as_mut() {
        txn.set_phase("client_runtime_written")?;
    }
    let install_status = build_install_status(
        install_state_before.as_ref(),
        config_existed_before,
        &package_version,
        &repo_revision,
        &client_resolution.client_key,
        &output,
    );
    save_install_state(
        &repo_root,
        &InstallState {
            package_version: package_version.clone(),
            repo_revision: repo_revision.clone(),
            client_key: client_resolution.client_key.clone(),
            client_config: output.display().to_string(),
            stack_profile: args.stack_profile.clone(),
            installed_at_epoch_seconds: current_epoch_seconds(),
            memory_bridge_path: local_memory_bridge_summary
                .as_ref()
                .filter(|summary| summary.installed)
                .map(|summary| summary.bridge_path.display().to_string()),
            memory_bridge_backup_path: local_memory_bridge_summary
                .as_ref()
                .filter(|summary| summary.installed)
                .and_then(|summary| summary.backup_path.as_ref())
                .map(|path| path.display().to_string()),
            startup_instruction_path: startup_instructions_summary
                .as_ref()
                .map(|summary| summary.output_path.display().to_string()),
            startup_instruction_status: startup_instructions_summary
                .as_ref()
                .map(|summary| summary.status.clone()),
            startup_contract_path: startup_contract_summary
                .as_ref()
                .map(|summary| summary.output_path.display().to_string()),
            startup_contract_status: startup_contract_summary
                .as_ref()
                .map(|summary| summary.status.clone()),
            startup_contract_sha256: startup_contract_summary
                .as_ref()
                .map(|summary| summary.sha256.clone()),
            client_runtime_path: client_runtime_summary
                .as_ref()
                .map(|summary| summary.output_path.display().to_string()),
            client_runtime_status: client_runtime_summary
                .as_ref()
                .map(|summary| summary.status.clone()),
            agent_preflight_contract_path: agent_preflight_summary
                .as_ref()
                .map(|summary| summary.contract_output_path.display().to_string()),
            agent_preflight_agent_contract_path: agent_preflight_summary
                .as_ref()
                .map(|summary| summary.agent_output_path.display().to_string()),
            agent_preflight_state_path: agent_preflight_summary
                .as_ref()
                .map(|summary| summary.state_output_path.display().to_string()),
            agent_preflight_contract_status: agent_preflight_summary
                .as_ref()
                .map(|summary| summary.status.clone()),
            agent_preflight_contract_sha256: agent_preflight_summary
                .as_ref()
                .map(|summary| summary.sha256.clone()),
        },
    )?;

    if let Some(txn) = lifecycle_txn.as_mut() {
        txn.set_phase("install_state_written")?;
    }
    if let Some(fingerprint) = config_fingerprint.as_deref() {
        upsert_client_install_record(
            &client_resolution.client_key,
            &workspace_root,
            &output,
            &target.install_scope,
            fingerprint,
            startup_instructions_summary
                .as_ref()
                .map(|summary| summary.output_path.as_path()),
            client_runtime_summary
                .as_ref()
                .map(|summary| summary.output_path.as_path()),
        )?;
        lifecycle_txn
            .as_mut()
            .expect("continuity lifecycle transaction exists")
            .set_phase("install_registry_written")?;
    }
    if client_resolution.client_key == "kimi-code" {
        update_kimi_workspace_registration(&workspace_root, true)?;
        lifecycle_txn
            .as_mut()
            .expect("Kimi lifecycle transaction exists")
            .set_phase("workspace_registered_active")?;
    }
    if let Some(txn) = lifecycle_txn.as_mut() {
        txn.set_phase("ready_to_commit")?;
    }
    if let Some((disabled_marker, in_progress_marker)) = marker_paths {
        remove_workspace_marker(&workspace_root, disabled_marker, "disabled")?;
        remove_workspace_marker(&workspace_root, in_progress_marker, "in-progress")?;
    }
    if let Some(txn) = lifecycle_txn {
        txn.commit()?;
    }

    let release_binary = compiled_binary_path(&repo_root, "target/release", "amai");
    let release_ready = remote_mode || release_binary.is_file();

    println!("Amai готов");
    println!("Версия Amai: {}", package_version);
    println!("Ревизия сборки: {}", repo_revision);
    println!("Результат: {}", install_status);
    if remote_mode {
        println!("Режим подключения: удалённый через SSH");
        println!("Сервер: {}", args.ssh_destination.as_deref().unwrap_or(""));
        println!(
            "Удалённый путь: {}",
            args.remote_repo_root
                .as_ref()
                .map(|path| path.display().to_string())
                .unwrap_or_default()
        );
    } else {
        println!("Режим подключения: локальный");
        println!("Файл окружения: {}", repo_root.join(".env").display());
    }
    println!("Клиент: {}", target.display_name);
    if client_resolution.auto_selected {
        println!("Как выбран клиент: автоматически");
        println!(
            "Почему выбран именно он: {}",
            human_client_reason(&client_resolution.reason)
        );
        if !client_resolution.other_detected_clients.is_empty() {
            println!(
                "Другие найденные клиенты: {}",
                client_resolution.other_detected_clients.join(", ")
            );
        }
    } else {
        println!("Как выбран клиент: указан явно");
    }
    println!("Файл подключения: {}", output.display());
    println!(
        "Выбранный профиль: {} ({})",
        target_profile_name(&local_preflight_report, args),
        args.stack_profile
    );
    println!(
        "Где установлен config: {}",
        install_scope_status(&target.install_scope)
    );
    if let Some(summary) = &startup_instructions_summary {
        println!("Startup contract для клиента: {}", summary.status);
        println!(
            "Где лежит startup artifact: {}",
            summary.output_path.display()
        );
        println!(
            "Где лежит startup artifact по scope: {}",
            install_scope_status(&summary.install_scope)
        );
        println!(
            "Auto-start readiness: {}",
            if summary.auto_start_ready {
                "instruction-backed"
            } else {
                "manual_follow_up_required"
            }
        );
        println!("Почему такой режим: {}", summary.reason);
    } else {
        println!("Startup contract для клиента: отдельный artifact не materialized");
    }
    if let Some(summary) = &client_runtime_summary {
        println!("Client runtime artifact: {}", summary.status);
        println!(
            "Где лежит runtime artifact: {}",
            summary.output_path.display()
        );
        println!(
            "Где лежит runtime artifact по scope: {}",
            install_scope_status(&summary.install_scope)
        );
        println!("Почему runtime materialized: {}", summary.reason);
    }
    if client_resolution.client_key == "generic"
        && let Some(summary) = &client_runtime_summary
    {
        println!(
            "Для Generic-клиента: вставь содержимое {} в system prompt (одна строка-затравка).",
            summary.output_path.display()
        );
    }
    if let Some(summary) = &startup_contract_summary {
        println!("Machine-readable startup contract: {}", summary.status);
        println!(
            "Где лежит startup contract JSON: {}",
            summary.output_path.display()
        );
        println!(
            "Где лежит startup contract по scope: {}",
            install_scope_status(&summary.install_scope)
        );
        println!("Startup contract SHA-256: {}", summary.sha256);
        println!("Почему contract materialized: {}", summary.reason);
    }
    if let Some(summary) = &agent_preflight_summary {
        println!("Machine-readable agent preflight: {}", summary.status);
        println!(
            "Где лежит agent preflight contract JSON: {}",
            summary.contract_output_path.display()
        );
        println!(
            "Где лежит compact agent preflight JSON: {}",
            summary.agent_output_path.display()
        );
        println!(
            "Где лежит agent preflight runtime state JSON: {}",
            summary.state_output_path.display()
        );
        println!(
            "Где лежит agent preflight по scope: {}",
            install_scope_status(&summary.install_scope)
        );
        println!("Agent preflight SHA-256: {}", summary.sha256);
        println!(
            "Как обновить preflight snapshot: {}",
            summary.refresh_shell_command
        );
        println!("Почему contract materialized: {}", summary.reason);
    }
    if let Some(summary) = &local_memory_bridge_summary {
        println!("Внешний memory bridge: {}", summary.status);
        println!("Файл bridge: {}", summary.bridge_path.display());
        if let Some(path) = &summary.backup_path {
            println!("Резерв старого memory bridge: {}", path.display());
        }
    }
    println!(
        "Release binary готов: {}",
        if release_ready { "да" } else { "нет" }
    );
    if let Some(url) = &local_dashboard_url {
        println!("Живая панель Amai:");
        println!("- запустить: ./scripts/human_dashboard.sh");
        println!("- затем открыть: {url}/");
    }
    if let Some(backup) = backup {
        println!("Резервная копия старого config: {}", backup.display());
    }
    if remote_mode {
        println!("Что делать дальше:");
        println!("- проверьте, что SSH до сервера работает");
        println!("- перезапустите клиент или сделайте Reload Window");
        println!("- попросите клиента обратиться к Amai через MCP");
    } else {
        if let Some(machine) = &local_machine_summary {
            println!();
            println!("Что машина реально показала после установки:");
            println!(
                "- CPU: {} ({} логических потоков)",
                machine.cpu_model, machine.logical_cpus
            );
            println!(
                "- ОЗУ: {:.2} GiB всего, свободно сейчас {:.2} GiB, тип: {}",
                machine.total_memory_gib, machine.available_memory_gib, machine.memory_type
            );
            println!("- Диск: свободно {:.2} GiB", machine.available_disk_gib);
        }
        if let Some(metrics) = &local_metrics_summary {
            println!(
                "- PostgreSQL probe p95: {}",
                format_ms(metrics.postgres_query_probe_p95_ms)
            );
            println!(
                "- PostgreSQL connection usage: {}",
                format_ratio_percent(metrics.postgres_connection_usage_ratio)
            );
            println!(
                "- NATS publish p95: {}",
                format_ms(metrics.nats_publish_probe_p95_ms)
            );
            println!(
                "- NATS consumer lag: {}",
                format_count(metrics.nats_consumer_lag_msgs)
            );
            println!(
                "- Qdrant optimize queue: {}",
                format_count(metrics.qdrant_index_optimize_queue)
            );
            println!(
                "- Qdrant resident memory: {}",
                format_mebibytes(metrics.qdrant_memory_resident_mb)
            );
            println!(
                "- SLA summary: pass={}, alert={}, critical={}, unknown={}",
                format_u64(metrics.sla_pass),
                format_u64(metrics.sla_alert),
                format_u64(metrics.sla_critical),
                format_u64(metrics.sla_unknown)
            );
            if has_post_install_runtime_metrics(metrics) {
                println!(
                    "- Hot retrieval p95: {}",
                    format_ms(metrics.retrieval_hot_p95_ms)
                );
                println!(
                    "- Cold retrieval p95: {}",
                    format_ms(metrics.retrieval_cold_p95_ms)
                );
                println!("- Hot load QPS: {}", format_qps(metrics.load_hot_qps));
                println!(
                    "- Parser coverage: {}",
                    format_ratio_percent(metrics.parser_coverage_ratio)
                );
                println!(
                    "- Token savings: {} ({})",
                    format_percent_value(metrics.token_savings_percent),
                    format_factor(metrics.token_savings_factor)
                );
                if metrics.token_headline_title.is_some()
                    || metrics.token_headline_value_percent.is_some()
                    || metrics.token_headline_saved_tokens.is_some()
                {
                    println!(
                        "- Главный KPI по токенам: {} — {} и {} токенов ({})",
                        metrics
                            .token_headline_title
                            .as_deref()
                            .unwrap_or("ещё нет данных"),
                        format_percent_value(metrics.token_headline_value_percent),
                        format_i64(metrics.token_headline_saved_tokens),
                        metrics
                            .token_headline_scope_label
                            .as_deref()
                            .unwrap_or("рабочее окно")
                    );
                }
                if metrics.token_saved_session_total.is_some()
                    || metrics.token_saved_window_total.is_some()
                    || metrics.token_saved_lifetime_total.is_some()
                {
                    println!(
                        "- Сэкономлено токенов за текущую сессию: {} ({})",
                        format_u64(metrics.token_saved_session_total),
                        format_percent_value(metrics.token_savings_percent_session)
                    );
                    println!(
                        "- Сэкономлено токенов за {}: {} ({})",
                        metrics
                            .token_window_label
                            .as_deref()
                            .unwrap_or("текущее окно"),
                        format_u64(metrics.token_saved_window_total),
                        format_percent_value(metrics.token_savings_percent_window)
                    );
                    println!(
                        "- Сэкономлено токенов за всё время: {} ({})",
                        format_u64(metrics.token_saved_lifetime_total),
                        format_percent_value(metrics.token_savings_percent_lifetime)
                    );
                }
                if let Some(value) = &metrics.latest_retrieval_included_reasons {
                    println!("- Почему последний собранный контекст что-то включил: {value}");
                }
                if let Some(value) = &metrics.latest_retrieval_excluded_reasons {
                    println!("- Почему часть слоёв ничего не добавила: {value}");
                }
            } else {
                println!(
                    "- Метрики поиска пока не показаны: они появятся после первой индексации и первого benchmark-proof."
                );
            }
        } else {
            println!();
            println!("Что машина реально показала после установки:");
            println!(
                "- live-метрики снять не удалось сразу. Обычно это значит, что stack ещё не дал snapshot к этому моменту."
            );
        }
        if let Some(report) = &local_preflight_report {
            println!();
            println!("На что можно рассчитывать в этом режиме:");
            for item in &report.profile.suitable_for {
                println!("- {}", explain_capacity_item(item));
            }
            if report.verdict != "pass" {
                println!("Предупреждение:");
                println!("- этот режим запускается, но без большого запаса по тяжёлым сценариям");
            } else if !report.profile.supports_peak_benchmarks {
                println!("Важно:");
                println!(
                    "- это лёгкий режим: он хорош для удалённого доступа и smoke/demo, но не обещает рекордные benchmark-цифры"
                );
            }
        }
        println!("Что делать дальше:");
        println!("- откройте репозиторий в {}", target.display_name);
        println!(
            "- в {} перезапустите окно или сделайте Reload Window",
            target.display_name
        );
        println!(
            "- попросите {} обратиться к Amai через MCP",
            target.display_name
        );
    }
    Ok(())
}

pub fn print_agent_preflight(args: &BootstrapAgentPreflightArgs) -> Result<()> {
    let repo_root = discover_repo_root(args.cwd.as_deref())?;
    let workspace_root = resolve_workspace_root(&repo_root, args.workspace_root.as_deref())?;
    let Some(summary) = install_agent_preflight_artifacts(&workspace_root, &repo_root)? else {
        bail!(
            "workspace {} does not expose the required Amai onboarding/status docs for agent preflight",
            workspace_root.display()
        );
    };
    let state_text = fs::read_to_string(&summary.state_output_path)
        .with_context(|| format!("failed to read {}", summary.state_output_path.display()))?;
    if args.json {
        println!("{state_text}");
        return Ok(());
    }

    let payload: Value =
        serde_json::from_str(&state_text).context("failed to parse agent preflight state json")?;
    println!("Amai agent preflight готов");
    println!("Workspace: {}", workspace_root.display());
    println!(
        "Machine-readable contract: {}",
        summary.contract_output_path.display()
    );
    println!("Compact contract: {}", summary.agent_output_path.display());
    println!(
        "Runtime state artifact: {}",
        summary.state_output_path.display()
    );
    if let Some(next_stage) =
        payload["agent_preflight_summary"]["next_required_stage"]["label"].as_str()
    {
        println!("Следующий обязательный этап: {next_stage}");
    } else if payload["agent_preflight_summary"]["stage_progress_state"].as_str()
        == Some("all_stages_closed")
    {
        println!("Stage checklist: все этапы закрыты по current status snapshot");
    }
    if let Some(focus) = payload["agent_preflight_summary"]["active_focus"].as_array()
        && !focus.is_empty()
    {
        println!("Что сейчас в работе:");
        for item in focus.iter().filter_map(Value::as_str) {
            println!("- {item}");
        }
    }
    if let Some(mechanisms) =
        payload["agent_preflight_summary"]["next_stage_ready_mechanisms"].as_array()
        && !mechanisms.is_empty()
    {
        println!("Готовые механизмы для следующего этапа:");
        for item in mechanisms.iter().filter_map(Value::as_str) {
            println!("- {item}");
        }
    }
    println!("Как обновить snapshot: {}", summary.refresh_shell_command);
    Ok(())
}

pub async fn reconnect(args: &BootstrapReconnectArgs) -> Result<()> {
    let reconnect_args = BootstrapOnboardingArgs {
        client: args.client.clone(),
        stack_profile: "default".to_string(),
        yes: args.yes,
        launcher_platform: args.launcher_platform.clone(),
        ssh_destination: args.ssh_destination.clone(),
        remote_repo_root: args.remote_repo_root.clone(),
        output: args.output.clone(),
        cwd: args.cwd.clone(),
        workspace_root: args.workspace_root.clone(),
        skip_release_build: true,
        skip_stack: true,
        client_only: false,
    };
    run(&reconnect_args).await
}

fn resolve_workspace_root(source_repo_root: &Path, explicit: Option<&Path>) -> Result<PathBuf> {
    let Some(path) = explicit else {
        return Ok(source_repo_root.to_path_buf());
    };
    let resolved = if path.is_absolute() {
        path.to_path_buf()
    } else {
        env::current_dir()
            .context("failed to resolve current directory for workspace_root")?
            .join(path)
    };
    let canonical = resolved
        .canonicalize()
        .with_context(|| format!("failed to resolve workspace_root {}", resolved.display()))?;
    if !canonical.is_dir() {
        bail!(
            "workspace_root must resolve to an existing directory: {}",
            canonical.display()
        );
    }
    Ok(canonical)
}

fn current_epoch_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_millis().min(u64::MAX as u128) as u64)
        .unwrap_or_default()
}

fn client_lifecycle_state_root() -> Result<PathBuf> {
    crate::atomic_file::lifecycle_state_root()
}

fn ensure_private_state_dir(path: &Path) -> Result<()> {
    crate::atomic_file::ensure_private_directory(path)
}

fn client_lifecycle_identity(client_key: &str, workspace_root: &Path) -> String {
    hex_sha256(format!("{client_key}\0{}", workspace_root.display()).as_bytes())
}

fn client_workspace_lock_key(client_resolution: &ClientResolution) -> &str {
    if client_resolution
        .target
        .startup_instructions
        .as_ref()
        .is_some_and(|startup| startup.mode == "managed_append_block")
    {
        "shared-startup-rules"
    } else {
        &client_resolution.client_key
    }
}

fn client_workspace_lock_path(client_key: &str, workspace_root: &Path) -> Result<PathBuf> {
    let workspace_root = fs::canonicalize(workspace_root)
        .with_context(|| format!("failed to resolve workspace {}", workspace_root.display()))?;
    let root = client_lifecycle_state_root()?;
    let projected_root = if root.exists() {
        fs::canonicalize(&root)?
    } else {
        root.clone()
    };
    if projected_root.starts_with(&workspace_root) {
        bail!(
            "client lifecycle state root {} is inside workspace {}; refusing to create lock files there",
            projected_root.display(),
            workspace_root.display()
        );
    }
    ensure_private_state_dir(&root)?;
    ensure_private_state_dir(&root.join("locks"))?;
    Ok(root.join("locks").join(format!(
        "{client_key}-{}.lock",
        client_lifecycle_identity(client_key, &workspace_root)
    )))
}

fn existing_client_lifecycle_journal(
    client_key: &str,
    workspace_root: &Path,
    client_config_path: &Path,
) -> Result<Option<ClientLifecycleJournal>> {
    let state_root = client_lifecycle_state_root()?;
    let workspace_root = fs::canonicalize(workspace_root)
        .with_context(|| format!("failed to resolve workspace {}", workspace_root.display()))?;
    let config_path = if client_config_path.is_absolute() {
        client_config_path.to_path_buf()
    } else {
        env::current_dir()
            .context("failed to resolve current directory for client config path")?
            .join(client_config_path)
    };
    let path = state_root.join("journals").join(format!(
        "{}-{}.json",
        client_key,
        client_lifecycle_identity(client_key, &workspace_root)
    ));
    if path.is_symlink() {
        bail!(
            "refusing symlink lifecycle journal {}; preserve it for manual recovery",
            path.display()
        );
    }
    if !path.is_file() {
        return Ok(None);
    }
    let bytes = fs::read(&path)
        .with_context(|| format!("failed to read lifecycle journal {}", path.display()))?;
    let record: ClientLifecycleJournal = serde_json::from_slice(&bytes).with_context(|| {
        format!(
            "malformed lifecycle journal {}; preserve it for manual recovery",
            path.display()
        )
    })?;
    if record.schema_version != 1
        || record.client_key != client_key
        || record.workspace_root != workspace_root.display().to_string()
        || record.client_config_path != config_path.display().to_string()
    {
        bail!(
            "lifecycle journal identity mismatch at {}; refusing to use it for this workspace",
            path.display()
        );
    }
    Ok(Some(record))
}

impl ClientLifecycleTxn {
    fn begin(
        client_key: &str,
        workspace_root: &Path,
        client_config_path: &Path,
        operation: &str,
    ) -> Result<Self> {
        let state_root = client_lifecycle_state_root()?;
        Self::begin_at(
            &state_root,
            client_key,
            workspace_root,
            client_config_path,
            operation,
        )
    }

    fn begin_at(
        state_root: &Path,
        client_key: &str,
        workspace_root: &Path,
        client_config_path: &Path,
        operation: &str,
    ) -> Result<Self> {
        if !matches!(operation, "connect" | "disconnect") {
            bail!("unsupported client lifecycle operation: {operation}");
        }
        let workspace_root = fs::canonicalize(workspace_root)
            .with_context(|| format!("failed to resolve workspace {}", workspace_root.display()))?;
        let state_root_abs = if state_root.is_absolute() {
            state_root.to_path_buf()
        } else {
            env::current_dir()
                .context("failed to resolve current directory for lifecycle state root")?
                .join(state_root)
        };
        if state_root_abs.starts_with(&workspace_root) {
            bail!(
                "client lifecycle state root {} is inside workspace {}; refusing to mix control state with project files",
                state_root_abs.display(),
                workspace_root.display()
            );
        }
        let config_path = if client_config_path.is_absolute() {
            client_config_path.to_path_buf()
        } else {
            env::current_dir()
                .context("failed to resolve current directory for client config path")?
                .join(client_config_path)
        };
        ensure_private_state_dir(state_root)?;
        let canonical_state_root = fs::canonicalize(state_root).with_context(|| {
            format!(
                "failed to resolve lifecycle state root {}",
                state_root.display()
            )
        })?;
        if canonical_state_root.starts_with(&workspace_root) {
            bail!(
                "canonical lifecycle state root {} is inside workspace {}; refusing to mix control state with project files",
                canonical_state_root.display(),
                workspace_root.display()
            );
        }
        let journals_dir = state_root.join("journals");
        ensure_private_state_dir(&journals_dir)?;
        let journal_path = journals_dir.join(format!(
            "{}-{}.json",
            client_key,
            client_lifecycle_identity(client_key, &workspace_root)
        ));

        if journal_path.is_symlink() {
            bail!(
                "refusing symlink lifecycle journal {}",
                journal_path.display()
            );
        }
        let record = if journal_path.is_file() {
            let bytes = fs::read(&journal_path).with_context(|| {
                format!(
                    "failed to read lifecycle journal {}",
                    journal_path.display()
                )
            })?;
            let record: ClientLifecycleJournal =
                serde_json::from_slice(&bytes).with_context(|| {
                    format!(
                        "malformed lifecycle journal {}; preserve it for manual recovery",
                        journal_path.display()
                    )
                })?;
            if record.schema_version != 1
                || record.client_key != client_key
                || record.workspace_root != workspace_root.display().to_string()
                || record.client_config_path != config_path.display().to_string()
            {
                bail!(
                    "lifecycle journal identity mismatch at {}; refusing a different operation",
                    journal_path.display()
                );
            }
            if record.operation != operation {
                bail!(
                    "unfinished {} transaction exists for {} at {}; rerun the same operation or recover it explicitly before requesting {}",
                    record.operation,
                    client_key,
                    journal_path.display(),
                    operation
                );
            }
            record
        } else {
            let now = current_epoch_millis();
            ClientLifecycleJournal {
                schema_version: 1,
                transaction_id: Uuid::new_v4().to_string(),
                operation: operation.to_string(),
                client_key: client_key.to_string(),
                workspace_root: workspace_root.display().to_string(),
                client_config_path: config_path.display().to_string(),
                phase: "prepared".to_string(),
                started_at_epoch_ms: now,
                updated_at_epoch_ms: now,
            }
        };
        let txn = Self {
            state_root: state_root.to_path_buf(),
            journal_path,
            record,
        };
        if !txn.journal_path.is_file() {
            txn.persist()?;
        }
        Ok(txn)
    }

    fn transaction_id(&self) -> &str {
        &self.record.transaction_id
    }

    fn set_phase(&mut self, phase: &str) -> Result<()> {
        self.record.phase = phase.to_string();
        self.record.updated_at_epoch_ms = current_epoch_millis();
        self.persist()
    }

    fn persist(&self) -> Result<()> {
        let bytes = serde_json::to_vec_pretty(&self.record)
            .context("failed to serialize client lifecycle journal")?;
        crate::atomic_file::replace(&self.journal_path, &bytes, 0o600, Some(&self.state_root))
    }

    fn commit(self) -> Result<()> {
        if self.record.phase != "ready_to_commit" {
            bail!(
                "refusing to delete unfinished {} transaction {} in phase {}",
                self.record.operation,
                self.record.transaction_id,
                self.record.phase
            );
        }
        crate::atomic_file::remove(&self.journal_path, Some(&self.state_root))?;
        Ok(())
    }
}

fn client_install_id(client_key: &str, workspace_root: &Path, output: &Path) -> String {
    hex_sha256(
        format!(
            "{client_key}\0{}\0{}",
            workspace_root.display(),
            output.display()
        )
        .as_bytes(),
    )
}

fn canonical_config_path_identity(output: &Path) -> Result<String> {
    let output = if output.is_absolute() {
        output.to_path_buf()
    } else {
        env::current_dir()
            .context("failed to resolve current directory for config identity")?
            .join(output)
    };
    let canonical = if output.is_symlink() || output.exists() {
        fs::canonicalize(&output).with_context(|| {
            format!(
                "failed to resolve canonical config target {}",
                output.display()
            )
        })?
    } else {
        let parent = output
            .parent()
            .ok_or_else(|| anyhow!("config path has no parent: {}", output.display()))?;
        if parent.exists() {
            fs::canonicalize(parent)
                .with_context(|| format!("failed to resolve config parent {}", parent.display()))?
                .join(
                    output.file_name().ok_or_else(|| {
                        anyhow!("config path has no file name: {}", output.display())
                    })?,
                )
        } else {
            output
        }
    };
    Ok(canonical.display().to_string())
}

fn load_client_install_registry(state_root: &Path) -> Result<ClientInstallRegistry> {
    let path = state_root.join("client-installs.json");
    if path.is_symlink() {
        bail!(
            "refusing symlink client install registry {}; preserve it for manual reconciliation",
            path.display()
        );
    }
    if !path.is_file() {
        return Ok(ClientInstallRegistry {
            schema_version: 1,
            installs: Vec::new(),
        });
    }
    let bytes = fs::read(&path)
        .with_context(|| format!("failed to read client install registry {}", path.display()))?;
    let registry: ClientInstallRegistry = serde_json::from_slice(&bytes).with_context(|| {
        format!(
            "malformed client install registry {}; preserve it for manual reconciliation",
            path.display()
        )
    })?;
    if registry.schema_version != 1 {
        bail!(
            "unsupported client install registry schema in {}",
            path.display()
        );
    }
    let mut seen = BTreeSet::new();
    for record in &registry.installs {
        if !seen.insert(record.install_id.as_str()) {
            bail!(
                "duplicate install_id in client install registry {}; registry preserved",
                path.display()
            );
        }
    }
    Ok(registry)
}

fn with_client_install_registry<T>(
    update: impl FnOnce(&mut ClientInstallRegistry) -> Result<T>,
) -> Result<T> {
    let state_root = client_lifecycle_state_root()?;
    ensure_private_state_dir(&state_root)?;
    let _lock =
        crate::atomic_file::lock_nonblocking(&state_root.join("locks/install-registry.lock"))?;
    let mut registry = load_client_install_registry(&state_root)?;
    let result = update(&mut registry)?;
    let bytes = serde_json::to_vec_pretty(&registry)
        .context("failed to serialize client install registry")?;
    crate::atomic_file::replace(
        &state_root.join("client-installs.json"),
        &bytes,
        0o600,
        Some(&state_root),
    )?;
    Ok(result)
}

fn lookup_client_install_record(
    client_key: &str,
    workspace_root: &Path,
    output: &Path,
) -> Result<Option<ClientInstallRecord>> {
    let state_root = client_lifecycle_state_root()?;
    ensure_private_state_dir(&state_root)?;
    let _lock =
        crate::atomic_file::lock_nonblocking(&state_root.join("locks/install-registry.lock"))?;
    let registry = load_client_install_registry(&state_root)?;
    let workspace_root = fs::canonicalize(workspace_root)
        .with_context(|| format!("failed to resolve workspace {}", workspace_root.display()))?;
    let install_id = client_install_id(client_key, &workspace_root, output);
    let matching = registry
        .installs
        .iter()
        .filter(|record| record.install_id == install_id)
        .cloned()
        .collect::<Vec<_>>();
    if matching.len() > 1 {
        bail!(
            "duplicate client install identity for {client_key} in {}; registry preserved",
            workspace_root.display()
        );
    }
    let Some(record) = matching.into_iter().next() else {
        return Ok(None);
    };
    if record.client_key != client_key
        || record.workspace_root != workspace_root.display().to_string()
        || record.client_config_path != output.display().to_string()
    {
        bail!(
            "client install registry identity mismatch for {}",
            output.display()
        );
    }
    if output.exists() || output.is_symlink() {
        let canonical = canonical_config_path_identity(output)?;
        if record.canonical_config_path != canonical {
            bail!(
                "client config target changed since install for {}; preserve it and reconcile manually",
                output.display()
            );
        }
    }
    Ok(Some(record))
}

fn upsert_client_install_record(
    client_key: &str,
    workspace_root: &Path,
    output: &Path,
    install_scope: &str,
    fingerprint: &str,
    startup_instruction_path: Option<&Path>,
    client_runtime_path: Option<&Path>,
) -> Result<ClientInstallRecord> {
    let workspace_root = fs::canonicalize(workspace_root)
        .with_context(|| format!("failed to resolve workspace {}", workspace_root.display()))?;
    let canonical_config_path = canonical_config_path_identity(output)?;
    let install_id = client_install_id(client_key, &workspace_root, output);
    let now = current_epoch_millis();
    with_client_install_registry(|registry| {
        let matching = registry
            .installs
            .iter()
            .enumerate()
            .filter(|(_, record)| record.install_id == install_id)
            .map(|(index, _)| index)
            .collect::<Vec<_>>();
        if matching.len() > 1 {
            bail!(
                "duplicate install identity {}; registry preserved",
                install_id
            );
        }
        let installed_at = matching
            .first()
            .map(|index| registry.installs[*index].installed_at_epoch_ms)
            .unwrap_or(now);
        let record = ClientInstallRecord {
            install_id: install_id.clone(),
            client_key: client_key.to_string(),
            workspace_root: workspace_root.display().to_string(),
            client_config_path: output.display().to_string(),
            canonical_config_path: canonical_config_path.clone(),
            install_scope: install_scope.to_string(),
            status: "connected".to_string(),
            config_entry_fingerprint: fingerprint.to_string(),
            startup_instruction_path: startup_instruction_path
                .map(|path| path.display().to_string()),
            client_runtime_path: client_runtime_path.map(|path| path.display().to_string()),
            installed_at_epoch_ms: installed_at,
            updated_at_epoch_ms: now,
        };
        if let Some(index) = matching.first().copied() {
            registry.installs[index] = record.clone();
        } else {
            registry.installs.push(record.clone());
        }
        Ok(record)
    })
}

fn active_global_config_conflicts(
    client_key: &str,
    workspace_root: &Path,
    canonical_config_path: &str,
) -> Result<Vec<ClientInstallRecord>> {
    let state_root = client_lifecycle_state_root()?;
    ensure_private_state_dir(&state_root)?;
    ensure_private_state_dir(&state_root.join("locks"))?;
    let _lock =
        crate::atomic_file::lock_nonblocking(&state_root.join("locks/install-registry.lock"))?;
    let registry = load_client_install_registry(&state_root)?;
    let workspace_root = fs::canonicalize(workspace_root)
        .with_context(|| format!("failed to resolve workspace {}", workspace_root.display()))?;
    let mut conflicts = Vec::new();
    for record in registry.installs {
        if record.client_key != client_key
            || record.install_scope != "user_global"
            || record.status != "connected"
            || record.canonical_config_path != canonical_config_path
            || record.workspace_root == workspace_root.display().to_string()
        {
            continue;
        }
        let args = McpConfigArgs {
            client: record.client_key.clone(),
            server_name: "amai".to_string(),
            launcher_platform: "auto".to_string(),
            ssh_destination: None,
            remote_repo_root: None,
            command: None,
            cwd: None,
            project_root: None,
            output: Some(PathBuf::from(&record.client_config_path)),
        };
        let current = mcp::client_config_server_fingerprint(&args)?;
        if current.as_deref() == Some(record.config_entry_fingerprint.as_str()) {
            conflicts.push(record);
        }
    }
    Ok(conflicts)
}

fn mark_client_install_disconnected(
    client_key: &str,
    workspace_root: &Path,
    output: &Path,
    client_wide: bool,
) -> Result<()> {
    let workspace_root = fs::canonicalize(workspace_root)
        .with_context(|| format!("failed to resolve workspace {}", workspace_root.display()))?;
    let install_id = client_install_id(client_key, &workspace_root, output);
    let canonical_config_path = canonical_config_path_identity(output).ok();
    with_client_install_registry(|registry| {
        let current = registry
            .installs
            .iter()
            .position(|record| record.install_id == install_id);
        let Some(index) = current else {
            if client_wide {
                if let Some(canonical) = canonical_config_path.as_deref() {
                    for record in &mut registry.installs {
                        if record.client_key == client_key
                            && record.canonical_config_path == canonical
                        {
                            record.status = "disconnected".to_string();
                            record.updated_at_epoch_ms = current_epoch_millis();
                        }
                    }
                }
            }
            return Ok(());
        };
        let scope = registry.installs[index].install_scope.clone();
        if client_wide && scope == "user_global" {
            let canonical = canonical_config_path
                .clone()
                .unwrap_or_else(|| registry.installs[index].canonical_config_path.clone());
            for record in &mut registry.installs {
                if record.client_key == client_key && record.canonical_config_path == canonical {
                    record.status = "disconnected".to_string();
                    record.updated_at_epoch_ms = current_epoch_millis();
                }
            }
        } else {
            registry.installs[index].status = "disconnected".to_string();
            registry.installs[index].updated_at_epoch_ms = current_epoch_millis();
        }
        Ok(())
    })
}

fn legacy_install_state_matches(
    state: &InstallState,
    client_key: &str,
    helper_repo_root: &Path,
    workspace_root: &Path,
    output: &Path,
) -> bool {
    if state.client_key != client_key || state.client_config != output.display().to_string() {
        return false;
    }
    let Ok(helper_repo_root) = fs::canonicalize(helper_repo_root) else {
        return false;
    };
    let Ok(workspace_root) = fs::canonicalize(workspace_root) else {
        return false;
    };
    if helper_repo_root == workspace_root {
        return true;
    }
    [
        state.startup_instruction_path.as_deref(),
        state.startup_contract_path.as_deref(),
        state.client_runtime_path.as_deref(),
    ]
    .into_iter()
    .flatten()
    .any(|path| Path::new(path).starts_with(&workspace_root))
}

fn kimi_home_dir() -> Result<PathBuf> {
    let path = if let Some(path) = env::var_os("KIMI_CODE_HOME") {
        PathBuf::from(path)
    } else {
        dirs::home_dir()
            .ok_or_else(|| anyhow!("failed to resolve user home directory"))?
            .join(".kimi-code")
    };
    if !path.is_absolute() {
        bail!(
            "KIMI_CODE_HOME must be an absolute path: {}",
            path.display()
        );
    }
    if path.is_symlink() {
        bail!(
            "refusing symlink Kimi home {}; preserve it and reconcile manually",
            path.display()
        );
    }
    Ok(path)
}

fn kimi_global_lock_path(kimi_home: &Path) -> PathBuf {
    kimi_home.join(".amai-locks/session-hook-config.lock")
}

fn update_kimi_workspace_registration(workspace_root: &Path, active: bool) -> Result<()> {
    let workspace_root = fs::canonicalize(workspace_root).with_context(|| {
        format!(
            "failed to resolve Kimi workspace {}",
            workspace_root.display()
        )
    })?;
    let kimi_home = kimi_home_dir()?;
    if kimi_home.is_symlink() {
        bail!(
            "refusing symlink Kimi home {}; preserve it and reconcile manually",
            kimi_home.display()
        );
    }
    fs::create_dir_all(&kimi_home)
        .with_context(|| format!("failed to create Kimi home {}", kimi_home.display()))?;
    ensure_private_state_dir(&kimi_home.join(".amai-locks"))?;
    let _lock = crate::atomic_file::lock_nonblocking(&kimi_global_lock_path(&kimi_home))?;
    let registry_path = kimi_home.join("amai-workspaces.json");
    if registry_path.is_symlink() {
        bail!(
            "refusing symlink Kimi workspace registry {}",
            registry_path.display()
        );
    }
    let mut registry = if registry_path.is_file() {
        let bytes = fs::read(&registry_path)
            .with_context(|| format!("failed to read {}", registry_path.display()))?;
        let registry: KimiWorkspaceRegistry =
            serde_json::from_slice(&bytes).with_context(|| {
                format!(
                    "malformed Kimi workspace registry {}; preserve it for manual reconciliation",
                    registry_path.display()
                )
            })?;
        if registry.schema_version != 1 {
            bail!(
                "unsupported Kimi workspace registry version in {}",
                registry_path.display()
            );
        }
        registry
    } else {
        KimiWorkspaceRegistry {
            schema_version: 1,
            workspaces: Vec::new(),
        }
    };
    let root = workspace_root.display().to_string();
    let matching = registry
        .workspaces
        .iter()
        .enumerate()
        .filter(|(_, item)| item.workspace_root == root)
        .map(|(index, _)| index)
        .collect::<Vec<_>>();
    if matching.len() > 1 {
        bail!(
            "duplicate Kimi workspace registrations for {}; registry preserved",
            root
        );
    }
    let entry = KimiWorkspaceRegistration {
        workspace_root: root,
        active,
        updated_at_epoch_ms: current_epoch_millis(),
    };
    if let Some(index) = matching.first().copied() {
        registry.workspaces[index] = entry;
    } else {
        registry.workspaces.push(entry);
    }
    registry
        .workspaces
        .sort_by(|left, right| left.workspace_root.cmp(&right.workspace_root));
    let bytes = serde_json::to_vec_pretty(&registry)
        .context("failed to serialize Kimi workspace registry")?;
    crate::atomic_file::replace(&registry_path, &bytes, 0o600, Some(&kimi_home))
}

fn validate_workspace_marker(
    workspace_root: &Path,
    relative_path: &str,
    kind: &str,
) -> Result<bool> {
    let path = workspace_root.join(relative_path);
    if !path.exists() && !path.is_symlink() {
        return Ok(false);
    }
    if path.is_symlink() {
        bail!("refusing symlink lifecycle marker {}", path.display());
    }
    let content = fs::read_to_string(&path)
        .with_context(|| format!("failed to read lifecycle marker {}", path.display()))?;
    let expected = format!("AMAI MANAGED CLIENT LIFECYCLE v1\nkind={kind}\n");
    if !content.starts_with(&expected) {
        bail!(
            "unowned lifecycle marker {}; preserve it and reconcile manually",
            path.display()
        );
    }
    Ok(true)
}

fn validate_in_progress_marker_for_journal(
    workspace_root: &Path,
    relative_path: &str,
    journal: Option<&ClientLifecycleJournal>,
    operation: &str,
) -> Result<()> {
    if !validate_workspace_marker(workspace_root, relative_path, "in-progress")? {
        return Ok(());
    }
    let Some(journal) = journal else {
        bail!(
            "stale in-progress marker {} has no matching lifecycle journal; preserve the workspace and reconcile manually",
            workspace_root.join(relative_path).display()
        );
    };
    if journal.operation != operation {
        bail!(
            "in-progress marker {} belongs to {} operation, not {}; preserve it for recovery",
            workspace_root.join(relative_path).display(),
            journal.operation,
            operation
        );
    }
    let content = fs::read_to_string(workspace_root.join(relative_path)).with_context(|| {
        format!(
            "failed to read lifecycle marker {}",
            workspace_root.join(relative_path).display()
        )
    })?;
    if !content
        .lines()
        .any(|line| line == format!("transaction_id={}", journal.transaction_id))
    {
        bail!(
            "in-progress marker {} does not match lifecycle journal {}; preserve both for manual recovery",
            workspace_root.join(relative_path).display(),
            journal.transaction_id
        );
    }
    Ok(())
}

fn write_workspace_marker(
    workspace_root: &Path,
    relative_path: &str,
    kind: &str,
    transaction_id: &str,
    require_same_transaction: bool,
) -> Result<()> {
    let path = workspace_root.join(relative_path);
    if validate_workspace_marker(workspace_root, relative_path, kind)? {
        let current = fs::read_to_string(&path)
            .with_context(|| format!("failed to read lifecycle marker {}", path.display()))?;
        if require_same_transaction
            && !current
                .lines()
                .any(|line| line == format!("transaction_id={transaction_id}"))
        {
            bail!(
                "lifecycle marker {} belongs to another transaction; preserve it for recovery",
                path.display()
            );
        }
        if !require_same_transaction {
            return Ok(());
        }
    }
    let content =
        format!("AMAI MANAGED CLIENT LIFECYCLE v1\nkind={kind}\ntransaction_id={transaction_id}\n");
    atomic_replace_file_scoped(&path, content.as_bytes(), 0o644, Some(workspace_root))
}

fn remove_workspace_marker(workspace_root: &Path, relative_path: &str, kind: &str) -> Result<()> {
    if !validate_workspace_marker(workspace_root, relative_path, kind)? {
        return Ok(());
    }
    crate::atomic_file::remove(&workspace_root.join(relative_path), Some(workspace_root))?;
    Ok(())
}

fn current_epoch_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_secs())
        .unwrap_or_default()
}

async fn current_repo_revision(repo_root: &Path) -> String {
    match Command::new("git")
        .arg("rev-parse")
        .arg("--short")
        .arg("HEAD")
        .current_dir(repo_root)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
        .await
    {
        Ok(output) if output.status.success() => {
            String::from_utf8_lossy(&output.stdout).trim().to_string()
        }
        _ => "unknown".to_string(),
    }
}

fn install_state_path(repo_root: &Path) -> PathBuf {
    env::var_os("AMAI_INSTALL_STATE_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|| repo_root.join("state/install_state.json"))
}

fn load_install_state(repo_root: &Path) -> Result<Option<InstallState>> {
    let path = install_state_path(repo_root);
    if !path.is_file() {
        return Ok(None);
    }
    let content =
        fs::read_to_string(&path).with_context(|| format!("failed to read {}", path.display()))?;
    let state = serde_json::from_str(&content).context("failed to parse install state json")?;
    Ok(Some(state))
}

pub(crate) fn inspect_startup_artifacts(repo_root: &Path) -> Result<Option<StartupArtifactAudit>> {
    let Some(state) = load_install_state(repo_root)? else {
        return Ok(None);
    };
    let startup_contract_path = state.startup_contract_path.as_ref().map(PathBuf::from);
    let startup_contract_exists = startup_contract_path
        .as_ref()
        .map(|path| path.is_file())
        .unwrap_or(false);
    let expected_contract_sha = if startup_contract_exists {
        let path = startup_contract_path
            .as_ref()
            .expect("startup contract path must exist when marked present");
        let content = fs::read_to_string(path)
            .with_context(|| format!("failed to read {}", path.display()))?;
        let payload: Value = serde_json::from_str(&content)
            .with_context(|| format!("failed to parse {}", path.display()))?;
        let workspace_root = payload["repo_root"]
            .as_str()
            .map(PathBuf::from)
            .unwrap_or_else(|| repo_root.to_path_buf());
        startup_contract_for_workspace(&workspace_root, repo_root)?.1
    } else {
        startup_contract_sha256(&mcp::project_chat_startup_contract())?
    };
    let startup_instruction_path = state.startup_instruction_path.as_ref().map(PathBuf::from);
    let startup_instruction_exists = startup_instruction_path
        .as_ref()
        .map(|path| path.is_file())
        .unwrap_or(false);
    let startup_instruction_content = if startup_instruction_exists {
        let path = startup_instruction_path
            .as_ref()
            .expect("startup instruction path must exist when marked present");
        Some(
            fs::read_to_string(path)
                .with_context(|| format!("failed to read {}", path.display()))?,
        )
    } else {
        None
    };
    let (
        startup_instruction_contains_expected_sha,
        startup_instruction_contains_required_before_tool_call,
        startup_instruction_contains_missing_fail_closed,
        startup_instruction_contains_sha_mismatch_fail_closed,
        startup_instruction_contains_startup_next_action,
        startup_instruction_contains_required_return_task,
        startup_instruction_contains_resume_required_action_kind,
        startup_instruction_contains_execctl_resume_contract_summary,
        startup_instruction_contains_execctl_resume_obligation,
        startup_instruction_contains_execctl_active_lease_summary,
        startup_instruction_contains_lease_owner_state,
        startup_instruction_contains_previous_session_owner_value,
        startup_instruction_contains_previous_session_owner_follow,
        startup_instruction_contains_no_silent_drop,
        startup_instruction_contains_runtime_state_artifact,
        startup_instruction_contains_runtime_state_artifact_version,
        startup_instruction_contains_runtime_state_written_by_tool,
        startup_instruction_contains_runtime_state_source_summary_field,
        startup_instruction_contains_project_task_tree,
        startup_instruction_contains_project_task_tree_summary,
        startup_instruction_contains_project_task_ledger,
        startup_instruction_contains_project_task_ledger_summary,
        startup_instruction_contains_startup_execution_gate,
        startup_instruction_contains_startup_state_fallback_cli,
        startup_instruction_contains_gate_field_enforcement,
        startup_instruction_contains_gate_semantics_consistent,
    ) = if startup_instruction_exists {
        let content = startup_instruction_content
            .as_deref()
            .expect("startup instruction content must exist when marked present");
        let instruction_references_required_summary_fields =
            content.contains("required_summary_fields");
        let instruction_references_restored_obligations = content.contains("restored_obligations");
        (
            Some(content.contains(&format!(
                "startup_contract_sha256 = \"{expected_contract_sha}\""
            ))),
            Some(content.contains("workspace_contract_required_before_tool_call = true")),
            Some(content.contains("missing_or_unreadable_fail_closed = true")),
            Some(content.contains("sha256_mismatch_fail_closed = true")),
            Some(content.contains("startup_next_action")),
            Some(
                content.contains("required_return_task")
                    || instruction_references_required_summary_fields
                    || instruction_references_restored_obligations,
            ),
            Some(content.contains("resume_required_return_task")),
            Some(
                content.contains("execctl_resume_contract_summary")
                    || instruction_references_required_summary_fields,
            ),
            Some(
                content.contains("execctl_resume_obligation")
                    || instruction_references_restored_obligations,
            ),
            Some(
                content.contains("execctl_active_lease_summary")
                    || instruction_references_required_summary_fields
                    || instruction_references_restored_obligations,
            ),
            Some(content.contains("lease_owner_state")),
            Some(content.contains("previous_session_owner")),
            Some(content.contains("previous_session_owner_must_follow_startup_next_action = true")),
            Some(content.contains("no_silent_drop = true")),
            Some(content.contains(".amai/continuity/project-chat-startup-state.json")),
            Some(
                content.contains(
                    "workspace_runtime_state_artifact_version = \"workspace-startup-runtime-state-v4\"",
                ) || content.contains(
                    "`workspace_runtime_state_artifact_version` должен быть `workspace-startup-runtime-state-v4`",
                ),
            ),
            Some(content.contains("его пишет `amai_continuity_startup`")),
            Some(
                content.contains("он должен нести `continuity_startup_summary`")
                    || content.contains("он обязан нести `continuity_startup_summary`"),
            ),
            Some(
                content.contains("project_task_tree")
                    || instruction_references_required_summary_fields
                    || instruction_references_restored_obligations,
            ),
            Some(
                content.contains("project_task_tree_summary")
                    || instruction_references_required_summary_fields
                    || instruction_references_restored_obligations,
            ),
            Some(
                content.contains("project_task_ledger")
                    || instruction_references_required_summary_fields
                    || instruction_references_restored_obligations,
            ),
            Some(
                content.contains("project_task_ledger_summary")
                    || instruction_references_required_summary_fields
                    || instruction_references_restored_obligations,
            ),
            Some(content.contains("startup_execution_gate")),
            Some(content.contains("continuity_startup_state.sh --repo-root")),
            Some(
                content.contains("startup_execution_gate.must_follow_startup_next_action")
                    && content.contains("startup_execution_gate.unrelated_work_allowed")
                    && content.contains("startup_execution_gate.must_read_prompt_text_before_reply")
                    && content.contains(
                        "startup_execution_gate.required_action_kind_when_resume_required",
                    )
                    && content.contains("startup_execution_gate.no_silent_drop"),
            ),
            Some(content.contains("gate_semantics_consistent")),
        )
    } else {
        (
            None, None, None, None, None, None, None, None, None, None, None, None, None, None,
            None, None, None, None, None, None, None, None, None, None, None, None,
        )
    };
    let (
        startup_contract_sha_matches_current_contract,
        startup_contract_enforces_fail_closed,
        startup_contract_contains_startup_execution_gate_field,
        startup_contract_contains_startup_next_action_field,
        startup_contract_contains_required_return_task_field,
        startup_contract_contains_resume_required_action_kind,
        startup_contract_contains_active_lease_owner_state_field,
        startup_contract_contains_previous_session_owner_value,
        startup_contract_contains_previous_session_owner_follow,
        startup_contract_contains_no_silent_drop,
        startup_contract_contains_runtime_state_artifact,
        startup_contract_contains_runtime_state_artifact_version,
        startup_contract_contains_startup_execution_gate,
        startup_contract_contains_startup_state_fallback_cli,
        startup_contract_contains_gate_semantics_consistent_field,
        startup_contract_requires_gate_semantics_consistent_true,
        startup_contract_contains_gate_field_enforcement,
        startup_contract_enforces_gate_field_semantics,
    ) = if startup_contract_exists {
        let path = startup_contract_path
            .as_ref()
            .expect("startup contract path must exist when marked present");
        let content = fs::read_to_string(path)
            .with_context(|| format!("failed to read {}", path.display()))?;
        let payload: Value = serde_json::from_str(&content)
            .with_context(|| format!("failed to parse {}", path.display()))?;
        let artifact_sha = payload["startup_contract_sha256"].as_str();
        let required_summary_fields = payload["startup_contract"]["required_summary_fields"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        let contains_required_summary_field = |name: &str| {
            required_summary_fields
                .iter()
                .any(|field| field.as_str() == Some(name))
        };
        let gate_enforcement = &payload["startup_contract"]["startup_execution_gate_enforcement"];
        let artifact_fail_closed = payload["startup_contract"]["artifact_enforcement"]
                ["missing_or_unreadable_fail_closed"]
                .as_bool()
                .unwrap_or(false)
                && payload["startup_contract"]["artifact_enforcement"]
                    ["sha256_mismatch_fail_closed"]
                    .as_bool()
                    .unwrap_or(false)
                && payload["startup_contract"]["artifact_enforcement"]
                    ["workspace_contract_required_before_tool_call"]
                    .as_bool()
                    .unwrap_or(false);
        (
                Some(artifact_sha == Some(expected_contract_sha.as_str())),
                Some(artifact_fail_closed),
                Some(contains_required_summary_field("startup_execution_gate")),
                Some(contains_required_summary_field("startup_next_action")),
                Some(contains_required_summary_field("required_return_task")),
                Some(
                    payload["startup_contract"]["resume_enforcement"]
                        ["required_action_kind_when_resume_required"]
                        .as_str()
                        == Some("resume_required_return_task"),
                ),
                Some(
                    payload["startup_contract"]["resume_enforcement"]
                        ["active_lease_owner_state_field"]
                        .as_str()
                        == Some("lease_owner_state"),
                ),
                Some(
                    payload["startup_contract"]["resume_enforcement"]
                        ["previous_session_owner_value"]
                        .as_str()
                        == Some("previous_session_owner"),
                ),
                Some(
                    payload["startup_contract"]["resume_enforcement"]
                        ["previous_session_owner_must_follow_startup_next_action"]
                        .as_bool()
                        == Some(true),
                ),
                Some(
                    payload["startup_contract"]["resume_enforcement"]["no_silent_drop"]
                        .as_bool()
                        == Some(true),
                ),
                Some(
                    payload["startup_contract"]["runtime_state_artifact"]
                        ["workspace_runtime_state_relative_path"]
                        .as_str()
                        == Some(".amai/continuity/project-chat-startup-state.json")
                        && payload["startup_contract"]["runtime_state_artifact"]
                            ["workspace_runtime_state_artifact_version"]
                            .as_str()
                            == Some("workspace-startup-runtime-state-v4")
                        && payload["startup_contract"]["runtime_state_artifact"]["written_by_tool"]
                            .as_str()
                            == Some("amai_continuity_startup")
                        && payload["startup_contract"]["runtime_state_artifact"]
                            ["source_summary_field"]
                            .as_str()
                            == Some("continuity_startup_summary"),
                ),
                Some(
                    payload["startup_contract"]["runtime_state_artifact"]
                        ["workspace_runtime_state_artifact_version"]
                        .as_str()
                        == Some("workspace-startup-runtime-state-v4"),
                ),
                Some(
                    payload["startup_contract"]["runtime_state_artifact"]
                        ["startup_execution_gate_field"]
                        .as_str()
                        == Some("startup_execution_gate")
                        && payload["startup_contract"]["runtime_state_artifact"]
                            ["startup_execution_gate_version"]
                            .as_str()
                            == Some("startup-execution-gate-v1"),
                ),
                Some(
                    payload["startup_contract"]["runtime_state_artifact"]
                        ["inspection_fallback_cli"]["command"]
                        .as_str()
                        == Some("continuity startup-state")
                        && payload["startup_contract"]["runtime_state_artifact"]
                            ["inspection_fallback_cli"]["requires_repo_root_argument"]
                            .as_bool()
                            == Some(true)
                        && payload["startup_contract"]["runtime_state_artifact"]
                            ["inspection_fallback_cli"]["json_required"]
                            .as_bool()
                            == Some(true)
                        && payload["startup_contract"]["runtime_state_artifact"]
                            ["inspection_fallback_cli"]["returns_startup_execution_gate"]
                            .as_bool()
                            == Some(true),
                ),
                Some(
                    payload["startup_contract"]["runtime_state_artifact"]
                        ["gate_semantics_consistent_field"]
                        .as_str()
                        == Some("gate_semantics_consistent"),
                ),
                Some(
                    payload["startup_contract"]["runtime_state_artifact"]
                        ["gate_semantics_consistent_true_required"]
                        .as_bool()
                        == Some(true),
                ),
                Some(
                    gate_enforcement["gate_field"].as_str() == Some("startup_execution_gate")
                        && gate_enforcement["action_kind_field"].as_str()
                            == Some("action_kind")
                        && gate_enforcement["blocking_field"].as_str() == Some("blocking")
                        && gate_enforcement["resume_state_field"].as_str()
                            == Some("resume_state")
                        && gate_enforcement["required_return_task_present_field"].as_str()
                            == Some("required_return_task_present")
                        && gate_enforcement["required_return_task_headline_field"].as_str()
                            == Some("required_return_task_headline")
                        && gate_enforcement["required_return_task_next_step_field"].as_str()
                            == Some("required_return_task_next_step")
                        && gate_enforcement["lease_owner_state_field"].as_str()
                            == Some("lease_owner_state")
                        && gate_enforcement["must_follow_field"].as_str()
                            == Some("must_follow_startup_next_action")
                        && gate_enforcement["unrelated_work_allowed_field"].as_str()
                            == Some("unrelated_work_allowed")
                        && gate_enforcement["must_read_prompt_text_before_reply_field"].as_str()
                            == Some("must_read_prompt_text_before_reply")
                        && gate_enforcement["required_action_kind_field"].as_str()
                            == Some("required_action_kind_when_resume_required")
                        && gate_enforcement["no_silent_drop_field"].as_str()
                            == Some("no_silent_drop"),
                ),
                Some(
                    gate_enforcement["blocking_true_requires_must_follow"].as_bool()
                        == Some(true)
                        && gate_enforcement["blocking_true_blocks_unrelated_work"].as_bool()
                            == Some(true)
                        && gate_enforcement["must_follow_true_blocks_unrelated_work"].as_bool()
                        == Some(true)
                        && gate_enforcement["unrelated_work_allowed_false_blocks_unrelated_work"]
                            .as_bool()
                            == Some(true)
                        && gate_enforcement["must_read_prompt_text_true_requires_prompt_before_reply"]
                            .as_bool()
                            == Some(true)
                        && gate_enforcement["required_action_kind_resume_required_value"]
                            .as_str()
                            == Some("resume_required_return_task")
                        && gate_enforcement["no_silent_drop_must_be_true"].as_bool()
                            == Some(true),
                ),
            )
    } else {
        (
            None, None, None, None, None, None, None, None, None, None, None, None, None, None,
            None, None, None, None,
        )
    };

    let install_state_sha_matches_current_contract = state
        .startup_contract_sha256
        .as_deref()
        .map(|sha| sha == expected_contract_sha);
    let hermes_compact_instruction = state.client_key == "hermes"
        && startup_instruction_content
            .as_deref()
            .is_some_and(|content| content.contains("compact contract-pointer"));

    let startup_instruction_ok = if hermes_compact_instruction {
        startup_instruction_contains_expected_sha == Some(true)
            && startup_instruction_contains_required_before_tool_call == Some(true)
            && startup_instruction_contains_missing_fail_closed == Some(true)
            && startup_instruction_contains_sha_mismatch_fail_closed == Some(true)
            && startup_instruction_contains_startup_next_action == Some(true)
            && startup_instruction_contains_required_return_task == Some(true)
            && startup_instruction_contains_resume_required_action_kind == Some(true)
            && startup_instruction_contains_execctl_resume_contract_summary == Some(true)
            && startup_instruction_contains_execctl_resume_obligation == Some(true)
            && startup_instruction_contains_runtime_state_artifact == Some(true)
            && startup_instruction_contains_startup_execution_gate == Some(true)
            && startup_instruction_contains_startup_state_fallback_cli == Some(true)
            && startup_instruction_contains_gate_semantics_consistent == Some(true)
    } else {
        startup_instruction_contains_expected_sha == Some(true)
            && startup_instruction_contains_required_before_tool_call == Some(true)
            && startup_instruction_contains_missing_fail_closed == Some(true)
            && startup_instruction_contains_sha_mismatch_fail_closed == Some(true)
            && startup_instruction_contains_startup_next_action == Some(true)
            && startup_instruction_contains_required_return_task == Some(true)
            && startup_instruction_contains_resume_required_action_kind == Some(true)
            && startup_instruction_contains_execctl_resume_contract_summary == Some(true)
            && startup_instruction_contains_execctl_resume_obligation == Some(true)
            && startup_instruction_contains_execctl_active_lease_summary == Some(true)
            && startup_instruction_contains_lease_owner_state == Some(true)
            && startup_instruction_contains_previous_session_owner_value == Some(true)
            && startup_instruction_contains_previous_session_owner_follow == Some(true)
            && startup_instruction_contains_no_silent_drop == Some(true)
            && startup_instruction_contains_runtime_state_artifact == Some(true)
            && startup_instruction_contains_runtime_state_artifact_version == Some(true)
            && startup_instruction_contains_runtime_state_written_by_tool == Some(true)
            && startup_instruction_contains_runtime_state_source_summary_field == Some(true)
            && startup_instruction_contains_project_task_tree == Some(true)
            && startup_instruction_contains_project_task_tree_summary == Some(true)
            && startup_instruction_contains_project_task_ledger == Some(true)
            && startup_instruction_contains_project_task_ledger_summary == Some(true)
            && startup_instruction_contains_startup_execution_gate == Some(true)
            && startup_instruction_contains_startup_state_fallback_cli == Some(true)
            && startup_instruction_contains_gate_field_enforcement == Some(true)
            && startup_instruction_contains_gate_semantics_consistent == Some(true)
    };

    let status = if !startup_instruction_exists {
        "missing_startup_instruction".to_string()
    } else if !startup_contract_exists {
        "missing_startup_contract".to_string()
    } else if !startup_instruction_ok {
        "startup_instruction_drift".to_string()
    } else if startup_contract_sha_matches_current_contract != Some(true)
        || install_state_sha_matches_current_contract != Some(true)
        || startup_contract_enforces_fail_closed != Some(true)
        || startup_contract_contains_startup_execution_gate_field != Some(true)
        || startup_contract_contains_startup_next_action_field != Some(true)
        || startup_contract_contains_required_return_task_field != Some(true)
        || startup_contract_contains_resume_required_action_kind != Some(true)
        || startup_contract_contains_active_lease_owner_state_field != Some(true)
        || startup_contract_contains_previous_session_owner_value != Some(true)
        || startup_contract_contains_previous_session_owner_follow != Some(true)
        || startup_contract_contains_no_silent_drop != Some(true)
        || startup_contract_contains_runtime_state_artifact != Some(true)
        || startup_contract_contains_runtime_state_artifact_version != Some(true)
        || startup_contract_contains_startup_execution_gate != Some(true)
        || startup_contract_contains_startup_state_fallback_cli != Some(true)
        || startup_contract_contains_gate_semantics_consistent_field != Some(true)
        || startup_contract_requires_gate_semantics_consistent_true != Some(true)
        || startup_contract_contains_gate_field_enforcement != Some(true)
        || startup_contract_enforces_gate_field_semantics != Some(true)
    {
        "startup_contract_drift".to_string()
    } else {
        "ok".to_string()
    };

    Ok(Some(StartupArtifactAudit {
        status,
        client_key: state.client_key,
        startup_instruction_path,
        startup_instruction_exists,
        startup_instruction_contains_expected_sha,
        startup_instruction_contains_required_before_tool_call,
        startup_instruction_contains_missing_fail_closed,
        startup_instruction_contains_sha_mismatch_fail_closed,
        startup_instruction_contains_startup_next_action,
        startup_instruction_contains_required_return_task,
        startup_instruction_contains_resume_required_action_kind,
        startup_instruction_contains_execctl_resume_contract_summary,
        startup_instruction_contains_execctl_resume_obligation,
        startup_instruction_contains_execctl_active_lease_summary,
        startup_instruction_contains_lease_owner_state,
        startup_instruction_contains_previous_session_owner_value,
        startup_instruction_contains_previous_session_owner_follow,
        startup_instruction_contains_no_silent_drop,
        startup_instruction_contains_runtime_state_artifact,
        startup_instruction_contains_runtime_state_artifact_version,
        startup_instruction_contains_runtime_state_written_by_tool,
        startup_instruction_contains_runtime_state_source_summary_field,
        startup_instruction_contains_project_task_tree,
        startup_instruction_contains_project_task_tree_summary,
        startup_instruction_contains_project_task_ledger,
        startup_instruction_contains_project_task_ledger_summary,
        startup_instruction_contains_startup_execution_gate,
        startup_instruction_contains_startup_state_fallback_cli,
        startup_instruction_contains_gate_field_enforcement,
        startup_instruction_contains_gate_semantics_consistent,
        startup_contract_path,
        startup_contract_exists,
        startup_contract_sha_matches_current_contract,
        install_state_sha_matches_current_contract,
        startup_contract_enforces_fail_closed,
        startup_contract_contains_startup_execution_gate_field,
        startup_contract_contains_startup_next_action_field,
        startup_contract_contains_required_return_task_field,
        startup_contract_contains_resume_required_action_kind,
        startup_contract_contains_active_lease_owner_state_field,
        startup_contract_contains_previous_session_owner_value,
        startup_contract_contains_previous_session_owner_follow,
        startup_contract_contains_no_silent_drop,
        startup_contract_contains_runtime_state_artifact,
        startup_contract_contains_runtime_state_artifact_version,
        startup_contract_contains_startup_execution_gate,
        startup_contract_contains_startup_state_fallback_cli,
        startup_contract_contains_gate_semantics_consistent_field,
        startup_contract_requires_gate_semantics_consistent_true,
        startup_contract_contains_gate_field_enforcement,
        startup_contract_enforces_gate_field_semantics,
    }))
}

fn save_install_state(repo_root: &Path, state: &InstallState) -> Result<()> {
    let path = install_state_path(repo_root);
    if path.is_symlink() {
        bail!(
            "refusing symlink install-state path {}; preserve it and reconcile manually",
            path.display()
        );
    }
    let state_root = client_lifecycle_state_root()?;
    ensure_private_state_dir(&state_root)?;
    ensure_private_state_dir(&state_root.join("locks"))?;
    let _lock = crate::atomic_file::lock_nonblocking(&state_root.join("locks/install-state.lock"))?;
    let bytes = serde_json::to_vec_pretty(state).context("failed to serialize install state")?;
    atomic_replace_file(&path, &bytes, 0o600)?;
    Ok(())
}
fn install_memory_bridge(repo_root: &Path) -> Result<MemoryBridgeInstallSummary> {
    #[cfg(not(unix))]
    {
        let _ = repo_root;
        bail!(
            "local memory bridge install is supported only on Unix-like hosts; on Windows use WSL2 or remote client config"
        );
    }
    #[cfg(unix)]
    {
        let bin_dir = home_dir()
            .ok_or_else(|| anyhow!("failed to resolve home directory for memory bridge"))?
            .join(".local/bin");
        fs::create_dir_all(&bin_dir)
            .with_context(|| format!("failed to create {}", bin_dir.display()))?;
        let bridge_path = bin_dir.join("memory");
        let target = compiled_binary_path(repo_root, "target/release", "memory");
        if !target.is_file() {
            return Ok(MemoryBridgeInstallSummary {
                installed: false,
                bridge_path,
                backup_path: None,
                status: format!(
                    "Пропущен: release-only memory bridge {} ещё не собран в этом install contour; VS Code onboarding остаётся рабочим.",
                    target.display()
                ),
            });
        }

        let mut backup_path = None;
        let status = if let Ok(current_target) = fs::read_link(&bridge_path) {
            if current_target == target {
                "Amai bridge уже был установлен и остался активным.".to_string()
            } else {
                let backup = bridge_path.with_extension("pre-amai-backup");
                if !backup.exists() {
                    fs::rename(&bridge_path, &backup).with_context(|| {
                        format!(
                            "failed to preserve previous memory bridge {} -> {}",
                            bridge_path.display(),
                            backup.display()
                        )
                    })?;
                } else {
                    fs::remove_file(&bridge_path)
                        .with_context(|| format!("failed to replace {}", bridge_path.display()))?;
                }
                std::os::unix::fs::symlink(&target, &bridge_path).with_context(|| {
                    format!(
                        "failed to create Amai memory bridge {} -> {}",
                        bridge_path.display(),
                        target.display()
                    )
                })?;
                backup_path = Some(backup);
                "Старый memory bridge заменён на Amai.".to_string()
            }
        } else if bridge_path.exists() {
            let backup = bridge_path.with_extension("pre-amai-backup");
            if !backup.exists() {
                fs::rename(&bridge_path, &backup).with_context(|| {
                    format!(
                        "failed to preserve previous memory bridge {} -> {}",
                        bridge_path.display(),
                        backup.display()
                    )
                })?;
            } else {
                fs::remove_file(&bridge_path)
                    .with_context(|| format!("failed to replace {}", bridge_path.display()))?;
            }
            std::os::unix::fs::symlink(&target, &bridge_path).with_context(|| {
                format!(
                    "failed to create Amai memory bridge {} -> {}",
                    bridge_path.display(),
                    target.display()
                )
            })?;
            backup_path = Some(backup);
            "Старый memory executable заменён на Amai.".to_string()
        } else {
            std::os::unix::fs::symlink(&target, &bridge_path).with_context(|| {
                format!(
                    "failed to create Amai memory bridge {} -> {}",
                    bridge_path.display(),
                    target.display()
                )
            })?;
            "Amai memory bridge установлен впервые.".to_string()
        };

        Ok(MemoryBridgeInstallSummary {
            installed: true,
            bridge_path,
            backup_path,
            status,
        })
    }
}

fn build_install_status(
    previous_state: Option<&InstallState>,
    config_existed_before: bool,
    package_version: &str,
    repo_revision: &str,
    client_key: &str,
    output: &Path,
) -> String {
    match previous_state {
        Some(previous)
            if previous.package_version == package_version
                && previous.repo_revision == repo_revision
                && previous.client_key == client_key
                && previous.client_config == output.display().to_string() =>
        {
            "Amai уже был установлен. Обновление не требовалось; текущая версия уже актуальна."
                .to_string()
        }
        Some(previous) if previous.client_key == client_key => format!(
            "Amai обновлён: было {} ({}) , стало {} ({}).",
            previous.package_version, previous.repo_revision, package_version, repo_revision
        ),
        _ if config_existed_before => {
            "Amai уже был настроен раньше. Текущая установка аккуратно пересинхронизировала конфигурацию."
                .to_string()
        }
        _ => "Amai установлен впервые.".to_string(),
    }
}

fn human_client_reason(reason: &str) -> String {
    if let Some(value) = reason.strip_prefix("env_var:") {
        return format!("нашёл признак клиента в переменной окружения {value}");
    }
    if let Some(value) = reason.strip_prefix("workspace_marker:") {
        return format!("нашёл рабочий marker {value} в текущем проекте");
    }
    if let Some(value) = reason.strip_prefix("home_marker:") {
        return format!("нашёл marker {value} в домашнем профиле пользователя");
    }
    match reason {
        "explicit_client" => "клиент был указан вручную".to_string(),
        "fallback_client" => {
            "явных признаков не нашлось, поэтому выбран безопасный вариант по умолчанию".to_string()
        }
        other => other.to_string(),
    }
}

fn explain_capacity_item(item: &str) -> String {
    match item {
        "полный локальный bootstrap" => "Полный локальный bootstrap: Amai сможет сам поднять свои внутренние сервисы на этой машине без отдельного внешнего сервера.".to_string(),
        "индексация реальных проектов" => "Индексация реальных проектов: можно подключать настоящие рабочие репозитории, а не только маленькие demo-данные.".to_string(),
        "жёсткие proof и benchmark контуры" => "Жёсткие proof и benchmark-контуры: эта машина подходит не только для запуска, но и для серьёзных проверок и замеров.".to_string(),
        "наблюдаемость и monitoring profile" => "Наблюдаемость и monitoring profile: можно включать метрики и следить за состоянием сервисов, а не работать вслепую.".to_string(),
        "remote MCP" => "Remote MCP: Amai можно держать удалённо, а IDE подключать к нему как к внешнему инструменту.".to_string(),
        "маленьких fixture-проектов" => "Маленькие fixture-проекты: этот режим рассчитан на лёгкие демонстрационные и проверочные корпуса, а не на большие реальные базы кода.".to_string(),
        "smoke и demo" => "Smoke и demo: режим подходит для быстрого показа продукта и лёгких проверок без тяжёлой нагрузки.".to_string(),
        "лёгкого удалённого product path" => "Лёгкий удалённый product path: можно держать Amai на слабом удалённом хосте и пользоваться им как удалённым помощником.".to_string(),
        other => other.to_string(),
    }
}

fn collect_install_machine_summary(repo_root: &Path) -> Result<InstallMachineSummary> {
    let mut system = System::new_all();
    system.refresh_memory();
    let cpu_model = system
        .cpus()
        .first()
        .map(|cpu| cpu.brand().trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "модель CPU не определена".to_string());
    let disks = Disks::new_with_refreshed_list();
    let available_disk_gib = disk_available_for_path(&disks, repo_root)
        .map(bytes_to_gib)
        .unwrap_or_default();
    Ok(InstallMachineSummary {
        cpu_model,
        logical_cpus: system.cpus().len(),
        total_memory_gib: bytes_to_gib(system.total_memory()),
        available_memory_gib: bytes_to_gib(system.available_memory()),
        memory_type: detect_memory_type()
            .unwrap_or_else(|| "система не дала определить автоматически".to_string()),
        available_disk_gib,
    })
}

async fn collect_install_metrics_summary(cfg: &config::AppConfig) -> Result<InstallMetricsSummary> {
    let snapshot = observe::collect_snapshot_preview(cfg).await?;
    Ok(InstallMetricsSummary {
        postgres_query_probe_p95_ms: snapshot["postgres"]["query_probe_p95_ms"].as_f64(),
        postgres_connection_usage_ratio: snapshot["postgres"]["connection_usage_ratio"].as_f64(),
        nats_publish_probe_p95_ms: snapshot["nats"]["publish_probe_p95_ms"].as_f64(),
        nats_consumer_lag_msgs: snapshot["nats"]["consumer_lag_msgs"].as_f64(),
        qdrant_index_optimize_queue: snapshot["qdrant"]["index_optimize_queue"].as_f64(),
        qdrant_memory_resident_mb: snapshot["qdrant"]["memory_resident_bytes"]
            .as_f64()
            .map(|value| value / (1024.0 * 1024.0)),
        sla_pass: snapshot["sla"]["summary"]["pass"].as_u64(),
        sla_alert: snapshot["sla"]["summary"]["alert"].as_u64(),
        sla_critical: snapshot["sla"]["summary"]["critical"].as_u64(),
        sla_unknown: snapshot["sla"]["summary"]["unknown"].as_u64(),
        retrieval_hot_p95_ms: snapshot["latest_retrieval_hot"]["benchmark"]["p95_ms"].as_f64(),
        retrieval_cold_p95_ms: snapshot["latest_retrieval_cold"]["benchmark"]["p95_ms"].as_f64(),
        load_hot_qps: snapshot["latest_retrieval_load_hot"]["load_verification"]["qps"].as_f64(),
        parser_coverage_ratio:
            snapshot["latest_index_project"]["index_project"]["parser_coverage_ratio"].as_f64(),
        token_savings_percent:
            snapshot["latest_token_benchmark"]["token_benchmark"]["savings"]["savings_percent"]
                .as_f64(),
        token_savings_factor:
            snapshot["latest_token_benchmark"]["token_benchmark"]["savings"]["savings_factor"]
                .as_f64(),
        token_saved_session_total: snapshot["token_budget_report"]["token_budget_report"]
            ["current_session"]["total_saved_tokens"]
            .as_u64(),
        token_saved_window_total: snapshot["token_budget_report"]["token_budget_report"]
            ["rolling_window"]["total_saved_tokens"]
            .as_u64(),
        token_saved_lifetime_total: snapshot["token_budget_report"]["token_budget_report"]
            ["lifetime"]["total_saved_tokens"]
            .as_u64(),
        token_savings_percent_session: snapshot["token_budget_report"]["token_budget_report"]
            ["current_session"]["savings_percent"]
            .as_f64(),
        token_savings_percent_window: snapshot["token_budget_report"]["token_budget_report"]
            ["rolling_window"]["savings_percent"]
            .as_f64(),
        token_savings_percent_lifetime: snapshot["token_budget_report"]["token_budget_report"]
            ["lifetime"]["savings_percent"]
            .as_f64(),
        token_window_label: snapshot["token_budget_report"]["token_budget_report"]["profile"]
            ["rolling_window_hours"]
            .as_u64()
            .map(|hours| format!("{hours} ч")),
        token_headline_title: snapshot["token_budget_report"]["token_budget_report"]["headline"]
            ["title"]
            .as_str()
            .map(ToOwned::to_owned),
        token_headline_value_percent: snapshot["token_budget_report"]["token_budget_report"]
            ["headline"]["value_percent"]
            .as_f64(),
        token_headline_saved_tokens: snapshot["token_budget_report"]["token_budget_report"]
            ["headline"]["saved_tokens"]
            .as_i64(),
        token_headline_scope_label: snapshot["token_budget_report"]["token_budget_report"]
            ["headline"]["scope_label"]
            .as_str()
            .map(ToOwned::to_owned),
        latest_retrieval_included_reasons: working_state_reason_summary(
            &snapshot,
            "included_reasons_summary",
            "included",
        ),
        latest_retrieval_excluded_reasons: working_state_reason_summary(
            &snapshot,
            "excluded_reasons_summary",
            "not_included",
        ),
    })
}

fn working_state_reason_summary(
    snapshot: &Value,
    summary_key: &str,
    trace_key: &str,
) -> Option<String> {
    let restore = preferred_working_state_reason_restore(snapshot)?;
    if let Some(value) = restore[summary_key]
        .as_str()
        .filter(|value| !value.is_empty())
    {
        return Some(value.to_string());
    }
    let items = restore["latest_decision_trace"][trace_key].as_array()?;
    let parts = items
        .iter()
        .take(3)
        .filter_map(|item| {
            let reason = item["reason"].as_str()?.trim();
            if reason.is_empty() {
                return None;
            }
            let strategy = match item["strategy"].as_str().unwrap_or_default() {
                "exact_documents" => "точные совпадения",
                "symbol_hits" => "совпадения по символам",
                "lexical_chunks" => "текстовые фрагменты",
                "semantic_chunks" => "смысловые фрагменты",
                other => other,
            };
            let count = item["count"].as_u64();
            Some(match count {
                Some(value) if value > 0 => format!("{strategy} ({value}) — {reason}"),
                _ => format!("{strategy} — {reason}"),
            })
        })
        .collect::<Vec<_>>();
    if parts.is_empty() {
        None
    } else {
        Some(parts.join(" • "))
    }
}

fn preferred_working_state_reason_restore(snapshot: &Value) -> Option<&Value> {
    let repo_restore = &snapshot["latest_repo_working_state_restore"]["working_state_restore"];
    if repo_restore.is_object() {
        return Some(repo_restore);
    }
    let global_restore = &snapshot["latest_working_state_restore"]["working_state_restore"];
    global_restore.is_object().then_some(global_restore)
}

fn detect_memory_type() -> Option<String> {
    if let Some(value) = [
        command_memory_type("dmidecode", &["--type", "17"]),
        command_memory_type("lshw", &["-class", "memory"]),
    ]
    .into_iter()
    .flatten()
    .next()
    {
        return Some(value);
    }
    None
}

fn command_memory_type(program: &str, args: &[&str]) -> Option<String> {
    let output = std::process::Command::new(program)
        .args(args)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    extract_memory_generation(&text)
}

fn extract_memory_generation(text: &str) -> Option<String> {
    for candidate in ["DDR5", "LPDDR5", "DDR4", "LPDDR4", "DDR3"] {
        if text.contains(candidate) {
            return Some(candidate.to_string());
        }
    }
    None
}

fn has_post_install_runtime_metrics(metrics: &InstallMetricsSummary) -> bool {
    metrics.retrieval_hot_p95_ms.is_some()
        || metrics.retrieval_cold_p95_ms.is_some()
        || metrics.load_hot_qps.is_some()
        || metrics.token_savings_percent.is_some()
        || metrics.token_saved_lifetime_total.is_some()
}

fn format_ms(value: Option<f64>) -> String {
    value
        .map(|number| format!("{number:.3} ms"))
        .unwrap_or_else(|| "ещё нет данных".to_string())
}

fn format_ratio_percent(value: Option<f64>) -> String {
    value
        .map(|number| format!("{:.2}%", number * 100.0))
        .unwrap_or_else(|| "ещё нет данных".to_string())
}

fn format_percent_value(value: Option<f64>) -> String {
    value
        .map(|number| format!("{number:.2}%"))
        .unwrap_or_else(|| "ещё нет данных".to_string())
}

fn format_mebibytes(value: Option<f64>) -> String {
    value
        .map(|number| format!("{number:.2} MiB"))
        .unwrap_or_else(|| "ещё нет данных".to_string())
}

fn format_count(value: Option<f64>) -> String {
    value
        .map(|number| format!("{number:.0}"))
        .unwrap_or_else(|| "ещё нет данных".to_string())
}

fn format_u64(value: Option<u64>) -> String {
    value
        .map(|number| number.to_string())
        .unwrap_or_else(|| "?".to_string())
}

fn format_i64(value: Option<i64>) -> String {
    value
        .map(|number| number.to_string())
        .unwrap_or_else(|| "?".to_string())
}

fn format_qps(value: Option<f64>) -> String {
    value
        .map(|number| format!("{number:.2} qps"))
        .unwrap_or_else(|| "ещё нет данных".to_string())
}

fn format_factor(value: Option<f64>) -> String {
    value
        .map(|number| format!("{number:.2}x меньше токенов"))
        .unwrap_or_else(|| "ещё нет данных".to_string())
}

fn bytes_to_gib(bytes: u64) -> f64 {
    bytes as f64 / (1024.0 * 1024.0 * 1024.0)
}

fn disk_available_for_path(disks: &Disks, path: &Path) -> Option<u64> {
    let canonical = path.canonicalize().ok()?;
    disks
        .iter()
        .filter(|disk| canonical.starts_with(disk.mount_point()))
        .max_by_key(|disk| disk.mount_point().as_os_str().len())
        .map(|disk| disk.available_space())
}

fn target_profile_name(
    report: &Option<profiles::PreflightReport>,
    args: &BootstrapOnboardingArgs,
) -> String {
    report
        .as_ref()
        .map(|value| value.profile.display_name.clone())
        .unwrap_or_else(|| args.stack_profile.clone())
}

fn confirm_local_installation(
    args: &BootstrapOnboardingArgs,
    repo_root: &Path,
    client_resolution: &ClientResolution,
    report: &profiles::PreflightReport,
) -> Result<()> {
    if args.yes {
        return Ok(());
    }

    println!();
    println!("Если продолжить, Amai сделает следующее:");
    println!("- создаст или досинхронизирует файл .env");
    println!("- поднимет локальный stack, если он ещё не поднят");
    println!("- при необходимости соберёт release binary");
    println!(
        "- подготовит MCP config для клиента: {}",
        client_resolution.target.display_name
    );
    println!("- рабочий корень установки: {}", repo_root.display());
    println!("- выбранный профиль: {}", report.profile.display_name);
    println!();
    print!("Если согласны продолжать, напишите ДА и нажмите Enter: ");
    io::stdout().flush().context("failed to flush stdout")?;

    let mut answer = String::new();
    if !io::stdin().is_terminal() {
        println!("Подсказка: для автоматизации можно передать --yes.");
    }
    let bytes_read = io::stdin()
        .read_line(&mut answer)
        .context("failed to read confirmation input")?;
    if bytes_read == 0 {
        bail!("installation cancelled because no confirmation was provided");
    }
    let normalized = answer.trim();
    let approved = matches!(normalized, "ДА" | "да" | "Да" | "yes" | "YES" | "y" | "Y");
    if !approved {
        bail!("installation cancelled by user before any changes were made");
    }

    Ok(())
}

pub async fn disconnect(args: &BootstrapDisconnectArgs) -> Result<()> {
    let summary = disconnect_summary(args).await?;
    print_disconnect_summary(&summary)?;
    Ok(())
}

pub async fn remove(args: &BootstrapDisconnectArgs) -> Result<()> {
    let summary = disconnect_summary(args).await?;
    print_disconnect_summary(&summary)?;
    if !full_remove_mode_enabled() {
        return Ok(());
    }
    let full_remove = full_remove_runtime(&summary).await?;
    println!("full_remove: true");
    println!(
        "systemd_user_unit_removed: {}",
        full_remove.systemd_user_unit_removed
    );
    println!("stack_down_succeeded: {}", full_remove.stack_down_succeeded);
    println!("state_tree_removed: {}", full_remove.state_tree_removed);
    println!(
        "install_state_removed: {}",
        full_remove.install_state_removed
    );
    println!("repo_root_removed: {}", full_remove.repo_root_removed);
    println!("support_root_removed: {}", full_remove.support_root_removed);
    println!(
        "vscode_bridge_removed: {}",
        full_remove.vscode_bridge_removed
    );
    println!("next_step_1: verify that Amai is no longer installed on this host");
    println!("next_step_2: reinstall from GitHub only if you intentionally want Amai back");
    Ok(())
}

fn full_remove_mode_enabled() -> bool {
    matches!(
        env::var("AMAI_BOOTSTRAP_REMOVE_MODE").ok().as_deref(),
        Some("1" | "true" | "TRUE" | "full" | "FULL")
    )
}

async fn disconnect_summary(args: &BootstrapDisconnectArgs) -> Result<DisconnectSummary> {
    let repo_root = discover_repo_root(args.cwd.as_deref())?;
    let workspace_root = resolve_workspace_root(&repo_root, args.workspace_root.as_deref())?;
    let install_state_before = load_install_state(&repo_root)?;
    let client_resolution =
        resolve_client_target_with_roots(&repo_root, &workspace_root, &args.client, false)?;
    let target = client_resolution.target.clone();
    let output = resolve_output_path(&workspace_root, &target, args.output.as_ref())?;
    let lifecycle_enabled = matches!(
        client_resolution.client_key.as_str(),
        "codex" | "continue" | "cline" | "opencode" | "kimi-code"
    );
    let needs_startup_rules_lock = target
        .startup_instructions
        .as_ref()
        .is_some_and(|startup| startup.mode == "managed_append_block");
    let _workspace_lock = if lifecycle_enabled || needs_startup_rules_lock {
        Some(crate::atomic_file::lock_nonblocking(
            &client_workspace_lock_path(client_workspace_lock_key(&client_resolution), &workspace_root)?,
        )?)
    } else {
        None
    };
    preflight_workspace_managed_paths(&workspace_root, &client_resolution.client_key)?;
    preflight_workspace_config_symlink(&output, &workspace_root, &target.install_scope)?;
    preflight_startup_instructions(&workspace_root, &repo_root, &client_resolution)?;

    if args.client_wide && target.install_scope != "user_global" {
        bail!("--client-wide is only valid for user-global MCP config targets");
    }

    let config_args = McpConfigArgs {
        client: client_resolution.client_key.clone(),
        server_name: "amai".to_string(),
        launcher_platform: "auto".to_string(),
        ssh_destination: None,
        remote_repo_root: None,
        command: None,
        cwd: Some(repo_root.clone()),
        project_root: Some(workspace_root.clone()),
        output: Some(output.clone()),
    };
    let existing_journal = if lifecycle_enabled {
        existing_client_lifecycle_journal(&client_resolution.client_key, &workspace_root, &output)?
    } else {
        None
    };
    if existing_journal
        .as_ref()
        .is_some_and(|journal| journal.operation != "disconnect")
    {
        bail!(
            "unfinished {} transaction exists for {}; resume that operation before disconnecting",
            existing_journal.as_ref().unwrap().operation,
            client_resolution.client_key
        );
    }
    if let Some(marker) = match client_resolution.client_key.as_str() {
        "kimi-code" => Some(".kimi-code/amai-continuity.in-progress"),
        "opencode" => Some(".opencode/plugins/amai-continuity.in-progress"),
        _ => None,
    } {
        validate_in_progress_marker_for_journal(
            &workspace_root,
            marker,
            existing_journal.as_ref(),
            "disconnect",
        )?;
    }

    let config_present = mcp::client_config_contains_server(&config_args)?;
    let current_fingerprint = if lifecycle_enabled && config_present {
        Some(
            mcp::client_config_server_fingerprint(&config_args)?.ok_or_else(|| {
                anyhow!(
                    "MCP config reports Amai present but its entry could not be fingerprinted: {}",
                    output.display()
                )
            })?,
        )
    } else {
        None
    };
    let rendered_entry_fingerprint = if lifecycle_enabled {
        Some(mcp::rendered_client_config_server_fingerprint(
            &config_args,
        )?)
    } else {
        None
    };
    let install_record = if lifecycle_enabled {
        lookup_client_install_record(&client_resolution.client_key, &workspace_root, &output)?
    } else {
        None
    };
    let global_conflicts = if lifecycle_enabled && target.install_scope == "user_global" {
        let canonical_config = canonical_config_path_identity(&output)?;
        active_global_config_conflicts(
            &client_resolution.client_key,
            &workspace_root,
            &canonical_config,
        )?
    } else {
        Vec::new()
    };
    if !global_conflicts.is_empty() && !args.client_wide {
        bail!(
            "{} uses one user-global MCP entry also recorded for active workspace(s) {}; disconnect is client-wide, rerun with --client-wide only if that is intended",
            client_resolution.client_key,
            global_conflicts
                .iter()
                .map(|record| record.workspace_root.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        );
    }

    if lifecycle_enabled && config_present {
        if let Some(record) = install_record.as_ref() {
            if Some(record.config_entry_fingerprint.as_str()) != current_fingerprint.as_deref() {
                bail!(
                    "refusing to disconnect {} from {}: the Amai server entry differs from the recorded managed entry",
                    client_resolution.client_key,
                    output.display()
                );
            }
        } else {
            let legacy_state_matches = install_state_before.as_ref().is_some_and(|state| {
                legacy_install_state_matches(
                    state,
                    &client_resolution.client_key,
                    &repo_root,
                    &workspace_root,
                    &output,
                )
            });
            let legacy_entry_matches = legacy_state_matches
                && mcp::client_config_server_matches_known_legacy(&config_args, &repo_root)?;
            let resumable_entry_matches = existing_journal
                .as_ref()
                .is_some_and(|journal| journal.operation == "disconnect")
                && current_fingerprint.as_deref() == rendered_entry_fingerprint.as_deref();
            let client_wide_owned_entry = args.client_wide
                && global_conflicts.iter().any(|record| {
                    Some(record.config_entry_fingerprint.as_str()) == current_fingerprint.as_deref()
                });
            if !legacy_entry_matches && !resumable_entry_matches && !client_wide_owned_entry {
                bail!(
                    "refusing to remove unregistered existing Amai MCP entry in {}; no matching managed-entry fingerprint, exact legacy install state, verified resumable transaction, or confirmed shared owner exists",
                    output.display()
                );
            }
        }
    }

    let mut lifecycle_txn = if lifecycle_enabled {
        Some(ClientLifecycleTxn::begin(
            &client_resolution.client_key,
            &workspace_root,
            &output,
            "disconnect",
        )?)
    } else {
        None
    };
    let backup = maybe_backup_user_global(&output, &target.install_scope)?;
    let marker_paths = match client_resolution.client_key.as_str() {
        "kimi-code" => Some((
            ".kimi-code/amai-continuity.disabled",
            ".kimi-code/amai-continuity.in-progress",
        )),
        "opencode" => Some((
            ".opencode/plugins/amai-continuity.disabled",
            ".opencode/plugins/amai-continuity.in-progress",
        )),
        _ => None,
    };
    if let Some((disabled_marker, in_progress_marker)) = marker_paths {
        validate_workspace_marker(&workspace_root, disabled_marker, "disabled")?;
        validate_workspace_marker(&workspace_root, in_progress_marker, "in-progress")?;
        let transaction_id = lifecycle_txn
            .as_ref()
            .ok_or_else(|| anyhow!("native client lifecycle journal is missing"))?
            .transaction_id()
            .to_string();
        write_workspace_marker(
            &workspace_root,
            disabled_marker,
            "disabled",
            &transaction_id,
            false,
        )?;
        write_workspace_marker(
            &workspace_root,
            in_progress_marker,
            "in-progress",
            &transaction_id,
            true,
        )?;
        lifecycle_txn
            .as_mut()
            .expect("transaction checked")
            .set_phase("native_disable_markers_written")?;
    }
    if client_resolution.client_key == "kimi-code"
        && (install_record.is_some() || config_present || existing_journal.is_some())
    {
        update_kimi_workspace_registration(&workspace_root, false)?;
        lifecycle_txn
            .as_mut()
            .expect("Kimi lifecycle transaction exists")
            .set_phase("workspace_registered_inactive")?;
    }

    let startup_instructions_removed = remove_startup_instructions(
        &workspace_root,
        &repo_root,
        &client_resolution.client_key,
        &target,
    )?;
    if let Some(txn) = lifecycle_txn.as_mut() {
        txn.set_phase("startup_instructions_removed")?;
    }
    let client_runtime_removed = remove_client_runtime_artifacts(
        &workspace_root,
        &repo_root,
        &client_resolution.client_key,
        &output,
    )?;
    if let Some(txn) = lifecycle_txn.as_mut() {
        txn.set_phase("client_runtime_removed")?;
    }
    let result = if lifecycle_enabled && config_present {
        let fingerprint = install_record
            .as_ref()
            .map(|record| record.config_entry_fingerprint.as_str())
            .or(current_fingerprint.as_deref())
            .ok_or_else(|| anyhow!("verified Amai server entry has no fingerprint"))?;
        mcp::remove_client_config_if_fingerprint(&config_args, args.purge_empty_file, fingerprint)?
    } else {
        mcp::remove_client_config(&config_args, args.purge_empty_file)?
    };
    if let Some(txn) = lifecycle_txn.as_mut() {
        txn.set_phase("client_config_removed")?;
    }
    if lifecycle_enabled && (install_record.is_some() || args.client_wide) {
        mark_client_install_disconnected(
            &client_resolution.client_key,
            &workspace_root,
            &output,
            args.client_wide,
        )?;
        lifecycle_txn
            .as_mut()
            .expect("lifecycle transaction exists")
            .set_phase("install_registry_updated")?;
    }
    if let Some(txn) = lifecycle_txn.as_mut() {
        txn.set_phase("ready_to_commit")?;
    }
    if let Some((_, in_progress_marker)) = marker_paths {
        remove_workspace_marker(&workspace_root, in_progress_marker, "in-progress")?;
    }
    if let Some(txn) = lifecycle_txn {
        txn.commit()?;
    }

    Ok(DisconnectSummary {
        repo_root,
        install_state_before,
        client_key: client_resolution.client_key,
        client_display_name: target.display_name,
        client_resolution_mode: if client_resolution.auto_selected {
            "auto_detected".to_string()
        } else {
            "explicit".to_string()
        },
        client_detection_reason: client_resolution.reason,
        client_config: output,
        backup_file: backup,
        startup_instructions_removed,
        client_runtime_removed,
        config_remove_result: result,
    })
}

fn print_disconnect_summary(summary: &DisconnectSummary) -> Result<()> {
    println!("disconnect completed");
    println!("client: {}", summary.client_key);
    println!("client_display_name: {}", summary.client_display_name);
    println!("client_resolution_mode: {}", summary.client_resolution_mode);
    println!(
        "client_detection_reason: {}",
        summary.client_detection_reason
    );
    println!("client_config: {}", summary.client_config.display());
    println!("server_removed: {}", summary.config_remove_result.removed);
    println!("file_purged: {}", summary.config_remove_result.purged_file);
    if let Some(startup_summary) = &summary.startup_instructions_removed {
        println!("startup_instruction_removed: true");
        println!(
            "startup_instruction_path: {}",
            startup_summary.output_path.display()
        );
        println!("startup_instruction_status: {}", startup_summary.status);
    } else {
        println!("startup_instruction_removed: false");
    }
    if let Some(client_runtime_summary) = &summary.client_runtime_removed {
        println!("client_runtime_removed: true");
        println!(
            "client_runtime_path: {}",
            client_runtime_summary.output_path.display()
        );
        println!("client_runtime_status: {}", client_runtime_summary.status);
    } else {
        println!("client_runtime_removed: false");
    }
    if let Some(state) = &summary.install_state_before {
        if let Some(startup_contract_path) = &state.startup_contract_path {
            println!("startup_contract_path: {}", startup_contract_path);
        }
        if let Some(startup_contract_status) = &state.startup_contract_status {
            println!("startup_contract_status: {}", startup_contract_status);
        }
        if let Some(startup_contract_sha256) = &state.startup_contract_sha256 {
            println!("startup_contract_sha256: {}", startup_contract_sha256);
        }
        if let Some(memory_bridge_path) = &state.memory_bridge_path {
            println!("memory_bridge: {}", memory_bridge_path);
        }
        if let Some(memory_bridge_backup_path) = &state.memory_bridge_backup_path {
            println!("memory_bridge_backup: {}", memory_bridge_backup_path);
        }
    }
    if let Some(backup) = &summary.backup_file {
        println!("backup_file: {}", backup.display());
    }
    if let Some(memory_bridge_summary) = restore_memory_bridge(
        summary.repo_root.as_path(),
        summary.install_state_before.as_ref(),
    )? {
        println!("memory_bridge_restore: {}", memory_bridge_summary);
    }
    println!("next_step_1: reload the client window or restart the client");
    println!("next_step_2: verify that Amai is no longer listed as an MCP server");
    Ok(())
}

async fn full_remove_runtime(summary: &DisconnectSummary) -> Result<FullRemoveSummary> {
    let repo_root = &summary.repo_root;
    let managed_clone_root = managed_clone_root()?;
    let mut full_remove = FullRemoveSummary::default();
    let install_state_path = install_state_path(repo_root);
    let install_state_present_before = install_state_path.exists();

    if summary.client_key == "vscode" {
        full_remove.vscode_bridge_removed = remove_vscode_bridge_install().await?;
    }

    full_remove.systemd_user_unit_removed = remove_stack_autostart_unit().await?;
    full_remove.stack_down_succeeded = compose_down_stack(repo_root).await?;

    let state_dir = repo_root.join("state");
    let tmp_dir = repo_root.join("tmp");
    let mut state_tree_removed = false;
    state_tree_removed |= remove_tree_forcefully(&state_dir).await?;
    state_tree_removed |= remove_tree_forcefully(&tmp_dir).await?;
    full_remove.state_tree_removed = state_tree_removed;

    if install_state_path.exists() {
        fs::remove_file(&install_state_path)
            .with_context(|| format!("failed to remove {}", install_state_path.display()))?;
        full_remove.install_state_removed = true;
    } else if install_state_present_before {
        full_remove.install_state_removed = true;
    }

    if repo_root == &managed_clone_root {
        let fallback_cwd = managed_clone_root
            .parent()
            .map(Path::to_path_buf)
            .or_else(home_dir)
            .unwrap_or_else(std::env::temp_dir);
        env::set_current_dir(&fallback_cwd).with_context(|| {
            format!(
                "failed to leave managed clone root before removal: {}",
                fallback_cwd.display()
            )
        })?;
        if remove_tree_forcefully(repo_root).await? {
            full_remove.repo_root_removed = true;
        }
        if let Some(parent) = managed_clone_root.parent()
            && parent.exists()
            && is_directory_empty(parent)?
        {
            fs::remove_dir(parent)
                .with_context(|| format!("failed to remove empty {}", parent.display()))?;
            full_remove.support_root_removed = true;
        }
    }

    Ok(full_remove)
}

async fn remove_stack_autostart_unit() -> Result<bool> {
    let home = home_dir().ok_or_else(|| anyhow!("failed to resolve home directory"))?;
    let unit_path = home.join(".config/systemd/user/amai-stack.service");
    if command_exists("systemctl").await {
        let _ = Command::new("systemctl")
            .arg("--user")
            .arg("disable")
            .arg("--now")
            .arg("amai-stack.service")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .await;
        let _ = Command::new("systemctl")
            .arg("--user")
            .arg("daemon-reload")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .await;
    }
    if unit_path.exists() {
        fs::remove_file(&unit_path)
            .with_context(|| format!("failed to remove {}", unit_path.display()))?;
        return Ok(true);
    }
    Ok(false)
}

async fn compose_down_stack(repo_root: &Path) -> Result<bool> {
    if !repo_root.join("compose.yaml").is_file() {
        return Ok(false);
    }
    let mut command = docker_command(repo_root);
    let status = command
        .arg("compose")
        .arg("--profile")
        .arg("monitoring")
        .arg("down")
        .arg("--remove-orphans")
        .arg("--volumes")
        .current_dir(repo_root)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .await;
    match status {
        Ok(result) if result.success() => Ok(true),
        Ok(_) | Err(_) => Ok(false),
    }
}

fn docker_command(repo_root: &Path) -> Command {
    let wrapper = repo_root.join("scripts/docker_wrapper.sh");
    if wrapper.is_file() {
        return Command::new(wrapper);
    }
    Command::new("docker")
}

async fn remove_vscode_bridge_install() -> Result<bool> {
    let home = home_dir().ok_or_else(|| anyhow!("failed to resolve home directory"))?;
    let mut removed_any = false;
    let mut seen_roots = std::collections::BTreeSet::new();
    let extension_roots = [
        home.join(".vscode/extensions"),
        home.join(".vscode-oss/extensions"),
    ];

    for extensions_root in extension_roots {
        if !seen_roots.insert(extensions_root.clone()) {
            continue;
        }
        let registry_path = extensions_root.join("extensions.json");

        if extensions_root.is_dir() {
            for entry in fs::read_dir(&extensions_root)
                .with_context(|| format!("failed to read {}", extensions_root.display()))?
            {
                let entry = entry?;
                let path = entry.path();
                let name = entry.file_name();
                let name = name.to_string_lossy();
                if !(name.starts_with("amai.amai-vscode-bridge-")
                    || name.starts_with("art-local.amai-vscode-bridge-"))
                {
                    continue;
                }
                if path.is_dir() {
                    fs::remove_dir_all(&path)
                        .with_context(|| format!("failed to remove {}", path.display()))?;
                } else {
                    fs::remove_file(&path)
                        .with_context(|| format!("failed to remove {}", path.display()))?;
                }
                removed_any = true;
            }
        }

        if registry_path.is_file() {
            let raw = fs::read_to_string(&registry_path)
                .with_context(|| format!("failed to read {}", registry_path.display()))?;
            if raw.trim().is_empty() {
                continue;
            }
            let mut entries: Vec<Value> = serde_json::from_str(&raw)
                .context("failed to parse VS Code extensions registry")?;
            let before_len = entries.len();
            entries.retain(|entry| {
                let Some(identifier) = entry.get("identifier") else {
                    return true;
                };
                let Some(id) = identifier.get("id").and_then(Value::as_str) else {
                    return true;
                };
                id != "amai.amai-vscode-bridge" && id != "art-local.amai-vscode-bridge"
            });
            if entries.len() != before_len {
                fs::write(
                    &registry_path,
                    serde_json::to_string_pretty(&entries)? + "\n",
                )
                .with_context(|| format!("failed to write {}", registry_path.display()))?;
                removed_any = true;
            }
        }
    }

    Ok(removed_any)
}

fn managed_clone_root() -> Result<PathBuf> {
    if let Some(explicit) = env::var_os("AMAI_GITHUB_CLONE_DIR") {
        return Ok(PathBuf::from(explicit));
    }
    let home = home_dir().ok_or_else(|| anyhow!("failed to resolve home directory"))?;
    Ok(home.join(".local/share/amai/repo"))
}

fn is_directory_empty(path: &Path) -> Result<bool> {
    Ok(fs::read_dir(path)
        .with_context(|| format!("failed to read {}", path.display()))?
        .next()
        .is_none())
}

async fn remove_tree_forcefully(path: &Path) -> Result<bool> {
    if !path.exists() {
        return Ok(false);
    }
    match fs::remove_dir_all(path) {
        Ok(_) => return Ok(true),
        Err(error) if error.kind() != io::ErrorKind::PermissionDenied => {
            return Err(error).with_context(|| format!("failed to remove {}", path.display()));
        }
        Err(_) => {}
    }

    if command_exists("podman").await {
        let status = Command::new("podman")
            .arg("unshare")
            .arg("rm")
            .arg("-rf")
            .arg(path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .await
            .with_context(|| {
                format!("failed to execute podman unshare rm for {}", path.display())
            })?;
        if status.success() {
            return Ok(true);
        }
    }

    fs::remove_dir_all(path).with_context(|| format!("failed to remove {}", path.display()))?;
    Ok(true)
}

async fn command_exists(command: &str) -> bool {
    Command::new("sh")
        .arg("-c")
        .arg(format!(
            "command -v {} >/dev/null 2>&1",
            shell_escape(command)
        ))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .await
        .map(|status| status.success())
        .unwrap_or(false)
}

fn command_exists_sync(command: &str) -> bool {
    std::process::Command::new("sh")
        .arg("-c")
        .arg(format!(
            "command -v {} >/dev/null 2>&1",
            shell_escape(command)
        ))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

fn shell_escape(input: &str) -> String {
    if input
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || b"._-/".contains(&byte))
    {
        input.to_string()
    } else {
        format!("'{}'", input.replace('\'', "'\"'\"'"))
    }
}

fn restore_memory_bridge(repo_root: &Path, state: Option<&InstallState>) -> Result<Option<String>> {
    #[cfg(not(unix))]
    {
        let _ = repo_root;
        let _ = state;
        return Ok(None);
    }
    #[cfg(unix)]
    {
        let Some(state) = state else {
            return Ok(None);
        };
        let Some(bridge_path) = state.memory_bridge_path.as_ref().map(PathBuf::from) else {
            return Ok(None);
        };
        let expected_target = compiled_binary_path(repo_root, "target/release", "memory");
        let current_target = match fs::read_link(&bridge_path) {
            Ok(target) => target,
            Err(_) => return Ok(None),
        };
        if current_target != expected_target {
            return Ok(None);
        }
        if let Some(backup) = state.memory_bridge_backup_path.as_ref().map(PathBuf::from)
            && backup.exists()
        {
            fs::remove_file(&bridge_path)
                .with_context(|| format!("failed to remove {}", bridge_path.display()))?;
            fs::rename(&backup, &bridge_path).with_context(|| {
                format!(
                    "failed to restore previous memory bridge {} -> {}",
                    backup.display(),
                    bridge_path.display()
                )
            })?;
            return Ok(Some("предыдущий memory bridge восстановлен".to_string()));
        }
        fs::remove_file(&bridge_path)
            .with_context(|| format!("failed to remove {}", bridge_path.display()))?;
        Ok(Some(
            "Amai memory bridge удалён без восстановления старого bridge".to_string(),
        ))
    }
}

fn compiled_binary_path(repo_root: &Path, directory: &str, stem: &str) -> PathBuf {
    let suffix = std::env::consts::EXE_SUFFIX;
    repo_root.join(directory).join(format!("{stem}{suffix}"))
}

fn discover_repo_root(explicit: Option<&Path>) -> Result<PathBuf> {
    config::discover_repo_root(explicit)
}

fn ensure_local_config_files(repo_root: &Path) -> Result<()> {
    let example = repo_root.join(".env.example");
    let env_path = repo_root.join(".env");
    let example_content = fs::read_to_string(&example)
        .with_context(|| format!("failed to read {}", example.display()))?;
    if !env_path.is_file() {
        fs::write(&env_path, &example_content)
            .with_context(|| format!("failed to create {}", env_path.display()))?;
        return Ok(());
    }

    let current_content = fs::read_to_string(&env_path)
        .with_context(|| format!("failed to read {}", env_path.display()))?;
    let existing_keys = env_keys(&current_content);
    let mut missing_lines = Vec::new();
    for line in example_content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || !trimmed.contains('=') {
            continue;
        }
        let key = trimmed
            .split_once('=')
            .map(|(key, _)| key.trim())
            .unwrap_or("");
        if !existing_keys.contains(key) {
            missing_lines.push(trimmed.to_string());
        }
    }

    if missing_lines.is_empty() {
        return Ok(());
    }

    let mut merged = current_content;
    if !merged.ends_with('\n') {
        merged.push('\n');
    }
    for line in missing_lines {
        merged.push_str(&line);
        merged.push('\n');
    }
    fs::write(&env_path, merged).with_context(|| format!("failed to update {}", env_path.display()))
}

fn env_keys(content: &str) -> BTreeSet<String> {
    content
        .lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') || !trimmed.contains('=') {
                return None;
            }
            let (key, _) = trimmed.split_once('=')?;
            Some(key.trim().to_string())
        })
        .collect()
}

async fn check_dependency(repo_root: &Path, program: &str, args: &[&str]) -> Result<PathBuf> {
    let resolved_program = resolve_program_path(repo_root, program).await?;
    let status = Command::new(&resolved_program)
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .await
        .with_context(|| format!("failed to start dependency check for {program}"))?;
    if !status.success() {
        bail!("{program} is required for onboarding but is not available");
    }
    Ok(resolved_program)
}

async fn resolve_program_path(repo_root: &Path, program: &str) -> Result<PathBuf> {
    let resolver_script = match program {
        "cargo" => Some(repo_root.join("scripts/resolve_cargo.sh")),
        "rustc" => Some(repo_root.join("scripts/resolve_rustc.sh")),
        _ => None,
    };
    let Some(resolver_script) = resolver_script else {
        return Ok(PathBuf::from(program));
    };

    let output = Command::new(&resolver_script)
        .current_dir(repo_root)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .with_context(|| format!("failed to run resolver for {program}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        if stderr.is_empty() {
            bail!("{program} is required for onboarding but is not available");
        }
        bail!("{stderr}");
    }
    let resolved = String::from_utf8(output.stdout)
        .with_context(|| format!("resolver for {program} returned non-utf8 output"))?;
    let trimmed = resolved.trim();
    if trimmed.is_empty() {
        bail!("{program} is required for onboarding but is not available");
    }
    Ok(PathBuf::from(trimmed))
}

fn command_in<const N: usize, S: AsRef<OsStr>>(
    repo_root: &Path,
    program: S,
    args: [&str; N],
) -> Command {
    let mut command = Command::new(program);
    command.current_dir(repo_root);
    command.args(args);
    command.stdout(Stdio::inherit());
    command.stderr(Stdio::inherit());
    command
}

fn script_command<const N: usize>(
    repo_root: &Path,
    relative_path: &str,
    args: [&str; N],
) -> Command {
    let mut command = Command::new(repo_root.join(relative_path));
    command.current_dir(repo_root);
    command.args(args);
    command.stdout(Stdio::inherit());
    command.stderr(Stdio::inherit());
    command
}

async fn run_command(label: &str, mut command: Command) -> Result<()> {
    let status = command
        .status()
        .await
        .with_context(|| format!("failed to execute {label}"))?;
    if !status.success() {
        return Err(anyhow!("{label} failed with status {status}"));
    }
    Ok(())
}

#[derive(Debug, Deserialize)]
struct ClientTargetsManifest {
    auto_detection: AutoDetectionConfig,
    clients: BTreeMap<String, ClientTarget>,
}

#[derive(Debug, Clone, Deserialize)]
struct AutoDetectionConfig {
    fallback_client: String,
}

#[derive(Debug, Clone, Deserialize)]
struct ClientTarget {
    display_name: String,
    default_output: String,
    install_scope: String,
    priority: i64,
    #[cfg(test)]
    #[serde(default)]
    tier: Option<u8>,
    detect_env_vars: Vec<String>,
    detect_workspace_markers: Vec<String>,
    detect_home_markers: Vec<String>,
    #[serde(default)]
    output_path_env_var: Option<String>,
    #[serde(default)]
    output_directory_env_var: Option<String>,
    #[serde(default)]
    fallback_directory: Option<String>,
    #[serde(default)]
    fallback_launcher: Option<String>,
    #[serde(default)]
    startup_instructions: Option<ClientStartupInstructions>,
}

impl ClientTarget {
    #[cfg(test)]
    fn tier_or_default(&self) -> u8 {
        self.tier.unwrap_or(2)
    }

    #[cfg(test)]
    fn auto_start_ready(&self) -> bool {
        self.startup_instructions
            .as_ref()
            .is_some_and(|startup| startup.mode != "manual_snippet_only")
    }
}

#[derive(Debug, Clone, Deserialize)]
struct ClientStartupInstructions {
    mode: String,
    default_output: String,
    install_scope: String,
    format: String,
}

#[derive(Debug, Clone)]
struct StartupInstructionsInstallSummary {
    status: String,
    output_path: PathBuf,
    install_scope: String,
    auto_start_ready: bool,
    reason: String,
}

#[derive(Debug, Clone)]
struct ClientRuntimeInstallSummary {
    status: String,
    output_path: PathBuf,
    install_scope: String,
    reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct HermesRuntimeArtifact {
    profile_name: String,
    profile_dir: String,
    previous_active_profile: String,
}

#[derive(Debug, Clone)]
struct HermesProfileInstallSummary {
    profile_name: String,
    profile_dir: PathBuf,
    #[allow(dead_code)]
    runtime_artifact_path: PathBuf,
}

#[derive(Debug, Clone)]
struct StartupContractInstallSummary {
    status: String,
    output_path: PathBuf,
    install_scope: String,
    reason: String,
    sha256: String,
}

#[derive(Debug, Clone)]
struct AgentPreflightInstallSummary {
    status: String,
    contract_output_path: PathBuf,
    agent_output_path: PathBuf,
    state_output_path: PathBuf,
    install_scope: String,
    reason: String,
    sha256: String,
    refresh_shell_command: String,
}

#[derive(Debug, Clone)]
struct ClientResolution {
    client_key: String,
    target: ClientTarget,
    auto_selected: bool,
    reason: String,
    other_detected_clients: Vec<String>,
}

fn load_client_targets_manifest(repo_root: &Path) -> Result<ClientTargetsManifest> {
    let manifest_path = repo_root.join("config/client_targets.toml");
    let content = fs::read_to_string(&manifest_path)
        .with_context(|| format!("failed to read {}", manifest_path.display()))?;
    toml::from_str(&content).context("failed to parse config/client_targets.toml")
}

#[cfg(test)]
fn resolve_client_target(
    repo_root: &Path,
    requested_client: &str,
    allow_interactive_choice: bool,
) -> Result<ClientResolution> {
    resolve_client_target_with_roots(
        repo_root,
        repo_root,
        requested_client,
        allow_interactive_choice,
    )
}

fn resolve_client_target_with_roots(
    manifest_root: &Path,
    detection_root: &Path,
    requested_client: &str,
    allow_interactive_choice: bool,
) -> Result<ClientResolution> {
    let manifest = load_client_targets_manifest(manifest_root)?;
    let requested_key = requested_client.trim().to_ascii_lowercase();
    if requested_key != "auto" {
        let target = manifest
            .clients
            .get(&requested_key)
            .cloned()
            .ok_or_else(|| {
                anyhow!(
                    "unsupported onboarding client target: {requested_key}; register it in config/client_targets.toml"
                )
            })?;
        return Ok(ClientResolution {
            client_key: requested_key,
            target,
            auto_selected: false,
            reason: "explicit_client".to_string(),
            other_detected_clients: Vec::new(),
        });
    }

    let home = dirs::home_dir().ok_or_else(|| anyhow!("failed to resolve user home directory"))?;
    let mut detected = Vec::new();
    for (client_key, target) in &manifest.clients {
        if let Some(score) = detection_score(detection_root, &home, target) {
            let reason = detection_reason(detection_root, &home, target)
                .unwrap_or_else(|| "auto_detected".to_string());
            detected.push((client_key.clone(), target.clone(), score, reason));
        }
    }

    detected.sort_by(|left, right| right.2.cmp(&left.2).then_with(|| left.0.cmp(&right.0)));

    if !detected.is_empty() {
        let selected = if allow_interactive_choice && detected.len() > 1 {
            choose_detected_client(&detected)?
        } else {
            0
        };
        let other_detected_clients = detected
            .iter()
            .enumerate()
            .filter(|(index, _)| *index != selected)
            .map(|(_, (_, target, _, _))| target.display_name.clone())
            .collect::<Vec<_>>();
        let (client_key, target, _, reason) = detected.remove(selected);
        return Ok(ClientResolution {
            client_key,
            target,
            auto_selected: true,
            reason,
            other_detected_clients,
        });
    }

    let fallback_key = manifest
        .auto_detection
        .fallback_client
        .trim()
        .to_ascii_lowercase();
    let target = manifest.clients.get(&fallback_key).cloned().ok_or_else(|| {
        anyhow!(
            "fallback onboarding client target is missing from config/client_targets.toml: {fallback_key}"
        )
    })?;
    Ok(ClientResolution {
        client_key: fallback_key,
        target,
        auto_selected: true,
        reason: "fallback_client".to_string(),
        other_detected_clients: Vec::new(),
    })
}

fn choose_detected_client(detected: &[(String, ClientTarget, i64, String)]) -> Result<usize> {
    println!();
    println!("Обнаружено несколько подходящих клиентов:");
    for (index, (_, target, _, reason)) in detected.iter().enumerate() {
        println!(
            "{}. {} ({})",
            index + 1,
            target.display_name,
            human_client_reason(reason)
        );
    }
    println!();
    print!(
        "Введите номер клиента, который нужно настроить сейчас. Нажмите Enter, чтобы взять рекомендуемый вариант 1: "
    );
    io::stdout().flush().context("failed to flush stdout")?;

    let mut answer = String::new();
    let bytes_read = io::stdin()
        .read_line(&mut answer)
        .context("failed to read client selection input")?;
    if bytes_read == 0 {
        return Ok(0);
    }
    let trimmed = answer.trim();
    if trimmed.is_empty() {
        return Ok(0);
    }
    let index = trimmed
        .parse::<usize>()
        .context("client selection must be a number")?;
    if index == 0 || index > detected.len() {
        bail!("client selection is out of range");
    }
    Ok(index - 1)
}

fn interactive_prompt_allowed() -> bool {
    env::var("AMAI_FORCE_INTERACTIVE_PROMPT").unwrap_or_default() == "1"
        || (io::stdin().is_terminal() && io::stdout().is_terminal())
}

#[cfg(test)]
pub(crate) fn describe_client_surface(
    repo_root: &Path,
    requested_client: Option<&str>,
) -> Result<Value> {
    let resolution = resolve_client_target(repo_root, requested_client.unwrap_or("auto"), false)?;
    let config_output_path = resolve_output_path(repo_root, &resolution.target, None)?;
    let startup = resolution.target.startup_instructions.as_ref();
    let home = dirs::home_dir().ok_or_else(|| anyhow!("failed to resolve user home directory"))?;
    let startup_instruction_path =
        startup.map(|startup| expand_target_template(&startup.default_output, repo_root, &home));
    let openclaw_agent_id =
        (resolution.client_key == "openclaw").then(|| openclaw_agent_id(repo_root));
    let openclaw_agent_workspace = openclaw_agent_id
        .as_ref()
        .map(|_| repo_root.join(".openclaw").display().to_string());
    let reconnect_shell_command = format!(
        "./scripts/reconnect_local.sh --client {}",
        resolution.client_key
    );
    let reconnect_bootstrap_command = format!(
        "./scripts/amai_exec.sh bootstrap reconnect --client {} --yes",
        resolution.client_key
    );
    let delivery_surface_assist_summary = if resolution.client_key == "generic" {
        let system_prompt_path = generic_system_prompt_path(repo_root).display().to_string();
        format!(
            "Для front-door новой чистой рабочей поверхности вставь содержимое {} в system prompt клиента.",
            system_prompt_path
        )
    } else {
        format!(
            "Для front-door новой чистой рабочей поверхности используй {} или {}.",
            reconnect_shell_command, reconnect_bootstrap_command
        )
    };
    let system_prompt_path: Option<String> = (resolution.client_key == "generic")
        .then(|| generic_system_prompt_path(repo_root).display().to_string());
    Ok(json!({
        "client_key": resolution.client_key,
        "display_name": resolution.target.display_name,
        "tier": resolution.target.tier_or_default(),
        "auto_start_ready": resolution.target.auto_start_ready(),
        "auto_selected": resolution.auto_selected,
        "selection_reason": resolution.reason,
        "other_detected_clients": resolution.other_detected_clients,
        "config_output_path": config_output_path.display().to_string(),
        "config_install_scope": resolution.target.install_scope,
        "config_install_scope_label": install_scope_status(&resolution.target.install_scope),
        "startup_instruction_mode": startup.map(|item| item.mode.clone()),
        "startup_instruction_format": startup.map(|item| item.format.clone()),
        "startup_instruction_install_scope": startup.map(|item| item.install_scope.clone()),
        "startup_instruction_install_scope_label": startup.map(|item| install_scope_status(&item.install_scope)),
        "startup_instruction_path": startup_instruction_path.map(|path| path.display().to_string()),
        "system_prompt_path": system_prompt_path,
        "client_runtime_agent_id": openclaw_agent_id,
        "client_runtime_workspace_path": openclaw_agent_workspace,
        "reconnect_shell_command": reconnect_shell_command,
        "reconnect_bootstrap_command": reconnect_bootstrap_command,
        "fresh_chat_assist_summary": delivery_surface_assist_summary,
        "delivery_surface_assist_summary": delivery_surface_assist_summary,
    }))
}

fn resolve_output_path(
    repo_root: &Path,
    target: &ClientTarget,
    explicit: Option<&PathBuf>,
) -> Result<PathBuf> {
    if let Some(path) = explicit {
        let resolved = if path.is_absolute() {
            path.clone()
        } else {
            repo_root.join(path)
        };
        return Ok(resolved);
    }

    let home = dirs::home_dir().ok_or_else(|| anyhow!("failed to resolve user home directory"))?;
    if let Some(env_key) = target.output_path_env_var.as_deref()
        && let Some(value) = env::var_os(env_key).filter(|value| !value.is_empty())
    {
        let path = PathBuf::from(value);
        if !path.is_absolute() {
            bail!("client config path override {env_key} must be an absolute path");
        }
        return Ok(path);
    }
    if let Some(env_key) = target.output_directory_env_var.as_deref()
        && let Some(value) = env::var_os(env_key).filter(|value| !value.is_empty())
    {
        let directory = PathBuf::from(value);
        if !directory.is_absolute() {
            bail!("client config directory override {env_key} must be an absolute path");
        }
        if directory.exists() && !directory.is_dir() {
            bail!(
                "client config directory override {env_key} is not a directory: {}",
                directory.display()
            );
        }
        return Ok(directory.join("config.toml"));
    }
    if let Some(fallback) = target.fallback_directory.as_deref() {
        let fallback = expand_target_template(fallback, repo_root, &home);
        let launcher = target
            .fallback_launcher
            .as_deref()
            .map(Path::new)
            .filter(|path| path.is_absolute());
        let snap_current = fallback.join("current");
        if snap_current.is_symlink()
            && snap_current.is_dir()
            && launcher.is_some_and(is_executable_file)
        {
            return Ok(snap_current.join("config.toml"));
        }
    }
    Ok(expand_target_template(
        &target.default_output,
        repo_root,
        &home,
    ))
}

fn is_executable_file(path: &Path) -> bool {
    let Ok(metadata) = fs::metadata(path) else {
        return false;
    };
    if !metadata.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        return metadata.permissions().mode() & 0o111 != 0;
    }
    #[cfg(not(unix))]
    {
        true
    }
}

fn expand_target_template(template: &str, repo_root: &Path, home: &Path) -> PathBuf {
    PathBuf::from(
        template
            .replace("${repo_root}", &repo_root.display().to_string())
            .replace("${home}", &home.display().to_string()),
    )
}

const STARTUP_INSTRUCTIONS_MARKER: &str = "<!-- AMAI MANAGED STARTUP INSTRUCTIONS v2 -->";
const STARTUP_INSTRUCTIONS_END_MARKER: &str = "<!-- /AMAI MANAGED STARTUP INSTRUCTIONS v2 -->";
const LEGACY_STARTUP_INSTRUCTIONS_MARKER: &str = "<!-- AMAI MANAGED STARTUP INSTRUCTIONS v1 -->";
const LEGACY_STARTUP_INSTRUCTIONS_END_MARKER: &str =
    "<!-- /AMAI MANAGED STARTUP INSTRUCTIONS v1 -->";

const STARTUP_INSTRUCTIONS_MARKER_GENERATIONS: [(&str, &str); 2] = [
    (STARTUP_INSTRUCTIONS_MARKER, STARTUP_INSTRUCTIONS_END_MARKER),
    (
        LEGACY_STARTUP_INSTRUCTIONS_MARKER,
        LEGACY_STARTUP_INSTRUCTIONS_END_MARKER,
    ),
];

fn startup_contract_artifact_path(repo_root: &Path) -> PathBuf {
    repo_root.join(".amai/onboarding/project-chat-startup-contract.json")
}

fn startup_agent_contract_artifact_path(repo_root: &Path) -> PathBuf {
    repo_root.join(".amai/onboarding/project-chat-startup-agent-contract.json")
}

fn agent_preflight_contract_artifact_path(repo_root: &Path) -> PathBuf {
    repo_root.join(".amai/onboarding/project-agent-preflight-contract.json")
}

fn agent_preflight_agent_contract_artifact_path(repo_root: &Path) -> PathBuf {
    repo_root.join(".amai/onboarding/project-agent-preflight-agent-contract.json")
}

fn agent_preflight_state_artifact_path(repo_root: &Path) -> PathBuf {
    repo_root.join(".amai/onboarding/project-agent-preflight-state.json")
}

fn generic_system_prompt_path(repo_root: &Path) -> PathBuf {
    repo_root.join("tmp/onboarding/generic-amai-system-prompt.txt")
}

fn render_generic_system_prompt_body() -> String {
    "Amai continuity rule: before each substantive reply, call the MCP tool amai_continuity_startup for the current project and namespace continuity. Omit project/repo_root to let Amai auto-detect the project from cwd; if the project is unbound, ambiguous, or the call fails closed, stop and ask instead of guessing. After any successful MCP startup, read the runtime artifact `.amai/continuity/project-chat-startup-state.json`. If you detect stale or inconsistent data, reconcile once via the local CLI: `./scripts/continuity_startup.sh --repo-root <project-repo-root> --namespace continuity --json`, then continue only from the fresh local payload. The reconnect helper `./scripts/reconnect_local.sh --client generic` remains only a diagnostic fallback for repeated transport/runtime failure.".to_string()
}

fn contains_managed_startup_marker(content: &str) -> Result<bool> {
    Ok(!managed_startup_blocks(content)?.is_empty())
}

fn managed_startup_block_bounds(content: &str) -> Result<Option<(usize, usize)>> {
    let mut found_bounds = None;
    for (start_marker, end_marker) in STARTUP_INSTRUCTIONS_MARKER_GENERATIONS {
        let start = content.find(start_marker);
        let end = content.find(end_marker);
        match (start, end) {
            (None, None) => {}
            (Some(_), None) | (None, Some(_)) => {
                return Err(anyhow!(
                    "managed startup block is malformed: expected both start and end markers"
                ));
            }
            (Some(start_index), Some(end_index)) => {
                if end_index < start_index {
                    return Err(anyhow!(
                        "managed startup block is malformed: end marker precedes start marker"
                    ));
                }
                if found_bounds.is_some() {
                    return Err(anyhow!(
                        "managed startup block is malformed: multiple marker generations found"
                    ));
                }
                found_bounds = Some((start_index, end_index + end_marker.len()));
            }
        }
    }
    Ok(found_bounds)
}

#[cfg(test)]
fn merge_managed_startup_block(existing: &str, block: &str) -> Result<String> {
    let block = block.trim();
    if block.is_empty() {
        bail!("managed startup block must not be empty");
    }
    if let Some((start, end)) = managed_startup_block_bounds(existing)? {
        let prefix = existing[..start].trim_end();
        let suffix = existing[end..].trim_start();
        return Ok(match (prefix.is_empty(), suffix.is_empty()) {
            (true, true) => format!("{block}\n"),
            (false, true) => format!("{prefix}\n\n{block}\n"),
            (true, false) => format!("{block}\n\n{suffix}\n"),
            (false, false) => format!("{prefix}\n\n{block}\n\n{suffix}\n"),
        });
    }
    if existing.trim().is_empty() {
        Ok(format!("{block}\n"))
    } else {
        Ok(format!("{}\n\n{block}\n", existing.trim_end()))
    }
}

#[cfg(test)]
fn strip_managed_startup_block(existing: &str) -> Result<Option<String>> {
    let Some((start, end)) = managed_startup_block_bounds(existing)? else {
        return Ok(None);
    };
    let prefix = existing[..start].trim_end();
    let suffix = existing[end..].trim_start();
    let stripped = match (prefix.is_empty(), suffix.is_empty()) {
        (true, true) => String::new(),
        (false, true) => format!("{prefix}\n"),
        (true, false) => format!("{suffix}\n"),
        (false, false) => format!("{prefix}\n\n{suffix}\n"),
    };
    Ok(Some(stripped))
}

const CLIENT_STARTUP_MARKER_PREFIX: &str =
    "<!-- AMAI MANAGED STARTUP INSTRUCTIONS v3 client=";
const CLIENT_STARTUP_END_MARKER_PREFIX: &str =
    "<!-- /AMAI MANAGED STARTUP INSTRUCTIONS v3 client=";
// Read compatibility for early v3 blocks whose end marker did not carry the client key.
const CLIENT_STARTUP_END_MARKER: &str = "<!-- /AMAI MANAGED STARTUP INSTRUCTIONS v3 -->";

#[derive(Debug, Clone, PartialEq, Eq)]
struct ClientManagedStartupBlock {
    client_key: Option<String>,
    generation: u8,
    start: usize,
    end: usize,
}

fn normalize_legacy_client_startup_end_marker(block_text: &str, client_key: &str) -> String {
    block_text.replace(
        CLIENT_STARTUP_END_MARKER,
        &format!("{CLIENT_STARTUP_END_MARKER_PREFIX}{client_key} -->"),
    )
}

fn client_managed_startup_block_matches(
    existing_block: &str,
    expected_block: &str,
    client_key: &str,
) -> bool {
    let normalize_line_endings = |content: &str| content.replace("\r\n", "\n");
    let existing_block = normalize_line_endings(existing_block);
    let expected_block = normalize_line_endings(expected_block);
    let existing_block = existing_block.trim();
    existing_block == expected_block.trim()
        || normalize_line_endings(&normalize_legacy_client_startup_end_marker(
            existing_block,
            client_key,
        ))
        .trim()
            == expected_block.trim()
}

fn managed_startup_blocks(content: &str) -> Result<Vec<ClientManagedStartupBlock>> {
    let mut blocks = Vec::new();
    let mut open: Option<(u8, Option<String>, usize)> = None;
    let mut offset = 0usize;

    for line in content.split_inclusive('\n') {
        let without_lf = line.strip_suffix('\n').unwrap_or(line);
        let marker_line = without_lf.strip_suffix('\r').unwrap_or(without_lf);
        let marker = marker_line.trim();

        let start_marker = if marker == STARTUP_INSTRUCTIONS_MARKER {
            Some((2u8, None))
        } else if marker == LEGACY_STARTUP_INSTRUCTIONS_MARKER {
            Some((1u8, None))
        } else if let Some(rest) = marker.strip_prefix(CLIENT_STARTUP_MARKER_PREFIX) {
            let Some(client_key) = rest.strip_suffix(" -->") else {
                bail!("malformed client-keyed startup marker; preserve file and reconcile manually");
            };
            if client_key.is_empty()
                || !client_key
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
            {
                bail!("invalid client key in startup marker; preserve file and reconcile manually");
            }
            Some((3u8, Some(client_key.to_string())))
        } else {
            None
        };

        let end_marker = if marker == STARTUP_INSTRUCTIONS_END_MARKER {
            Some((2u8, None))
        } else if marker == LEGACY_STARTUP_INSTRUCTIONS_END_MARKER {
            Some((1u8, None))
        } else if marker == CLIENT_STARTUP_END_MARKER {
            Some((3u8, None))
        } else if let Some(rest) = marker.strip_prefix(CLIENT_STARTUP_END_MARKER_PREFIX) {
            let Some(client_key) = rest.strip_suffix(" -->") else {
                bail!("malformed client-keyed startup end marker; preserve file and reconcile manually");
            };
            if client_key.is_empty()
                || !client_key
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
            {
                bail!("invalid client key in startup end marker; preserve file and reconcile manually");
            }
            Some((3u8, Some(client_key.to_string())))
        } else {
            None
        };

        if start_marker.is_none()
            && end_marker.is_none()
            && (marker.contains("AMAI MANAGED STARTUP INSTRUCTIONS v1")
                || marker.contains("AMAI MANAGED STARTUP INSTRUCTIONS v2")
                || marker.contains("AMAI MANAGED STARTUP INSTRUCTIONS v3"))
        {
            bail!("malformed startup ownership marker; preserve file and reconcile manually");
        }

        if let Some((generation, client_key)) = start_marker {
            if open.is_some() {
                bail!("nested or overlapping startup blocks; preserve file and reconcile manually");
            }
            open = Some((generation, client_key, offset));
        } else if let Some((generation, end_client_key)) = end_marker {
            let Some((open_generation, client_key, start)) = open.take() else {
                bail!("startup end marker has no matching start marker; preserve file and reconcile manually");
            };
            if open_generation != generation
                || end_client_key
                    .as_deref()
                    .is_some_and(|end_key| Some(end_key) != client_key.as_deref())
            {
                bail!("startup marker generations do not match; preserve file and reconcile manually");
            }
            blocks.push(ClientManagedStartupBlock {
                client_key,
                generation,
                start,
                // Exclude both bytes of CRLF (or the LF byte) from the managed span.
                // The line ending belongs to the surrounding document so a splice can
                // preserve CRLF exactly and still preserve no-final-newline files.
                end: offset + marker_line.len(),
            });
        }

        offset += line.len();
    }

    if open.is_some() {
        bail!("managed startup block is malformed: expected both start and end markers");
    }

    let legacy_count = blocks.iter().filter(|block| block.generation < 3).count();
    if legacy_count > 1 {
        bail!("multiple legacy startup blocks are ambiguous; preserve file and reconcile manually");
    }
    let mut seen_clients = std::collections::HashSet::new();
    for block in blocks.iter().filter(|block| block.generation == 3) {
        let client_key = block.client_key.as_deref().unwrap_or_default();
        if !seen_clients.insert(client_key) {
            bail!("duplicate client-keyed startup block for {client_key}; preserve file and reconcile manually");
        }
    }
    Ok(blocks)
}

fn normalize_legacy_startup_markers(block: &str) -> String {
    block
        .replace(LEGACY_STARTUP_INSTRUCTIONS_MARKER, STARTUP_INSTRUCTIONS_MARKER)
        .replace(
            LEGACY_STARTUP_INSTRUCTIONS_END_MARKER,
            STARTUP_INSTRUCTIONS_END_MARKER,
        )
}

const STARTUP_CONTRACT_SHA_PIN_PREFIX: &str = "startup_contract_sha256 = \"";
// Exact tail retained in the previously materialized Codex block but removed from
// the canonical startup renderer. This is a narrowly versioned legacy difference,
// not a general allowance for edited instructions.
const LEGACY_CODEX_REMOVED_COMPACT_CHAT_ADVISORY_TAIL: &str =
    " Huge-chat rebase via removed `компакт_чат` command is no longer supported; follow `startup_next_action` from the current continuity runtime state for rotate/restore guidance and materialize a proper `continuity_handoff` when switching worklines.";
const LEGACY_CODEX_REMOVED_COMPACT_CHAT_ADVISORY_ANCHOR: &str =
    "Пример exact chat-команды: `экономия_50%`.";

fn normalize_known_legacy_startup_body_drift(block: &str, client_key: &str) -> String {
    if client_key != "codex" {
        return block.to_string();
    }
    let legacy_sequence = format!(
        "{LEGACY_CODEX_REMOVED_COMPACT_CHAT_ADVISORY_ANCHOR}{LEGACY_CODEX_REMOVED_COMPACT_CHAT_ADVISORY_TAIL}"
    );
    if block.matches(&legacy_sequence).count() != 1
        || block
            .matches(LEGACY_CODEX_REMOVED_COMPACT_CHAT_ADVISORY_TAIL)
            .count()
            != 1
    {
        return block.to_string();
    }
    block.replacen(
        &legacy_sequence,
        LEGACY_CODEX_REMOVED_COMPACT_CHAT_ADVISORY_ANCHOR,
        1,
    )
}

fn startup_contract_sha_pin(block: &str) -> Option<&str> {
    if block.matches(STARTUP_CONTRACT_SHA_PIN_PREFIX).count() != 1 {
        return None;
    }
    let value = block.split_once(STARTUP_CONTRACT_SHA_PIN_PREFIX)?.1;
    let hash = value.split_once('\"')?.0;
    (hash.len() == 64
        && hash
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)))
    .then_some(hash)
}

fn normalize_startup_contract_sha_pin(block: &str) -> Option<String> {
    let hash = startup_contract_sha_pin(block)?;
    let needle = format!("{STARTUP_CONTRACT_SHA_PIN_PREFIX}{hash}\"");
    (block.matches(&needle).count() == 1).then(|| {
        block.replacen(
            &needle,
            &format!("{STARTUP_CONTRACT_SHA_PIN_PREFIX}<verified-contract-sha>\""),
            1,
        )
    })
}

fn render_client_managed_append_block(
    workspace_root: &Path,
    helper_repo_root: &Path,
    client_resolution: &ClientResolution,
) -> Result<String> {
    let startup = client_resolution.target.startup_instructions.as_ref()
        .ok_or_else(|| anyhow!("client has no startup-instruction target"))?;
    if startup.mode != "managed_append_block" {
        bail!("client {} does not use managed_append_block", client_resolution.client_key);
    }
    let rendered = render_startup_instructions(
        workspace_root,
        helper_repo_root,
        &client_resolution.target.display_name,
        &client_resolution.client_key,
        &startup.format,
    )?;
    if rendered.matches(STARTUP_INSTRUCTIONS_MARKER).count() != 1
        || rendered.matches(STARTUP_INSTRUCTIONS_END_MARKER).count() != 1
    {
        bail!("startup renderer returned ambiguous legacy markers for {}", client_resolution.client_key);
    }
    Ok(rendered
        .replacen(
            STARTUP_INSTRUCTIONS_MARKER,
            &format!("{CLIENT_STARTUP_MARKER_PREFIX}{} -->", client_resolution.client_key),
            1,
        )
        .replacen(
            STARTUP_INSTRUCTIONS_END_MARKER,
            &format!("{CLIENT_STARTUP_END_MARKER_PREFIX}{} -->", client_resolution.client_key),
            1,
        ))
}

fn legacy_startup_block_owner(
    block_text: &str,
    workspace_root: &Path,
    helper_repo_root: &Path,
    output_path: &Path,
) -> Result<String> {
    let normalized = normalize_legacy_startup_markers(block_text).replace("\r\n", "\n");
    let manifest = load_client_targets_manifest(helper_repo_root)?;
    let home = dirs::home_dir().ok_or_else(|| anyhow!("failed to resolve user home directory"))?;
    let mut matches = Vec::new();

    for (client_key, target) in &manifest.clients {
        let Some(startup) = target.startup_instructions.as_ref() else { continue };
        if startup.mode != "managed_append_block" {
            continue;
        }
        let candidate_path = expand_target_template(&startup.default_output, workspace_root, &home);
        if candidate_path != output_path {
            continue;
        }
        let candidate = render_startup_instructions(
            workspace_root,
            helper_repo_root,
            &target.display_name,
            client_key,
            &startup.format,
        )?;
        let candidate = candidate.replace("\r\n", "\n");
        let candidate_block = candidate.trim_end_matches(|character| {
            character == '\r' || character == '\n'
        });
        if candidate_block == normalized {
            matches.push(client_key.clone());
            continue;
        }

        // A legacy block may differ from the current renderer only because its pinned
        // contract hash was generated before a source-contract metadata change. Do not
        // compare the old pin with the materialized workspace artifact here: onboarding
        // refreshes that artifact before this function is called a second time. Instead,
        // permit only the single SHA value to differ; all other bytes must match exactly.
        // Only the SHA-drift fallback may normalize the one known legacy Codex tail.
        // This guarantees an exact legacy tail is accepted only when the pin really is
        // stale, not merely because the obsolete sentence happens to be present.
        let normalized_for_candidate =
            normalize_known_legacy_startup_body_drift(&normalized, client_key);
        let Some(existing_pin) = startup_contract_sha_pin(&normalized_for_candidate) else {
            continue;
        };
        let Some(candidate_pin) = startup_contract_sha_pin(candidate_block) else {
            continue;
        };
        if existing_pin == candidate_pin
            || normalize_startup_contract_sha_pin(&normalized_for_candidate)
                != normalize_startup_contract_sha_pin(candidate_block)
        {
            continue;
        }
        matches.push(client_key.clone());
    }

    if matches.len() != 1 {
        bail!(
            "legacy startup block ownership is not uniquely provable in {}; preserve file and reconcile manually",
            output_path.display()
        );
    }
    Ok(matches.remove(0))
}

fn validate_client_managed_append_content(
    content: &str,
    workspace_root: &Path,
    helper_repo_root: &Path,
    output_path: &Path,
) -> Result<Vec<ClientManagedStartupBlock>> {
    let blocks = managed_startup_blocks(content)?;
    let manifest = load_client_targets_manifest(helper_repo_root)?;
    let home = dirs::home_dir().ok_or_else(|| anyhow!("failed to resolve user home directory"))?;

    for block in &blocks {
        let block_text = &content[block.start..block.end];
        if block.generation < 3 {
            let owner = legacy_startup_block_owner(
                block_text,
                workspace_root,
                helper_repo_root,
                output_path,
            )?;
            if owner.is_empty() {
                bail!("legacy startup block has no client owner");
            }
            if blocks.iter().any(|candidate| {
                candidate.generation == 3
                    && candidate.client_key.as_deref() == Some(owner.as_str())
            }) {
                bail!(
                    "ambiguous startup rules: client {owner} has both a legacy and client-keyed Amai block; preserve file and reconcile manually"
                );
            }
            continue;
        }

        let owner_key = block.client_key.as_deref().unwrap_or_default();
        let owner = manifest.clients.get(owner_key).ok_or_else(|| {
            anyhow!("startup block references unknown client {owner_key}; preserve file and reconcile manually")
        })?;
        let Some(startup) = owner.startup_instructions.as_ref() else {
            bail!("startup block owner {owner_key} has no startup-instruction target");
        };
        if startup.mode != "managed_append_block"
            || expand_target_template(&startup.default_output, workspace_root, &home) != output_path
        {
            bail!("startup block for {owner_key} is bound to a different target path; preserve file and reconcile manually");
        }
        let expected = render_startup_instructions(
            workspace_root,
            helper_repo_root,
            &owner.display_name,
            owner_key,
            &startup.format,
        )?;
        let expected = expected
            .replacen(
                STARTUP_INSTRUCTIONS_MARKER,
                &format!("{CLIENT_STARTUP_MARKER_PREFIX}{owner_key} -->"),
                1,
            )
            .replacen(
                STARTUP_INSTRUCTIONS_END_MARKER,
                &format!("{CLIENT_STARTUP_END_MARKER_PREFIX}{owner_key} -->"),
                1,
            );
        if !client_managed_startup_block_matches(block_text, &expected, owner_key) {
            bail!("managed startup block for {owner_key} was edited after installation; preserve file and reconcile manually");
        }
    }
    Ok(blocks)
}

fn preflight_startup_instructions(
    workspace_root: &Path,
    helper_repo_root: &Path,
    client_resolution: &ClientResolution,
) -> Result<()> {
    let Some(startup) = client_resolution.target.startup_instructions.as_ref() else {
        return Ok(());
    };
    if startup.mode != "managed_append_block" {
        return Ok(());
    }
    let home = dirs::home_dir().ok_or_else(|| anyhow!("failed to resolve user home directory"))?;
    let output_path = expand_target_template(&startup.default_output, workspace_root, &home);
    if output_path.is_symlink() {
        bail!("refusing symlink startup rules file {}; preserve it and reconcile manually", output_path.display());
    }
    let existing = if output_path.is_file() {
        fs::read_to_string(&output_path)
            .with_context(|| format!("failed to read {}", output_path.display()))?
    } else {
        String::new()
    };
    validate_client_managed_append_content(&existing, workspace_root, helper_repo_root, &output_path)?;
    Ok(())
}

fn splice_managed_startup_block(
    content: &str,
    start: usize,
    end: usize,
    replacement: Option<&str>,
) -> String {
    let mut result = String::with_capacity(content.len() + replacement.map_or(0, str::len));
    result.push_str(&content[..start]);
    if let Some(replacement) = replacement {
        result.push_str(replacement.trim_end_matches(|character| {
            character == '\r' || character == '\n'
        }));
    }
    result.push_str(&content[end..]);
    result
}

fn append_managed_startup_block(content: &str, block: &str) -> String {
    if content.is_empty() {
        return format!("{}\n", block.trim_end_matches('\n'));
    }
    let mut result = content.to_string();
    if !result.ends_with('\n') {
        result.push('\n');
    }
    if !result.ends_with("\n\n") {
        result.push('\n');
    }
    result.push_str(block.trim_end_matches('\n'));
    result.push('\n');
    result
}

fn install_startup_instructions(
    workspace_root: &Path,
    helper_repo_root: &Path,
    client_resolution: &ClientResolution,
) -> Result<Option<StartupInstructionsInstallSummary>> {
    let Some(startup) = &client_resolution.target.startup_instructions else {
        return Ok(None);
    };
    let home = dirs::home_dir().ok_or_else(|| anyhow!("failed to resolve user home directory"))?;
    let output_path = expand_target_template(&startup.default_output, workspace_root, &home);
    let content = render_startup_instructions(
        workspace_root,
        helper_repo_root,
        &client_resolution.target.display_name,
        &client_resolution.client_key,
        &startup.format,
    )?;

    match startup.mode.as_str() {
        "managed_workspace_file" => {
            if output_path.is_symlink() {
                bail!(
                    "refusing symlink managed startup file {}; preserve it and reconcile manually",
                    output_path.display()
                );
            }
            if output_path.is_file() {
                let existing = fs::read_to_string(&output_path)
                    .with_context(|| format!("failed to read {}", output_path.display()))?;
                if existing.trim() != content.trim() {
                    if contains_managed_startup_marker(&existing)? {
                        let (start, end) =
                            managed_startup_block_bounds(&existing)?.ok_or_else(|| {
                                anyhow!(
                                    "managed startup marker disappeared in {}",
                                    output_path.display()
                                )
                            })?;
                        if !existing[..start].trim().is_empty()
                            || !existing[end..].trim().is_empty()
                        {
                            bail!(
                                "managed workspace file {} contains user content outside the managed block; preserve it and reconcile manually",
                                output_path.display()
                            );
                        }
                        if !existing.contains(LEGACY_STARTUP_INSTRUCTIONS_MARKER) {
                            bail!(
                                "managed workspace file {} was edited after installation; preserve it and reconcile manually",
                                output_path.display()
                            );
                        }
                    } else {
                        let fallback = workspace_root.join("tmp/onboarding").join(format!(
                            "{}-amai-startup-manual.md",
                            client_resolution.client_key
                        ));
                        atomic_replace_file_scoped(
                            &fallback,
                            content.as_bytes(),
                            0o644,
                            Some(workspace_root),
                        )?;
                        return Ok(Some(StartupInstructionsInstallSummary {
                            status: "managed_target_conflict_manual_snippet_generated".to_string(),
                            output_path: fallback,
                            install_scope: "manual_generated".to_string(),
                            auto_start_ready: false,
                            reason: format!(
                                "existing unmanaged startup instruction file left in place: {}",
                                output_path.display()
                            ),
                        }));
                    }
                }
            }
            atomic_replace_file_scoped(
                &output_path,
                content.as_bytes(),
                0o644,
                Some(workspace_root),
            )?;
            Ok(Some(StartupInstructionsInstallSummary {
                status: "managed_workspace_instruction_installed".to_string(),
                output_path,
                install_scope: startup.install_scope.clone(),
                auto_start_ready: true,
                reason: "client-native startup instructions are now installed alongside MCP config"
                    .to_string(),
            }))
        }
        "managed_append_block" => {
            if output_path.is_symlink() {
                bail!(
                    "refusing symlink startup rules file {}; preserve it and reconcile manually",
                    output_path.display()
                );
            }
            let existing = if output_path.is_file() {
                fs::read_to_string(&output_path)
                    .with_context(|| format!("failed to read {}", output_path.display()))?
            } else {
                String::new()
            };
            let blocks = validate_client_managed_append_content(
                &existing,
                workspace_root,
                helper_repo_root,
                &output_path,
            )?;
            let client_block = render_client_managed_append_block(
                workspace_root,
                helper_repo_root,
                client_resolution,
            )?;

            // Migrate a single provably-owned legacy block before installing/updating the
            // requested client. This refreshes every old contract-SHA pin in the shared
            // AGENTS.md before the workspace contract artifact is regenerated later in
            // the connect transaction. Offsets are from `existing`, so replacements run
            // in reverse order (the parser currently rejects multiple legacy blocks).
            let mut merged = existing.clone();
            for block in blocks.iter().filter(|block| block.generation < 3).rev() {
                let owner = legacy_startup_block_owner(
                    &existing[block.start..block.end],
                    workspace_root,
                    helper_repo_root,
                    &output_path,
                )?;
                let owner_resolution = resolve_client_target_with_roots(
                    helper_repo_root,
                    workspace_root,
                    &owner,
                    false,
                )?;
                let owner_block = render_client_managed_append_block(
                    workspace_root,
                    helper_repo_root,
                    &owner_resolution,
                )?;
                merged = splice_managed_startup_block(
                    &merged,
                    block.start,
                    block.end,
                    Some(&owner_block),
                );
            }

            let migrated_blocks = validate_client_managed_append_content(
                &merged,
                workspace_root,
                helper_repo_root,
                &output_path,
            )?;
            merged = if let Some(block) = migrated_blocks.iter().find(|block| {
                block.generation == 3
                    && block.client_key.as_deref() == Some(client_resolution.client_key.as_str())
            }) {
                let current = merged[block.start..block.end].trim();
                if current != client_block.trim() {
                    if client_managed_startup_block_matches(
                        current,
                        &client_block,
                        &client_resolution.client_key,
                    ) {
                        splice_managed_startup_block(
                            &merged,
                            block.start,
                            block.end,
                            Some(&client_block),
                        )
                    } else {
                        bail!(
                            "managed startup block for {} was edited after installation; preserve file and reconcile manually",
                            client_resolution.client_key
                        );
                    }
                } else {
                    merged.clone()
                }
            } else {
                append_managed_startup_block(&merged, &client_block)
            };

            if merged != existing {
                atomic_replace_file_scoped(
                    &output_path,
                    merged.as_bytes(),
                    0o644,
                    Some(workspace_root),
                )?;
            }
            Ok(Some(StartupInstructionsInstallSummary {
                status: "managed_append_instruction_installed".to_string(),
                output_path,
                install_scope: startup.install_scope.clone(),
                auto_start_ready: true,
                reason: "client-keyed startup block is installed without replacing other client or user rules"
                    .to_string(),
            }))
        }
        "manual_snippet_only" => {
            if output_path.is_symlink() {
                bail!(
                    "refusing symlink manual startup snippet {}; preserve it and reconcile manually",
                    output_path.display()
                );
            }
            if output_path.is_file() {
                let existing = fs::read_to_string(&output_path)
                    .with_context(|| format!("failed to read {}", output_path.display()))?;
                if existing.trim() != content.trim() {
                    bail!(
                        "manual startup snippet {} already exists with different content; preserve it and reconcile manually",
                        output_path.display()
                    );
                }
            }
            atomic_replace_file_scoped(
                &output_path,
                content.as_bytes(),
                0o644,
                Some(workspace_root),
            )?;
            Ok(Some(StartupInstructionsInstallSummary {
                status: "manual_startup_snippet_generated".to_string(),
                output_path,
                install_scope: startup.install_scope.clone(),
                auto_start_ready: false,
                reason:
                    "this client still needs an explicit project instruction/rule integration path"
                        .to_string(),
            }))
        }
        other => Err(anyhow!(
            "unsupported startup_instructions.mode in config/client_targets.toml: {other}"
        )),
    }
}

fn install_client_runtime_artifacts(
    workspace_root: &Path,
    helper_repo_root: &Path,
    client_config_path: &Path,
    client_resolution: &ClientResolution,
    startup_summary: Option<&mut StartupInstructionsInstallSummary>,
) -> Result<Option<ClientRuntimeInstallSummary>> {
    if client_resolution.client_key == "opencode" {
        let plugin_path = workspace_root.join(".opencode/plugins/amai-continuity.js");
        let rendered = render_opencode_continuity_plugin(workspace_root, helper_repo_root);
        if plugin_path.is_symlink() {
            bail!(
                "refusing symlink OpenCode plugin {}; preserve it and reconcile manually",
                plugin_path.display()
            );
        }
        if plugin_path.exists() {
            let existing = fs::read_to_string(&plugin_path)
                .with_context(|| format!("failed to read {}", plugin_path.display()))?;
            validate_opencode_managed_plugin(&existing, &rendered)?.ok_or_else(|| anyhow!(
                "refusing to overwrite unowned OpenCode plugin {}; move it aside or reconcile it manually",
                plugin_path.display()
            ))?;
        } else if let Some(parent) = plugin_path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("failed to create {}", parent.display()))?;
        }
        atomic_replace_file_scoped(
            &plugin_path,
            rendered.as_bytes(),
            0o644,
            Some(workspace_root),
        )?;
        if let Some(startup_summary) = startup_summary {
            startup_summary.status = "managed_opencode_session_hook_installed".to_string();
            startup_summary.auto_start_ready = true;
            startup_summary.reason = "OpenCode loads the project plugin automatically; each session.created event runs canonical Amai startup with the exact OpenCode session ID".to_string();
        }
        return Ok(Some(ClientRuntimeInstallSummary {
            status: "managed_opencode_session_hook_installed".to_string(),
            output_path: plugin_path,
            install_scope: "workspace_local".to_string(),
            reason: "OpenCode project plugin binds session.created to continuity_startup.sh before the event handler returns".to_string(),
        }));
    }

    if client_resolution.client_key == "hermes" {
        let Some(startup_summary) = startup_summary else {
            return Ok(None);
        };
        if startup_summary.status != "managed_workspace_instruction_installed" {
            return Ok(None);
        }
        let summary = ensure_hermes_project_profile(
            helper_repo_root,
            client_config_path,
            &startup_summary.output_path,
        )?;
        startup_summary.status = "managed_hermes_profile_installed".to_string();
        startup_summary.auto_start_ready = true;
        startup_summary.reason =
            "dedicated Hermes profile is now the sticky default and carries repo-bound Amai startup automatically".to_string();
        return Ok(Some(ClientRuntimeInstallSummary {
            status: "managed_hermes_profile_registered".to_string(),
            output_path: summary.profile_dir,
            install_scope: "user_global".to_string(),
            reason: format!(
                "Hermes profile `{}` is now the sticky default and boots with repo-bound Amai startup even outside the repo cwd",
                summary.profile_name
            ),
        }));
    }

    if client_resolution.client_key == "generic" {
        let path = generic_system_prompt_path(workspace_root);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("failed to create {}", parent.display()))?;
        }
        let body = render_generic_system_prompt_body();
        fs::write(&path, body.as_bytes())
            .with_context(|| format!("failed to write {}", path.display()))?;
        return Ok(Some(ClientRuntimeInstallSummary {
            status: "generic_system_prompt_generated".to_string(),
            output_path: path,
            install_scope: "manual_generated".to_string(),
            reason: "copy the contents of this file into the client's system prompt as the front-door seed".to_string(),
        }));
    }

    if client_resolution.client_key != "openclaw" {
        return Ok(None);
    }
    let Some(startup_summary) = startup_summary else {
        return Ok(None);
    };
    if startup_summary.status != "managed_workspace_instruction_installed" {
        return Ok(None);
    }
    if openclaw_cli_binary().is_none() {
        startup_summary.status =
            "managed_openclaw_agent_workspace_skipped_openclaw_cli_missing".to_string();
        startup_summary.auto_start_ready = false;
        startup_summary.reason = "OpenClaw CLI is not available in PATH or standard ~/.openclaw/tools install locations; Amai generated the managed workspace, but cannot register the project agent automatically. Install OpenClaw, then rerun onboarding."
            .to_string();
        return Ok(Some(ClientRuntimeInstallSummary {
            status: "managed_openclaw_agent_registration_skipped".to_string(),
            output_path: workspace_root.join(".openclaw"),
            install_scope: "workspace_local".to_string(),
            reason: "OpenClaw CLI missing from PATH and standard ~/.openclaw/tools install locations; skipped automatic agent registration".to_string(),
        }));
    }
    let workspace_root = startup_summary
        .output_path
        .parent()
        .ok_or_else(|| anyhow!("OpenClaw startup instruction path has no parent workspace"))?;
    let workspace_root = workspace_root.to_path_buf();
    fs::create_dir_all(&workspace_root)
        .with_context(|| format!("failed to create {}", workspace_root.display()))?;
    let agent_id = openclaw_agent_id(helper_repo_root);
    let agent = ensure_openclaw_project_agent(client_config_path, &agent_id, &workspace_root)?;
    startup_summary.status = "managed_openclaw_agent_workspace_installed".to_string();
    startup_summary.auto_start_ready = true;
    startup_summary.reason =
        "dedicated OpenClaw agent now points at the repo-local managed workspace".to_string();
    Ok(Some(ClientRuntimeInstallSummary {
        status: "managed_openclaw_agent_registered".to_string(),
        output_path: workspace_root,
        install_scope: "workspace_local".to_string(),
        reason: format!(
            "OpenClaw agent `{}` is registered against the repo-local workspace",
            agent.agent_id
        ),
    }))
}

fn atomic_replace_file(path: &Path, bytes: &[u8], default_mode: u32) -> Result<()> {
    atomic_replace_file_scoped(path, bytes, default_mode, None)
}

fn atomic_replace_file_scoped<B: AsRef<[u8]>>(
    path: &Path,
    bytes: B,
    default_mode: u32,
    allowed_root: Option<&Path>,
) -> Result<()> {
    crate::atomic_file::replace(path, bytes.as_ref(), default_mode, allowed_root)
}

const OPENCODE_PLUGIN_MARKER_PREFIX: &str = "// AMAI MANAGED OPENCODE CONTINUITY v1 sha256=";
const OPENCODE_PLUGIN_END_MARKER: &str = "// /AMAI MANAGED OPENCODE CONTINUITY v1";

fn render_opencode_continuity_plugin(workspace_root: &Path, amai_root: &Path) -> String {
    let workspace_root = serde_json::to_string(&workspace_root.display().to_string())
        .expect("workspace root JSON string must serialize");
    let amai_root = serde_json::to_string(&amai_root.display().to_string())
        .expect("Amai root JSON string must serialize");
    let payload = format!(
        r#"import {{ spawn }} from "node:child_process";
import {{ existsSync }} from "node:fs";

const workspaceRoot = {workspace_root};
const amaiRoot = {amai_root};
const startup = `${{amaiRoot}}/scripts/continuity_startup.sh`;
const disabledMarker = `${{workspaceRoot}}/.opencode/plugins/amai-continuity.disabled`;
const inProgressMarker = `${{workspaceRoot}}/.opencode/plugins/amai-continuity.in-progress`;

function runStartup(sessionID) {{
  return new Promise((resolve, reject) => {{
    const child = spawn(startup, ["--repo-root", workspaceRoot, "--namespace", "continuity", "--token-source-kind", "live_continuity_startup", "--json"], {{
      cwd: workspaceRoot,
      env: {{ ...process.env, AMAI_PLATFORM_THREAD_ID: sessionID }},
      stdio: ["ignore", "ignore", "pipe"],
    }});
    let stderr = "";
    child.stderr.on("data", (chunk) => {{ stderr += chunk.toString(); }});
    child.on("error", reject);
    child.on("close", (code) => code === 0
      ? resolve()
      : reject(new Error(`Amai continuity startup failed (${{code}}): ${{stderr.trim()}}`)));
  }});
}}

export const AmaiContinuity = async () => ({{
  event: async ({{ event }}) => {{
    if (event.type === "session.created") {{
      if (existsSync(disabledMarker) || existsSync(inProgressMarker)) return;
      const sessionID = event.properties?.sessionID;
      if (typeof sessionID !== "string" || !/^[A-Za-z0-9._:-]{{1,200}}$/.test(sessionID)) return;
      await runStartup(sessionID);
    }}
  }},
}});
"#
    );
    let digest = hex_sha256(payload.as_bytes());
    format!("{OPENCODE_PLUGIN_MARKER_PREFIX}{digest}\n{payload}{OPENCODE_PLUGIN_END_MARKER}\n")
}

fn render_previous_opencode_plugin_without_live_source_kind(expected_rendering: &str) -> Option<String> {
    let (_, rest) = expected_rendering.split_once('\n')?;
    let (payload, trailing) = rest.split_once(OPENCODE_PLUGIN_END_MARKER)?;
    const LIVE_SOURCE_KIND_ARGS: &str = ", \"--token-source-kind\", \"live_continuity_startup\"";
    if payload.matches(LIVE_SOURCE_KIND_ARGS).count() != 1 {
        return None;
    }
    let legacy_payload = payload.replacen(LIVE_SOURCE_KIND_ARGS, "", 1);
    let digest = hex_sha256(legacy_payload.as_bytes());
    Some(format!(
        "{OPENCODE_PLUGIN_MARKER_PREFIX}{digest}\n{legacy_payload}{OPENCODE_PLUGIN_END_MARKER}{trailing}"
    ))
}

fn validate_opencode_managed_plugin(
    existing: &str,
    expected_rendering: &str,
) -> Result<Option<String>> {
    let begin_count = existing.matches(OPENCODE_PLUGIN_MARKER_PREFIX).count();
    let end_count = existing.matches(OPENCODE_PLUGIN_END_MARKER).count();
    if begin_count == 0 && end_count == 0 {
        return Ok(None);
    }
    if begin_count != 1 || end_count != 1 {
        bail!(
            "ambiguous Amai OpenCode plugin ownership markers; preserve file and reconcile manually"
        );
    }
    let (header, rest) = existing.split_once('\n').ok_or_else(|| {
        anyhow!("malformed Amai OpenCode plugin marker; preserve file and reconcile manually")
    })?;
    let expected = header
        .strip_prefix(OPENCODE_PLUGIN_MARKER_PREFIX)
        .ok_or_else(|| {
            anyhow!("malformed Amai OpenCode plugin marker; preserve file and reconcile manually")
        })?;
    if expected.len() != 64 || !expected.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        bail!("malformed Amai OpenCode plugin checksum; preserve file and reconcile manually");
    }
    let (payload, trailing) = rest.split_once(OPENCODE_PLUGIN_END_MARKER).ok_or_else(|| {
        anyhow!("missing Amai OpenCode plugin end marker; preserve file and reconcile manually")
    })?;
    if !trailing.trim().is_empty() {
        bail!(
            "unexpected bytes after Amai OpenCode plugin block; preserve file and reconcile manually"
        );
    }
    if hex_sha256(payload.as_bytes()) != expected {
        bail!("Amai OpenCode plugin checksum mismatch; preserve file and reconcile manually");
    }
    if existing != expected_rendering
        && render_previous_opencode_plugin_without_live_source_kind(expected_rendering)
            .as_deref()
            != Some(existing)
    {
        bail!(
            "Amai OpenCode plugin does not match the expected renderer for this workspace; preserve file and reconcile manually"
        );
    }
    Ok(Some(existing.to_string()))
}

fn resolve_kimi_code_session_hook_script(amai_root: &Path) -> Result<PathBuf> {
    let script_path = amai_root.join("scripts/kimi_code_session_start_hook.sh");
    if !script_path.is_file() || !is_executable_file(&script_path) {
        bail!(
            "tracked Kimi Code SessionStart dispatcher is missing or not executable: {}",
            script_path.display()
        );
    }
    let content = fs::read_to_string(&script_path)
        .with_context(|| format!("failed to read {}", script_path.display()))?;
    if content != include_str!("../scripts/kimi_code_session_start_hook.sh") {
        bail!(
            "tracked Kimi Code dispatcher {} differs from the source used to build this binary; preserve it and rebuild/reconcile manually",
            script_path.display()
        );
    }
    for required in [
        "KIMI_CODE_HOME",
        "amai-workspaces.json",
        "amai-continuity.disabled",
        "amai-continuity.in-progress",
        "AMAI_PLATFORM_THREAD_ID",
        "continuity_startup.sh",
    ] {
        if !content.contains(required) {
            bail!(
                "tracked Kimi Code dispatcher {} is missing required contract marker {required}",
                script_path.display()
            );
        }
    }
    Ok(script_path)
}

fn render_kimi_session_hook_block(script_path: &Path) -> String {
    let script_value = toml::Value::String(script_path.display().to_string()).to_string();
    let marker_begin = "# AMAI MANAGED KIMI SESSION HOOK v1";
    let marker_end = "# /AMAI MANAGED KIMI SESSION HOOK v1";
    [
        marker_begin.to_string(),
        "# Project-neutral Amai continuity dispatcher.".to_string(),
        "[[hooks]]".to_string(),
        format!(
            "event = {}",
            toml::Value::String("SessionStart".to_string())
        ),
        format!("command = {script_value}"),
        "timeout = 30".to_string(),
        marker_end.to_string(),
    ]
    .join("\n")
}

fn preflight_kimi_session_hook(script_path: &Path, kimi_home: &Path) -> Result<()> {
    if kimi_home.exists() && kimi_home.is_symlink() {
        bail!(
            "refusing symlink Kimi home {}; preserve it and reconcile manually",
            kimi_home.display()
        );
    }
    let _lock = crate::atomic_file::lock_nonblocking(&kimi_global_lock_path(kimi_home))?;
    let config_path = kimi_home.join("config.toml");
    if config_path.is_symlink() {
        bail!(
            "refusing symlink Kimi config {}; preserve it and reconcile manually",
            config_path.display()
        );
    }
    let existing = if config_path.is_file() {
        fs::read_to_string(&config_path)
            .with_context(|| format!("failed to read {}", config_path.display()))?
    } else {
        String::new()
    };
    if !existing.trim().is_empty() {
        toml::from_str::<toml::Value>(&existing).with_context(|| {
            format!(
                "refusing malformed Kimi TOML {}; file preserved",
                config_path.display()
            )
        })?;
    }
    let begin = "# AMAI MANAGED KIMI SESSION HOOK v1";
    let end = "# /AMAI MANAGED KIMI SESSION HOOK v1";
    let begin_count = existing.matches(begin).count();
    let end_count = existing.matches(end).count();
    if begin_count != end_count || begin_count > 1 {
        bail!(
            "ambiguous Amai Kimi hook markers in {}; file preserved for manual reconciliation",
            config_path.display()
        );
    }
    if begin_count == 1 {
        let start = existing.find(begin).expect("count checked");
        let end_start = existing.find(end).expect("count checked");
        if end_start < start {
            bail!(
                "reversed Amai Kimi hook markers in {}; file preserved for manual reconciliation",
                config_path.display()
            );
        }
        let block = existing[start..end_start + end.len()].trim();
        if block != render_kimi_session_hook_block(script_path).trim() {
            bail!(
                "managed Kimi hook block in {} differs from the expected Amai block; preserve it and reconcile manually",
                config_path.display()
            );
        }
    }
    let registry_path = kimi_home.join("amai-workspaces.json");
    if registry_path.is_symlink() {
        bail!(
            "refusing symlink Kimi workspace registry {}; preserve it for manual reconciliation",
            registry_path.display()
        );
    }
    if registry_path.is_file() {
        let bytes = fs::read(&registry_path)
            .with_context(|| format!("failed to read {}", registry_path.display()))?;
        let registry: KimiWorkspaceRegistry =
            serde_json::from_slice(&bytes).with_context(|| {
                format!(
                    "malformed Kimi workspace registry {}; preserve it for manual reconciliation",
                    registry_path.display()
                )
            })?;
        if registry.schema_version != 1 {
            bail!(
                "unsupported Kimi workspace registry version in {}",
                registry_path.display()
            );
        }
        let mut seen = BTreeSet::new();
        for entry in registry.workspaces {
            if !seen.insert(entry.workspace_root) {
                bail!(
                    "duplicate workspace in Kimi registry {}; preserve it for manual reconciliation",
                    registry_path.display()
                );
            }
        }
    }
    Ok(())
}

fn preflight_workspace_managed_paths(workspace_root: &Path, client_key: &str) -> Result<()> {
    for relative in [".amai", ".amai/onboarding", ".amai/continuity"] {
        let path = workspace_root.join(relative);
        if path.is_symlink() {
            bail!(
                "refusing symlink managed workspace directory {}; preserve it and reconcile manually",
                path.display()
            );
        }
        if path.exists() && !path.is_dir() {
            bail!(
                "managed workspace directory path is not a directory: {}",
                path.display()
            );
        }
    }
    for relative in [
        ".amai/onboarding/project-chat-startup-contract.json",
        ".amai/onboarding/project-chat-startup-state.json",
        ".amai/onboarding/project-agent-preflight-contract.json",
        ".amai/onboarding/project-agent-preflight-state.json",
    ] {
        let path = workspace_root.join(relative);
        if path.is_symlink() {
            bail!(
                "refusing symlink managed workspace artifact {}; preserve it and reconcile manually",
                path.display()
            );
        }
        if path.exists() && !path.is_file() {
            bail!(
                "managed workspace artifact path is not a file: {}",
                path.display()
            );
        }
    }
    match client_key {
        "opencode" => {
            for relative in [".opencode", ".opencode/plugins"] {
                let path = workspace_root.join(relative);
                if path.is_symlink() {
                    bail!(
                        "refusing symlink OpenCode directory {}; preserve it and reconcile manually",
                        path.display()
                    );
                }
                if path.exists() && !path.is_dir() {
                    bail!(
                        "OpenCode directory path is not a directory: {}",
                        path.display()
                    );
                }
            }
        }
        "kimi-code" => {
            let path = workspace_root.join(".kimi-code");
            if path.is_symlink() {
                bail!(
                    "refusing symlink Kimi workspace directory {}; preserve it and reconcile manually",
                    path.display()
                );
            }
            if path.exists() && !path.is_dir() {
                bail!(
                    "Kimi workspace config path is not a directory: {}",
                    path.display()
                );
            }
        }
        _ => {}
    }
    Ok(())
}

fn preflight_workspace_config_symlink(
    output: &Path,
    workspace_root: &Path,
    install_scope: &str,
) -> Result<()> {
    if install_scope == "workspace_local" && output.is_symlink() {
        let target = fs::canonicalize(output).with_context(|| {
            format!(
                "refusing dangling workspace config symlink {}; file preserved",
                output.display()
            )
        })?;
        if !target.starts_with(workspace_root) {
            bail!(
                "workspace config symlink {} resolves outside workspace {}; file preserved",
                output.display(),
                workspace_root.display()
            );
        }
    }
    Ok(())
}

fn preflight_client_runtime_artifacts(
    workspace_root: &Path,
    helper_repo_root: &Path,
    client_key: &str,
) -> Result<()> {
    match client_key {
        "opencode" => {
            let plugin = workspace_root.join(".opencode/plugins/amai-continuity.js");
            if plugin.is_symlink() {
                bail!(
                    "refusing symlink OpenCode plugin {}; preserve it and reconcile manually",
                    plugin.display()
                );
            }
            if plugin.is_file() {
                let existing = fs::read_to_string(&plugin)
                    .with_context(|| format!("failed to read {}", plugin.display()))?;
                let expected = render_opencode_continuity_plugin(workspace_root, helper_repo_root);
                validate_opencode_managed_plugin(&existing, &expected)?.ok_or_else(|| anyhow!(
                    "refusing to overwrite unowned OpenCode plugin {}; move it aside or reconcile it manually",
                    plugin.display()
                ))?;
            }
            validate_workspace_marker(
                workspace_root,
                ".opencode/plugins/amai-continuity.disabled",
                "disabled",
            )?;
            validate_workspace_marker(
                workspace_root,
                ".opencode/plugins/amai-continuity.in-progress",
                "in-progress",
            )?;
        }
        "kimi-code" => {
            let script = resolve_kimi_code_session_hook_script(helper_repo_root)?;
            let kimi_home = kimi_home_dir()?;
            preflight_kimi_session_hook(&script, &kimi_home)?;
            validate_workspace_marker(
                workspace_root,
                ".kimi-code/amai-continuity.disabled",
                "disabled",
            )?;
            validate_workspace_marker(
                workspace_root,
                ".kimi-code/amai-continuity.in-progress",
                "in-progress",
            )?;
        }
        _ => {}
    }
    Ok(())
}

fn ensure_kimi_code_session_hook(script_path: &Path) -> Result<PathBuf> {
    let kimi_home = kimi_home_dir()?;
    ensure_kimi_code_session_hook_in(script_path, &kimi_home)
}

fn ensure_kimi_code_session_hook_in(script_path: &Path, kimi_home: &Path) -> Result<PathBuf> {
    if kimi_home.is_symlink() {
        bail!(
            "refusing symlink Kimi home {}; preserve it and reconcile manually",
            kimi_home.display()
        );
    }
    fs::create_dir_all(kimi_home)
        .with_context(|| format!("failed to create {}", kimi_home.display()))?;
    ensure_private_state_dir(&kimi_home.join(".amai-locks"))?;
    let _lock = crate::atomic_file::lock_nonblocking(&kimi_global_lock_path(kimi_home))?;
    let config_path = kimi_home.join("config.toml");
    if config_path.is_symlink() {
        bail!(
            "refusing symlink Kimi config {}; preserve it and reconcile manually",
            config_path.display()
        );
    }
    let existing = if config_path.is_file() {
        fs::read_to_string(&config_path)
            .with_context(|| format!("failed to read {}", config_path.display()))?
    } else {
        String::new()
    };
    if !existing.trim().is_empty() {
        toml::from_str::<toml::Value>(&existing).with_context(|| {
            format!(
                "refusing malformed Kimi TOML {}; file preserved",
                config_path.display()
            )
        })?;
    }
    let marker_begin = "# AMAI MANAGED KIMI SESSION HOOK v1";
    let marker_end = "# /AMAI MANAGED KIMI SESSION HOOK v1";
    let block = render_kimi_session_hook_block(script_path);
    let begin_count = existing.matches(marker_begin).count();
    let end_count = existing.matches(marker_end).count();
    let merged = if begin_count != end_count || begin_count > 1 {
        bail!(
            "ambiguous Amai Kimi hook markers in {}; file preserved for manual reconciliation",
            config_path.display()
        );
    } else if begin_count == 1 {
        let begin = existing.find(marker_begin).expect("count checked");
        let end_start = existing.find(marker_end).expect("count checked");
        if end_start < begin {
            bail!(
                "reversed Amai Kimi hook markers in {}; file preserved for manual reconciliation",
                config_path.display()
            );
        }
        let end = end_start + marker_end.len();
        if existing[begin..end].trim() != block.trim() {
            bail!(
                "managed Kimi hook block in {} was edited or points to a different dispatcher; preserve it and reconcile manually",
                config_path.display()
            );
        }
        let mut out = String::with_capacity(existing.len() + block.len());
        out.push_str(&existing[..begin]);
        out.push_str(&block);
        out.push_str(&existing[end..]);
        out
    } else {
        let mut out = existing.clone();
        if !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(&block);
        out.push('\n');
        out
    };
    toml::from_str::<toml::Value>(&merged).with_context(|| {
        format!(
            "refusing to write invalid merged Kimi TOML {}; file preserved",
            config_path.display()
        )
    })?;
    atomic_replace_file_scoped(&config_path, merged.as_bytes(), 0o600, Some(kimi_home))?;
    Ok(config_path)
}

fn install_startup_contract_artifact(
    workspace_root: &Path,
    helper_repo_root: &Path,
) -> Result<Option<StartupContractInstallSummary>> {
    let output_path = startup_contract_artifact_path(workspace_root);
    let agent_output_path = startup_agent_contract_artifact_path(workspace_root);
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
    }
    let (content, sha256) = render_startup_contract_artifact(workspace_root, helper_repo_root)?;
    let agent_content = render_startup_agent_contract_artifact(workspace_root, helper_repo_root)?;
    atomic_replace_file_scoped(
        &output_path,
        content.as_bytes(),
        0o600,
        Some(workspace_root),
    )
    .with_context(|| format!("failed to write {}", output_path.display()))?;
    atomic_replace_file_scoped(
        &agent_output_path,
        agent_content.as_bytes(),
        0o600,
        Some(workspace_root),
    )
    .with_context(|| format!("failed to write {}", agent_output_path.display()))?;
    Ok(Some(StartupContractInstallSummary {
        status: "workspace_startup_contract_materialized".to_string(),
        output_path,
        install_scope: "workspace_local".to_string(),
        reason:
            "supported clients now get a machine-readable startup source-of-truth alongside managed instructions"
                .to_string(),
        sha256,
    }))
}

#[derive(Debug, Clone, Copy)]
struct AgentPreflightDocumentDescriptor {
    order: usize,
    path: &'static str,
    role: &'static str,
    condition: &'static str,
    tree_location: &'static str,
}

const AGENT_PREFLIGHT_DOCUMENTS: &[AgentPreflightDocumentDescriptor] = &[
    AgentPreflightDocumentDescriptor {
        order: 1,
        path: "AGENTS.md",
        role: "обязательный runtime/startup law и главный проектный контракт",
        condition: "always",
        tree_location: "root",
    },
    AgentPreflightDocumentDescriptor {
        order: 2,
        path: "README.md",
        role: "продуктовая картина и базовый старт",
        condition: "always",
        tree_location: "root",
    },
    AgentPreflightDocumentDescriptor {
        order: 3,
        path: "docs/AGENT_START_HERE.md",
        role: "decision tree и быстрый вход в проект",
        condition: "always",
        tree_location: "root",
    },
    AgentPreflightDocumentDescriptor {
        order: 4,
        path: "docs/IMPLEMENTATION_STATUS.md",
        role: "живой status snapshot, checkbox-chain и ближайший этап",
        condition: "always",
        tree_location: "trunk",
    },
    AgentPreflightDocumentDescriptor {
        order: 5,
        path: "docs/ARCHITECTURE.md",
        role: "текущий materialized baseline",
        condition: "always",
        tree_location: "current_state_branch",
    },
    AgentPreflightDocumentDescriptor {
        order: 6,
        path: "docs/OPERATIONS.md",
        role: "proof, fail-closed и operational laws",
        condition: "always",
        tree_location: "current_state_branch",
    },
    AgentPreflightDocumentDescriptor {
        order: 7,
        path: "docs/AMAI_GLOBAL_MEMORY_ROADMAP.md",
        role: "канонический target-state roadmap",
        condition: "always",
        tree_location: "target_state_branch",
    },
    AgentPreflightDocumentDescriptor {
        order: 8,
        path: "docs/IMPLEMENTATION_GATES.md",
        role: "proof/debug/reconcile карта по этапам",
        condition: "implementation_stage_only",
        tree_location: "target_state_branch",
    },
    AgentPreflightDocumentDescriptor {
        order: 9,
        path: "docs/AMAI_TASK_TREE_PLAN.md",
        role: "частный модульный план task/commitment graph",
        condition: "task_graph_or_memory_module_only",
        tree_location: "module_branch",
    },
    AgentPreflightDocumentDescriptor {
        order: 10,
        path: "docs/AMAI_COMPARE_EXPERIMENT_PLAN.md",
        role: "частный модульный план compare/eval surface",
        condition: "compare_or_eval_module_only",
        tree_location: "module_branch",
    },
];

fn project_supports_agent_preflight(workspace_root: &Path) -> bool {
    AGENT_PREFLIGHT_DOCUMENTS
        .iter()
        .all(|doc| workspace_root.join(doc.path).is_file())
}

fn value_sha256(value: &Value) -> Result<String> {
    let bytes = serde_json::to_vec(value).context("failed to serialize json value for sha256")?;
    Ok(hex_sha256(&bytes))
}

fn agent_preflight_required_documents_json() -> Vec<Value> {
    AGENT_PREFLIGHT_DOCUMENTS
        .iter()
        .map(|doc| {
            json!({
                "order": doc.order,
                "path": doc.path,
                "role": doc.role,
                "condition": doc.condition,
                "tree_location": doc.tree_location
            })
        })
        .collect()
}

fn agent_preflight_required_document_snapshots(workspace_root: &Path) -> Result<Vec<Value>> {
    AGENT_PREFLIGHT_DOCUMENTS
        .iter()
        .map(|doc| {
            let path = workspace_root.join(doc.path);
            let exists = path.is_file();
            let sha256 = if exists {
                Some(file_sha256(&path)?)
            } else {
                None
            };
            let modified = if exists {
                Some(file_modified_epoch_seconds(&path)?)
            } else {
                None
            };
            Ok(json!({
                "order": doc.order,
                "path": doc.path,
                "absolute_path": path.display().to_string(),
                "role": doc.role,
                "condition": doc.condition,
                "tree_location": doc.tree_location,
                "exists": exists,
                "sha256": sha256,
                "last_modified_epoch_seconds": modified
            }))
        })
        .collect()
}

fn file_sha256(path: &Path) -> Result<String> {
    let bytes = fs::read(path).with_context(|| format!("failed to read {}", path.display()))?;
    Ok(hex_sha256(&bytes))
}

fn file_modified_epoch_seconds(path: &Path) -> Result<u64> {
    let modified = fs::metadata(path)
        .with_context(|| format!("failed to stat {}", path.display()))?
        .modified()
        .with_context(|| format!("failed to read mtime for {}", path.display()))?;
    let duration = modified
        .duration_since(UNIX_EPOCH)
        .with_context(|| format!("mtime for {} predates epoch", path.display()))?;
    Ok(duration.as_secs())
}

fn markdown_section_lines<'a>(content: &'a str, heading: &str) -> Result<Vec<&'a str>> {
    let mut found = false;
    let mut lines = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if !found {
            if trimmed == heading {
                found = true;
            }
            continue;
        }
        if trimmed.starts_with("## ") || trimmed.starts_with("### ") {
            break;
        }
        lines.push(line);
    }
    if !found {
        bail!("required markdown heading not found: {heading}");
    }
    Ok(lines)
}

fn markdown_bullets_under_heading(content: &str, heading: &str) -> Result<Vec<String>> {
    Ok(markdown_section_lines(content, heading)?
        .into_iter()
        .filter_map(|line| line.trim().strip_prefix("- ").map(str::to_owned))
        .collect())
}

fn markdown_items_under_heading(content: &str, heading: &str) -> Result<Vec<String>> {
    Ok(markdown_section_lines(content, heading)?
        .into_iter()
        .filter_map(|line| {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                None
            } else if let Some(bullet) = trimmed.strip_prefix("- ") {
                Some(bullet.to_string())
            } else {
                Some(trimmed.to_string())
            }
        })
        .collect())
}

fn parse_markdown_link(input: &str) -> Result<(String, String)> {
    let trimmed = input.trim();
    let Some(stripped) = trimmed.strip_prefix('[') else {
        bail!("expected markdown link, got: {trimmed}");
    };
    let Some((label, rest)) = stripped.split_once("](") else {
        bail!("expected markdown link separator in: {trimmed}");
    };
    let Some(target) = rest.strip_suffix(')') else {
        bail!("expected markdown link closing paren in: {trimmed}");
    };
    Ok((label.to_string(), target.to_string()))
}

fn parse_stage_checklist(content: &str) -> Result<Vec<Value>> {
    markdown_section_lines(content, "## Чеклист этапов")?
        .into_iter()
        .filter(|line| line.trim().starts_with("- ["))
        .map(|line| {
            let trimmed = line.trim();
            let (checked, remainder) = if let Some(rest) = trimmed.strip_prefix("- [x] ") {
                (true, rest)
            } else if let Some(rest) = trimmed.strip_prefix("- [ ] ") {
                (false, rest)
            } else {
                bail!("unsupported checkbox line format: {trimmed}");
            };
            let (label, roadmap_path) = parse_markdown_link(remainder)?;
            Ok(json!({
                "checked": checked,
                "label": label,
                "roadmap_path": roadmap_path
            }))
        })
        .collect()
}

fn first_backticked_span(input: &str) -> Option<String> {
    let start = input.find('`')?;
    let rest = &input[start + 1..];
    let end = rest.find('`')?;
    Some(rest[..end].to_string())
}

fn parse_declared_next_stage_label(content: &str) -> Result<Option<String>> {
    for item in markdown_items_under_heading(content, "### Ближайший следующий этап")?
    {
        if let Some(label) = first_backticked_span(&item) {
            return Ok(Some(label));
        }
    }
    Ok(None)
}

fn helper_script_command(
    workspace_root: &Path,
    helper_repo_root: &Path,
    script_name: &str,
) -> String {
    if workspace_root == helper_repo_root {
        format!("./scripts/{script_name}")
    } else {
        helper_repo_root
            .join("scripts")
            .join(script_name)
            .display()
            .to_string()
    }
}

fn agent_preflight_contract_for_workspace(
    workspace_root: &Path,
    helper_repo_root: &Path,
) -> Result<(Value, String)> {
    if !project_supports_agent_preflight(workspace_root) {
        bail!(
            "workspace {} does not contain the required Amai agent-preflight docs",
            workspace_root.display()
        );
    }
    let contract = json!({
        "contract_version": "agent-preflight-contract-v1",
        "purpose": "machine-readable onboarding, status snapshot, and stage-discipline front door for any agent before touching code, schema, or runtime in this workspace",
        "required_documents": agent_preflight_required_documents_json(),
        "document_tree": {
            "root_documents": [
                "AGENTS.md",
                "README.md",
                "docs/AGENT_START_HERE.md",
                "docs/IMPLEMENTATION_STATUS.md"
            ],
            "trunk_document": "docs/IMPLEMENTATION_STATUS.md",
            "branches": [
                {
                    "branch_kind": "current_state_or_bugfix",
                    "when": "task is about current implementation baseline or bugfix",
                    "required_documents": ["docs/ARCHITECTURE.md", "docs/OPERATIONS.md"]
                },
                {
                    "branch_kind": "implementation_stage",
                    "when": "task is about the next roadmap stage or stage-based implementation",
                    "required_documents": ["docs/AMAI_GLOBAL_MEMORY_ROADMAP.md", "docs/IMPLEMENTATION_GATES.md"]
                },
                {
                    "branch_kind": "module_work",
                    "when": "task touches task graph, compare/eval, or another memory module",
                    "required_documents": ["docs/AMAI_TASK_TREE_PLAN.md", "docs/AMAI_COMPARE_EXPERIMENT_PLAN.md"]
                }
            ]
        },
        "stage_discipline": {
            "must_read_agents_md_first": true,
            "must_open_status_before_code": true,
            "must_follow_checkbox_order": true,
            "must_open_matching_stage_gate_document": true,
            "must_use_existing_benchmark_or_proof_harness_before_adhoc_checks": true,
            "checkbox_requires_tests_manual_check_debug_fix_retest": true,
            "must_update_implementation_status_after_significant_step": true,
            "must_write_continuity_handoff_after_significant_step": true,
            "missing_or_unreadable_fail_closed": true
        },
        "status_sources": {
            "status_snapshot_path": "docs/IMPLEMENTATION_STATUS.md",
            "agent_entry_path": "docs/AGENT_START_HERE.md",
            "roadmap_path": "docs/AMAI_GLOBAL_MEMORY_ROADMAP.md",
            "gates_path": "docs/IMPLEMENTATION_GATES.md"
        },
        "refresh_commands": {
            "cli_command": "bootstrap agent-preflight",
            "shell_command": helper_script_command(workspace_root, helper_repo_root, "agent_preflight.sh"),
            "json_flag": "--json"
        },
        "runtime_state_artifact": {
            "workspace_runtime_state_relative_path": ".amai/onboarding/project-agent-preflight-state.json",
            "workspace_runtime_state_artifact_version": "workspace-agent-preflight-state-v1",
            "source_summary_field": "agent_preflight_summary",
            "written_by_tool": "amai bootstrap agent-preflight"
        },
        "fail_closed_conditions": {
            "missing_or_unreadable_required_documents": true,
            "missing_or_unreadable_status_snapshot": true,
            "next_stage_drift_detected": true
        }
    });
    let sha256 = value_sha256(&contract)?;
    Ok((contract, sha256))
}

fn render_agent_preflight_contract_artifact(
    workspace_root: &Path,
    helper_repo_root: &Path,
) -> Result<(String, String)> {
    let (contract, sha256) =
        agent_preflight_contract_for_workspace(workspace_root, helper_repo_root)?;
    let payload = json!({
        "artifact_version": "workspace-agent-preflight-contract-v1",
        "contract_kind": "project_agent_preflight",
        "repo_root": workspace_root.display().to_string(),
        "preflight_contract_sha256": sha256,
        "preflight_contract_sha256_scope": "preflight_contract object only",
        "preflight_contract": contract
    });
    Ok((
        serde_json::to_string(&payload)
            .context("failed to serialize agent preflight contract artifact")?,
        payload["preflight_contract_sha256"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
    ))
}

fn render_agent_preflight_agent_contract_artifact(
    workspace_root: &Path,
    helper_repo_root: &Path,
) -> Result<String> {
    let (contract, sha256) =
        agent_preflight_contract_for_workspace(workspace_root, helper_repo_root)?;
    let payload = json!({
        "artifact_version": "workspace-agent-preflight-agent-contract-v1",
        "contract_kind": "project_agent_preflight_agent_read",
        "repo_root": workspace_root.display().to_string(),
        "full_preflight_contract_relative_path": ".amai/onboarding/project-agent-preflight-contract.json",
        "full_preflight_contract_sha256": sha256,
        "required_start_order": contract["required_documents"].clone(),
        "document_tree": contract["document_tree"].clone(),
        "stage_discipline": contract["stage_discipline"].clone(),
        "refresh_commands": contract["refresh_commands"].clone(),
        "status_sources": contract["status_sources"].clone(),
        "runtime_state_artifact": contract["runtime_state_artifact"].clone()
    });
    serde_json::to_string(&payload)
        .context("failed to serialize compact agent preflight contract artifact")
}

fn render_agent_preflight_state_artifact(
    workspace_root: &Path,
    helper_repo_root: &Path,
) -> Result<String> {
    let (contract, _) = agent_preflight_contract_for_workspace(workspace_root, helper_repo_root)?;
    let status_path = workspace_root.join("docs/IMPLEMENTATION_STATUS.md");
    let status_text = fs::read_to_string(&status_path)
        .with_context(|| format!("failed to read {}", status_path.display()))?;
    let gates_path = workspace_root.join("docs/IMPLEMENTATION_GATES.md");
    if !gates_path.is_file() {
        bail!(
            "required implementation gates doc is missing: {}",
            gates_path.display()
        );
    }

    let stage_checklist = parse_stage_checklist(&status_text)?;
    let next_required_stage = stage_checklist
        .iter()
        .find(|item| !item["checked"].as_bool().unwrap_or(false))
        .cloned();
    let declared_next_stage = parse_declared_next_stage_label(&status_text)?;
    if let (Some(expected), Some(declared)) = (
        next_required_stage
            .as_ref()
            .and_then(|value| value["label"].as_str())
            .map(str::to_owned),
        declared_next_stage.clone(),
    ) && expected != declared
    {
        bail!(
            "implementation status drift detected: first unchecked stage is `{expected}`, but declared next stage is `{declared}`"
        );
    }

    let next_stage_ready_mechanisms = if let Some(stage) = &next_required_stage {
        let heading = format!(
            "### {}",
            stage["label"]
                .as_str()
                .ok_or_else(|| anyhow!("next stage label missing from checklist"))?
        );
        markdown_items_under_heading(&status_text, &heading)?
    } else {
        Vec::new()
    };
    let stage_progress_state = if next_required_stage.is_some() {
        "next_stage_required"
    } else {
        "all_stages_closed"
    };

    let payload = json!({
        "artifact_version": "workspace-agent-preflight-state-v1",
        "contract_kind": "project_agent_preflight_state",
        "repo_root": workspace_root.display().to_string(),
        "source_documents": agent_preflight_required_document_snapshots(workspace_root)?,
        "agent_preflight_summary": {
            "status_snapshot_path": "docs/IMPLEMENTATION_STATUS.md",
            "status_snapshot_sha256": file_sha256(&status_path)?,
            "overall_state": markdown_bullets_under_heading(&status_text, "### Общая оценка")?,
            "materialized_baseline": markdown_bullets_under_heading(&status_text, "### Что уже точно сделано")?,
            "design_closed": markdown_bullets_under_heading(&status_text, "### Что уже закрыто на уровне дизайна")?,
            "not_materialized": markdown_bullets_under_heading(&status_text, "### Что ещё не materialized в коде")?,
            "active_focus": markdown_bullets_under_heading(&status_text, "### Что сейчас в работе")?,
            "blockers": markdown_bullets_under_heading(&status_text, "### Фундаментальные blocker-ы")?,
            "stage_checklist": stage_checklist,
            "declared_next_stage_label": declared_next_stage,
            "stage_progress_state": stage_progress_state,
            "next_required_stage": next_required_stage,
            "next_stage_ready_mechanisms": next_stage_ready_mechanisms,
            "ready_harnesses_source_path": "docs/IMPLEMENTATION_STATUS.md",
            "gates_document_path": "docs/IMPLEMENTATION_GATES.md",
            "roadmap_path": "docs/AMAI_GLOBAL_MEMORY_ROADMAP.md"
        },
        "preflight_execution_gate": contract["stage_discipline"].clone(),
        "refresh_commands": contract["refresh_commands"].clone()
    });
    serde_json::to_string(&payload).context("failed to serialize agent preflight state artifact")
}

fn install_agent_preflight_artifacts(
    workspace_root: &Path,
    helper_repo_root: &Path,
) -> Result<Option<AgentPreflightInstallSummary>> {
    if !project_supports_agent_preflight(workspace_root) {
        return Ok(None);
    }
    let contract_output_path = agent_preflight_contract_artifact_path(workspace_root);
    let agent_output_path = agent_preflight_agent_contract_artifact_path(workspace_root);
    let state_output_path = agent_preflight_state_artifact_path(workspace_root);
    if let Some(parent) = contract_output_path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
    }
    let (contract_text, sha256) =
        render_agent_preflight_contract_artifact(workspace_root, helper_repo_root)?;
    let agent_text =
        render_agent_preflight_agent_contract_artifact(workspace_root, helper_repo_root)?;
    let state_text = render_agent_preflight_state_artifact(workspace_root, helper_repo_root)?;
    atomic_replace_file_scoped(
        &contract_output_path,
        contract_text.as_bytes(),
        0o600,
        Some(workspace_root),
    )
    .with_context(|| format!("failed to write {}", contract_output_path.display()))?;
    atomic_replace_file_scoped(
        &agent_output_path,
        agent_text.as_bytes(),
        0o600,
        Some(workspace_root),
    )
    .with_context(|| format!("failed to write {}", agent_output_path.display()))?;
    atomic_replace_file_scoped(
        &state_output_path,
        state_text.as_bytes(),
        0o600,
        Some(workspace_root),
    )
    .with_context(|| format!("failed to write {}", state_output_path.display()))?;
    Ok(Some(AgentPreflightInstallSummary {
        status: "workspace_agent_preflight_materialized".to_string(),
        contract_output_path,
        agent_output_path,
        state_output_path,
        install_scope: "workspace_local".to_string(),
        reason:
            "supported project workspaces now get a machine-readable agent preflight gate alongside startup artifacts"
                .to_string(),
        sha256,
        refresh_shell_command: helper_script_command(workspace_root, helper_repo_root, "agent_preflight.sh"),
    }))
}

fn remove_startup_instructions(
    workspace_root: &Path,
    helper_repo_root: &Path,
    client_key: &str,
    target: &ClientTarget,
) -> Result<Option<StartupInstructionsInstallSummary>> {
    let Some(startup) = &target.startup_instructions else {
        return Ok(None);
    };
    let home = dirs::home_dir().ok_or_else(|| anyhow!("failed to resolve user home directory"))?;
    let output_path = expand_target_template(&startup.default_output, workspace_root, &home);
    if !output_path.exists() && !output_path.is_symlink() {
        return Ok(None);
    }
    if output_path.is_symlink() {
        bail!(
            "refusing to remove symlink startup artifact {}; preserve it and reconcile manually",
            output_path.display()
        );
    }
    if !output_path.is_file() {
        bail!(
            "refusing to remove non-regular startup artifact {}",
            output_path.display()
        );
    }
    let existing = fs::read_to_string(&output_path)
        .with_context(|| format!("failed to read {}", output_path.display()))?;
    let expected = render_startup_instructions(
        workspace_root,
        helper_repo_root,
        &target.display_name,
        client_key,
        &startup.format,
    )?;
    match startup.mode.as_str() {
        "managed_workspace_file" => {
            let Some((start, end)) = managed_startup_block_bounds(&existing)? else {
                return Ok(None);
            };
            // Some native rule formats (notably Continue) place required frontmatter
            // outside the managed comment block. Delete the dedicated file only when
            // its complete contents match the exact expected renderer, or when it is
            // a recognized legacy Amai-only file with no surrounding user content.
            let exact_managed_file = existing.trim() == expected.trim();
            let legacy_ama_only_file = existing.contains(LEGACY_STARTUP_INSTRUCTIONS_MARKER)
                && existing[..start].trim().is_empty()
                && existing[end..].trim().is_empty();
            if !exact_managed_file && !legacy_ama_only_file {
                bail!(
                    "managed workspace file {} contains user edits or content outside the expected Amai file; preserve it and reconcile manually",
                    output_path.display()
                );
            }
            crate::atomic_file::remove(&output_path, Some(workspace_root))?;
            Ok(Some(StartupInstructionsInstallSummary {
                status: "startup_instructions_removed".to_string(),
                output_path,
                install_scope: startup.install_scope.clone(),
                auto_start_ready: false,
                reason: "verified Amai-managed startup instructions removed".to_string(),
            }))
        }
        "manual_snippet_only" => {
            if existing.trim() != expected.trim() {
                if contains_managed_startup_marker(&existing)? {
                    bail!(
                        "manual startup snippet {} was edited after installation; preserve it and reconcile manually",
                        output_path.display()
                    );
                }
                return Ok(None);
            }
            crate::atomic_file::remove(&output_path, Some(workspace_root))?;
            Ok(Some(StartupInstructionsInstallSummary {
                status: "startup_instructions_removed".to_string(),
                output_path,
                install_scope: startup.install_scope.clone(),
                auto_start_ready: false,
                reason: "verified Amai-generated manual startup snippet removed".to_string(),
            }))
        }
        "managed_append_block" => {
            let blocks = validate_client_managed_append_content(
                &existing,
                workspace_root,
                helper_repo_root,
                &output_path,
            )?;
            let target_block = if let Some(block) = blocks.iter().find(|block| {
                block.generation == 3
                    && block.client_key.as_deref() == Some(client_key)
            }) {
                let expected_client_block = render_client_managed_append_block(
                    workspace_root,
                    helper_repo_root,
                    &ClientResolution {
                        client_key: client_key.to_string(),
                        target: target.clone(),
                        auto_selected: false,
                        reason: "explicit_client".to_string(),
                        other_detected_clients: Vec::new(),
                    },
                )?;
                if !client_managed_startup_block_matches(
                    &existing[block.start..block.end],
                    &expected_client_block,
                    client_key,
                ) {
                    bail!(
                        "managed startup block for {client_key} was edited after installation; preserve file and reconcile manually"
                    );
                }
                Some(block)
            } else if let Some(block) = blocks.iter().find(|block| block.generation < 3) {
                let owner = legacy_startup_block_owner(
                    &existing[block.start..block.end],
                    workspace_root,
                    helper_repo_root,
                    &output_path,
                )?;
                (owner == client_key).then_some(block)
            } else {
                None
            };

            let Some(block) = target_block else {
                return Ok(None);
            };
            let stripped = splice_managed_startup_block(
                &existing,
                block.start,
                block.end,
                None,
            );
            if stripped.trim().is_empty() {
                crate::atomic_file::remove(&output_path, Some(workspace_root))?;
            } else if stripped != existing {
                atomic_replace_file_scoped(
                    &output_path,
                    stripped.as_bytes(),
                    0o644,
                    Some(workspace_root),
                )?;
            }
            Ok(Some(StartupInstructionsInstallSummary {
                status: "startup_instructions_removed".to_string(),
                output_path,
                install_scope: startup.install_scope.clone(),
                auto_start_ready: false,
                reason: "verified client-owned Amai startup block removed while preserving other clients and user rules".to_string(),
            }))
        }
        other => Err(anyhow!(
            "unsupported startup_instructions.mode in config/client_targets.toml: {other}"
        )),
    }
}

fn remove_client_runtime_artifacts(
    workspace_root: &Path,
    helper_repo_root: &Path,
    client_key: &str,
    client_config_path: &Path,
) -> Result<Option<ClientRuntimeInstallSummary>> {
    if client_key == "hermes" {
        return remove_hermes_project_profile(helper_repo_root);
    }
    if client_key == "opencode" {
        let path = workspace_root.join(".opencode/plugins/amai-continuity.js");
        if path.is_symlink() {
            bail!(
                "refusing symlink OpenCode plugin {}; preserve it and reconcile manually",
                path.display()
            );
        }
        if !path.exists() {
            return Ok(None);
        }
        let existing = fs::read_to_string(&path)
            .with_context(|| format!("failed to read {}", path.display()))?;
        let expected = render_opencode_continuity_plugin(workspace_root, helper_repo_root);
        if validate_opencode_managed_plugin(&existing, &expected)?.is_none() {
            return Ok(Some(ClientRuntimeInstallSummary {
                status: "unowned_opencode_plugin_preserved".to_string(),
                output_path: path,
                install_scope: "workspace_local".to_string(),
                reason: "plugin has no verifiable Amai ownership markers; file preserved while the Amai MCP entry is disconnected".to_string(),
            }));
        }
        crate::atomic_file::remove(&path, Some(workspace_root))?;
        return Ok(Some(ClientRuntimeInstallSummary {
            status: "managed_opencode_session_hook_removed".to_string(),
            output_path: path,
            install_scope: "workspace_local".to_string(),
            reason: "verified Amai-owned OpenCode plugin removed; unowned content preserved"
                .to_string(),
        }));
    }
    if client_key == "generic" {
        let path = generic_system_prompt_path(workspace_root);
        if path.is_file() {
            fs::remove_file(&path)
                .with_context(|| format!("failed to remove {}", path.display()))?;
            return Ok(Some(ClientRuntimeInstallSummary {
                status: "generic_system_prompt_removed".to_string(),
                output_path: path,
                install_scope: "manual_generated".to_string(),
                reason: "generic system prompt seed removed".to_string(),
            }));
        }
        return Ok(None);
    }
    if client_key == "openclaw" && openclaw_cli_binary().is_none() {
        return Ok(None);
    }
    if client_key != "openclaw" {
        return Ok(None);
    }
    let agent_id = openclaw_agent_id(helper_repo_root);
    if !openclaw_agent_exists(client_config_path, &agent_id)? {
        return Ok(None);
    }
    delete_openclaw_project_agent(client_config_path, &agent_id)?;
    Ok(Some(ClientRuntimeInstallSummary {
        status: "openclaw_agent_removed".to_string(),
        output_path: workspace_root.join(".openclaw"),
        install_scope: "workspace_local".to_string(),
        reason: format!("OpenClaw agent `{agent_id}` removed from user config"),
    }))
}

fn render_startup_instructions(
    workspace_root: &Path,
    helper_repo_root: &Path,
    client_display_name: &str,
    client_key: &str,
    format: &str,
) -> Result<String> {
    let body = match format {
        "hermes_compact_markdown" => {
            render_hermes_compact_startup_body(workspace_root, helper_repo_root, client_key)?
        }
        _ => render_startup_instruction_body(workspace_root, helper_repo_root, client_key)?,
    };
    match format {
        "vscode_instructions_md" => Ok(format!(
            "{STARTUP_INSTRUCTIONS_MARKER}\n---\napplyTo: \"**\"\ndescription: \"Amai continuity startup for this workspace\"\n---\n\n# Amai continuity startup ({client_display_name})\n\n{body}\n{STARTUP_INSTRUCTIONS_END_MARKER}\n"
        )),
        "cursor_rules_mdc" => Ok(format!(
            "{STARTUP_INSTRUCTIONS_MARKER}\n---\ndescription: Amai continuity startup for this workspace\nglobs: [\"**/*\"]\nalwaysApply: true\n---\n\n# Amai continuity startup ({client_display_name})\n\n{body}\n{STARTUP_INSTRUCTIONS_END_MARKER}\n"
        )),
        "codex_agents_snippet" => Ok(format!(
            "{STARTUP_INSTRUCTIONS_MARKER}\n# Amai continuity startup for Codex\n\nЭтот managed block должен жить в project `AGENTS.md`, а не в global config.\n\n{body}\n{STARTUP_INSTRUCTIONS_END_MARKER}\n"
        )),
        "hermes_compact_markdown" => Ok(format!(
            "{STARTUP_INSTRUCTIONS_MARKER}\n# Amai continuity startup ({client_display_name})\n\nЭтот managed startup должен оставаться compact contract-pointer, а не копией полного startup-law. Machine-readable startup contract остаётся source-of-truth.\n\n{body}\n{STARTUP_INSTRUCTIONS_END_MARKER}\n"
        )),
        "continue_rule_md" => Ok(format!(
            "---\nname: Amai continuity startup\nalwaysApply: true\ndescription: Restore Amai continuity before substantive work in this workspace\n---\n\n{STARTUP_INSTRUCTIONS_MARKER}\n# Amai continuity startup ({client_display_name})\n\n{body}\n{STARTUP_INSTRUCTIONS_END_MARKER}\n"
        )),
        "generic_markdown" => Ok(format!(
            "{STARTUP_INSTRUCTIONS_MARKER}\n# Amai continuity startup ({client_display_name})\n\n{body}\n{STARTUP_INSTRUCTIONS_END_MARKER}\n"
        )),
        other => Err(anyhow!(
            "unsupported startup instructions format for client {client_key}: {other}"
        )),
    }
}

fn render_hermes_compact_startup_body(
    workspace_root: &Path,
    helper_repo_root: &Path,
    client_key: &str,
) -> Result<String> {
    let (contract, startup_contract_sha256) =
        startup_contract_for_workspace(workspace_root, helper_repo_root)?;
    let tool = contract["tool"]
        .as_str()
        .ok_or_else(|| anyhow!("project_chat_startup contract is missing tool"))?;
    let namespace = contract["default_namespace"]
        .as_str()
        .ok_or_else(|| anyhow!("project_chat_startup contract is missing default_namespace"))?;
    let artifact_enforcement = &contract["artifact_enforcement"];
    let startup_contract_required_before_tool_call =
        artifact_enforcement["workspace_contract_required_before_tool_call"]
            .as_bool()
            .unwrap_or(false);
    let startup_contract_missing_or_unreadable_fail_closed =
        artifact_enforcement["missing_or_unreadable_fail_closed"]
            .as_bool()
            .unwrap_or(false);
    let startup_contract_sha256_mismatch_fail_closed =
        artifact_enforcement["sha256_mismatch_fail_closed"]
            .as_bool()
            .unwrap_or(false);
    let startup_contract_sha256_field = artifact_enforcement["workspace_contract_sha256_field"]
        .as_str()
        .unwrap_or("startup_contract_sha256");

    let tool_runtime_reconcile = &contract["tool_runtime_reconcile"];
    let reconcile_error_class = tool_runtime_reconcile["error_class"]
        .as_str()
        .unwrap_or("tool_execution_failed");
    let reconcile_error_detail_contains = tool_runtime_reconcile["error_detail_contains"]
        .as_str()
        .unwrap_or("no continuity import found for");
    let reconcile_transport_error_detail_contains =
        tool_runtime_reconcile["transport_error_detail_contains"]
            .as_str()
            .unwrap_or("Transport closed");
    let reconcile_local_cli_shell_command = tool_runtime_reconcile["local_cli"]["shell_command"]
        .as_str()
        .unwrap_or("./scripts/continuity_startup.sh");

    let runtime_state_artifact = &contract["runtime_state_artifact"];
    let runtime_state_relative_path =
        runtime_state_artifact["workspace_runtime_state_relative_path"]
            .as_str()
            .unwrap_or(".amai/continuity/project-chat-startup-state.json");
    let startup_execution_gate_field = runtime_state_artifact["startup_execution_gate_field"]
        .as_str()
        .unwrap_or("startup_execution_gate");

    let repo_root_display = workspace_root.display().to_string();
    let agent_contract_path_display = startup_agent_contract_artifact_path(workspace_root)
        .display()
        .to_string();
    let contract_path_display = startup_contract_artifact_path(workspace_root)
        .display()
        .to_string();

    Ok(format!(
        "Before every substantive reply:\n\
        1. Workspace = `{repo_root_display}`. Read compact agent contract `{agent_contract_path_display}` and startup contract `{contract_path_display}`; verify `{startup_contract_sha256_field} = \"{startup_contract_sha256}\"`, `workspace_contract_required_before_tool_call = {startup_contract_required_before_tool_call}`, `missing_or_unreadable_fail_closed = {startup_contract_missing_or_unreadable_fail_closed}`, `sha256_mismatch_fail_closed = {startup_contract_sha256_mismatch_fail_closed}`.\n\
        2. Затем вызови MCP tool `{tool}` с `repo_root = \"{repo_root_display}\"` и `namespace = \"{namespace}\"` до любого другого Amai шага.\n\
        3. Если tool вернул `{reconcile_error_class}` с detail `{reconcile_error_detail_contains}` или transport error с detail `{reconcile_transport_error_detail_contains}`, немедленно делай local reconcile: `{reconcile_local_cli_shell_command} --repo-root \"{repo_root_display}\" --namespace \"{namespace}\" --json`. Если он успешен, классифицируй случай как stale embedded MCP session и продолжай от локального startup payload без прерывания пользователя. Reconnect helper держи только как диагностический fallback: `./scripts/reconnect_local.sh --client {client_key}` или `./scripts/amai_exec.sh bootstrap reconnect --client {client_key} --yes`.\n\
        4. После любого успешного MCP startup прочитай runtime artifact `{runtime_state_relative_path}`. Если stale-success проверка находит дрейф, делай local reconcile и продолжай только от локального payload в том же сеансе; reconnect helper допустим только при повторном transport failure.\n\
        5. Obey fail-closed только по полям `{startup_execution_gate_field}`, `execctl_resume_state`, `execctl_resume_contract_summary`, `execctl_resume_obligation`, `startup_next_action`, `execctl_active_lease`. `gate_semantics_consistent` должен быть `true`; если resume требует `resume_required_return_task`, follow `startup_next_action` first. No silent drop.\n\
        6. Перед каждым содержательным ответом обновляй client-budget gate (`./scripts/client_budget_gate.sh --enforce-reply-gate`) и работай только по `reply_execution_gate`. Начинать user-visible reply можно только с exact non-empty `reply_prefix` из авторитетного источника.\n\
        7. Fallback для runtime-state inspection: `./scripts/continuity_startup_state.sh --repo-root \"{repo_root_display}\" --json`.\n\
        8. Любой fail-closed scenario сообщай как блокер и не угадывай continuity.\n"
    ))
}

fn render_startup_instruction_body(
    workspace_root: &Path,
    helper_repo_root: &Path,
    client_key: &str,
) -> Result<String> {
    let (contract, startup_contract_sha256) =
        startup_contract_for_workspace(workspace_root, helper_repo_root)?;
    let contract_path = startup_contract_artifact_path(workspace_root);
    let agent_contract_path = startup_agent_contract_artifact_path(workspace_root);
    let tool = contract["tool"]
        .as_str()
        .ok_or_else(|| anyhow!("project_chat_startup contract is missing tool"))?;
    let namespace = contract["default_namespace"]
        .as_str()
        .ok_or_else(|| anyhow!("project_chat_startup contract is missing default_namespace"))?;
    let artifact_enforcement = &contract["artifact_enforcement"];
    let _startup_contract_relative_path = artifact_enforcement["workspace_contract_relative_path"]
        .as_str()
        .ok_or_else(|| {
            anyhow!(
                "project_chat_startup contract is missing artifact_enforcement.workspace_contract_relative_path"
            )
        })?;
    let startup_contract_required_before_tool_call =
        artifact_enforcement["workspace_contract_required_before_tool_call"]
            .as_bool()
            .unwrap_or(false);
    let startup_contract_sha256_field = artifact_enforcement["workspace_contract_sha256_field"]
        .as_str()
        .unwrap_or("startup_contract_sha256");
    let startup_contract_missing_or_unreadable_fail_closed =
        artifact_enforcement["missing_or_unreadable_fail_closed"]
            .as_bool()
            .unwrap_or(false);
    let startup_contract_sha256_mismatch_fail_closed =
        artifact_enforcement["sha256_mismatch_fail_closed"]
            .as_bool()
            .unwrap_or(false);
    let tool_runtime_reconcile = &contract["tool_runtime_reconcile"];
    let reconcile_error_class = tool_runtime_reconcile["error_class"]
        .as_str()
        .unwrap_or("tool_execution_failed");
    let reconcile_error_detail_contains = tool_runtime_reconcile["error_detail_contains"]
        .as_str()
        .unwrap_or("no continuity import found for");
    let reconcile_transport_error_detail_contains =
        tool_runtime_reconcile["transport_error_detail_contains"]
            .as_str()
            .unwrap_or("Transport closed");
    let reconcile_transport_error_case_insensitive =
        tool_runtime_reconcile["transport_error_detail_case_insensitive"]
            .as_bool()
            .unwrap_or(false);
    let stale_success = &tool_runtime_reconcile["success_payload_stale_runtime_artifact"];
    let stale_success_detect_after_any_success = stale_success["detect_after_any_success"]
        .as_bool()
        .unwrap_or(false);
    let stale_success_local_cli_unavailable_blocks_report =
        stale_success["local_cli_unavailable_blocks_report"]
            .as_bool()
            .unwrap_or(false);
    let stale_success_replaces_mcp_success =
        stale_success["local_cli_success_replaces_stale_mcp_success"]
            .as_bool()
            .unwrap_or(false);
    let reconcile_local_cli_command = tool_runtime_reconcile["local_cli"]["command"]
        .as_str()
        .unwrap_or("continuity startup");
    let reconcile_local_cli_shell_command = tool_runtime_reconcile["local_cli"]["shell_command"]
        .as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| format!("cargo run -- {reconcile_local_cli_command}"));
    let reconcile_local_cli_requires_repo_root =
        tool_runtime_reconcile["local_cli"]["requires_repo_root_argument"]
            .as_bool()
            .unwrap_or(false);
    let reconcile_local_cli_requires_namespace =
        tool_runtime_reconcile["local_cli"]["requires_namespace_argument"]
            .as_bool()
            .unwrap_or(false);
    let reconcile_local_cli_json_required = tool_runtime_reconcile["local_cli"]["json_required"]
        .as_bool()
        .unwrap_or(false);
    let reconcile_local_cli_success_classification =
        tool_runtime_reconcile["local_cli_success_classification"]
            .as_str()
            .unwrap_or("stale_embedded_mcp_session");
    let reconcile_local_cli_success_replaces_mcp_failure =
        tool_runtime_reconcile["local_cli_success_replaces_mcp_failure"]
            .as_bool()
            .unwrap_or(false);
    let reconcile_local_cli_success_replaces_transport_failure =
        tool_runtime_reconcile["local_cli_success_replaces_transport_failure"]
            .as_bool()
            .unwrap_or(false);
    let reconcile_must_request_mcp_reconnect =
        tool_runtime_reconcile["must_request_mcp_reconnect_after_local_success"]
            .as_bool()
            .unwrap_or(false);
    let reconcile_same_session_continuation_allowed =
        tool_runtime_reconcile["same_session_continuation_allowed_after_local_success"]
            .as_bool()
            .unwrap_or(false);
    let reconcile_operator_action_required =
        tool_runtime_reconcile["operator_action_required_after_local_success"]
            .as_bool()
            .unwrap_or(false);
    let reconnect_helper_diagnostic_only =
        tool_runtime_reconcile["reconnect_helper_diagnostic_only_after_local_success"]
            .as_bool()
            .unwrap_or(false);
    let reconcile_must_continue_from_local_payload =
        tool_runtime_reconcile["must_continue_from_local_startup_payload"]
            .as_bool()
            .unwrap_or(false);
    let reconnect_helper_shell_relative_path =
        tool_runtime_reconcile["reconnect_helper"]["shell_helper_relative_path"]
            .as_str()
            .unwrap_or("./scripts/reconnect_local.sh");
    let reconnect_helper_bootstrap_command =
        tool_runtime_reconcile["reconnect_helper"]["bootstrap_command"]
            .as_str()
            .unwrap_or("bootstrap reconnect");
    let reconnect_helper_requires_client_argument =
        tool_runtime_reconcile["reconnect_helper"]["requires_client_argument"]
            .as_bool()
            .unwrap_or(false);
    let reconnect_helper_requires_yes_argument =
        tool_runtime_reconcile["reconnect_helper"]["requires_yes_argument"]
            .as_bool()
            .unwrap_or(false);
    let runtime_state_artifact = &contract["runtime_state_artifact"];
    let runtime_state_relative_path =
        runtime_state_artifact["workspace_runtime_state_relative_path"]
            .as_str()
            .unwrap_or(".amai/continuity/project-chat-startup-state.json");
    let runtime_state_artifact_version =
        runtime_state_artifact["workspace_runtime_state_artifact_version"]
            .as_str()
            .unwrap_or("workspace-startup-runtime-state-v4");
    let runtime_state_written_by_tool = runtime_state_artifact["written_by_tool"]
        .as_str()
        .unwrap_or("amai_continuity_startup");
    let runtime_state_source_summary_field = runtime_state_artifact["source_summary_field"]
        .as_str()
        .unwrap_or("continuity_startup_summary");
    let startup_execution_gate_field = runtime_state_artifact["startup_execution_gate_field"]
        .as_str()
        .unwrap_or("startup_execution_gate");
    let startup_execution_gate_enforcement = &contract["startup_execution_gate_enforcement"];
    let gate_must_follow_field = startup_execution_gate_enforcement["must_follow_field"]
        .as_str()
        .unwrap_or("must_follow_startup_next_action");
    let gate_unrelated_work_allowed_field =
        startup_execution_gate_enforcement["unrelated_work_allowed_field"]
            .as_str()
            .unwrap_or("unrelated_work_allowed");
    let gate_prompt_read_field =
        startup_execution_gate_enforcement["must_read_prompt_text_before_reply_field"]
            .as_str()
            .unwrap_or("must_read_prompt_text_before_reply");
    let gate_required_action_kind_field =
        startup_execution_gate_enforcement["required_action_kind_field"]
            .as_str()
            .unwrap_or("required_action_kind_when_resume_required");
    let gate_no_silent_drop_field = startup_execution_gate_enforcement["no_silent_drop_field"]
        .as_str()
        .unwrap_or("no_silent_drop");
    let gate_semantics_consistent_field = runtime_state_artifact["gate_semantics_consistent_field"]
        .as_str()
        .unwrap_or("gate_semantics_consistent");
    let gate_semantics_consistent_true_required =
        runtime_state_artifact["gate_semantics_consistent_true_required"]
            .as_bool()
            .unwrap_or(false);
    let startup_state_fallback_cli = runtime_state_artifact["inspection_fallback_cli"]["command"]
        .as_str()
        .unwrap_or("continuity startup-state");
    let startup_state_fallback_shell_command =
        runtime_state_artifact["inspection_fallback_cli"]["shell_command"]
            .as_str()
            .map(str::to_owned)
            .unwrap_or_else(|| format!("cargo run -- {startup_state_fallback_cli}"));
    let fail_closed = contract["fail_closed_conditions"]
        .as_array()
        .ok_or_else(|| anyhow!("project_chat_startup contract is missing fail_closed_conditions"))?
        .iter()
        .filter_map(Value::as_str)
        .collect::<Vec<_>>()
        .join(", ");
    contract["required_summary_fields"]
        .as_array()
        .ok_or_else(|| {
            anyhow!("project_chat_startup contract is missing required_summary_fields")
        })?;
    contract["restored_obligations"]
        .as_array()
        .ok_or_else(|| anyhow!("project_chat_startup contract is missing restored_obligations"))?;
    let resume_enforcement = &contract["resume_enforcement"];
    let resume_contract_field = resume_enforcement["contract_field"]
        .as_str()
        .ok_or_else(|| {
            anyhow!("project_chat_startup contract is missing resume_enforcement.contract_field")
        })?;
    let resume_state_field = resume_enforcement["resume_state_field"]
        .as_str()
        .ok_or_else(|| {
            anyhow!(
                "project_chat_startup contract is missing resume_enforcement.resume_state_field"
            )
        })?;
    let resume_obligation_field =
        resume_enforcement["obligation_field"]
            .as_str()
            .ok_or_else(|| {
                anyhow!(
                    "project_chat_startup contract is missing resume_enforcement.obligation_field"
                )
            })?;
    let startup_next_action_field = resume_enforcement["startup_next_action_field"]
        .as_str()
        .ok_or_else(|| {
            anyhow!(
                "project_chat_startup contract is missing resume_enforcement.startup_next_action_field"
            )
        })?;
    let active_lease_field = resume_enforcement["active_lease_field"]
        .as_str()
        .ok_or_else(|| {
            anyhow!(
                "project_chat_startup contract is missing resume_enforcement.active_lease_field"
            )
        })?;
    let active_lease_owner_state_field =
        resume_enforcement["active_lease_owner_state_field"]
            .as_str()
            .ok_or_else(|| {
                anyhow!(
                    "project_chat_startup contract is missing resume_enforcement.active_lease_owner_state_field"
                )
            })?;
    let previous_session_owner_value = resume_enforcement["previous_session_owner_value"]
        .as_str()
        .unwrap_or("previous_session_owner");
    let must_resume_before_unrelated =
        resume_enforcement["must_resume_required_return_task_before_unrelated_work"]
            .as_bool()
            .unwrap_or(false);
    let previous_session_owner_must_follow_startup_next_action =
        resume_enforcement["previous_session_owner_must_follow_startup_next_action"]
            .as_bool()
            .unwrap_or(false);
    let required_action_kind = resume_enforcement["required_action_kind_when_resume_required"]
        .as_str()
        .unwrap_or("resume_required_return_task");
    let no_silent_drop = resume_enforcement["no_silent_drop"]
        .as_bool()
        .unwrap_or(false);
    let client_budget_enforcement = &contract["live_client_budget_enforcement"];
    let client_budget_guard_command = client_budget_enforcement["guard_command"]
        .as_str()
        .unwrap_or("observe client-budget-gate");
    let client_budget_guard_shell_command = client_budget_enforcement["guard_shell_command"]
        .as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| format!("cargo run -- {client_budget_guard_command}"));
    let client_budget_guard_summary_field = client_budget_enforcement["guard_summary_field"]
        .as_str()
        .unwrap_or("client_budget_guard");
    let client_budget_reply_execution_gate_field =
        client_budget_enforcement["reply_execution_gate_field"]
            .as_str()
            .unwrap_or("reply_execution_gate");
    let client_budget_reply_execution_gate_version =
        client_budget_enforcement["reply_execution_gate_version"]
            .as_str()
            .unwrap_or("client-reply-budget-gate-v1");
    let client_budget_reply_prefix_field = client_budget_enforcement["reply_prefix_field"]
        .as_str()
        .unwrap_or("reply_prefix");
    let client_budget_reply_prefix_enforcement_flag =
        client_budget_enforcement["reply_prefix_enforcement_flag"]
            .as_str()
            .unwrap_or("--enforce-online-reply-prefix");
    let client_budget_required_reply_prefix_source =
        client_budget_enforcement["required_reply_prefix_source"]
            .as_str()
            .unwrap_or("disabled_by_project_policy");
    let client_budget_required_reply_prefix_non_empty =
        client_budget_enforcement["required_reply_prefix_non_empty"]
            .as_bool()
            .unwrap_or(true);
    let client_budget_reply_prefix_preflight_blocks_substantive_reply =
        client_budget_enforcement["reply_prefix_preflight_blocks_substantive_reply"]
            .as_bool()
            .unwrap_or(true);
    let client_budget_output_prefix_enforcement_mode =
        client_budget_enforcement["output_prefix_enforcement_mode"]
            .as_str()
            .unwrap_or("disabled_by_project_policy");
    let client_budget_output_prefix_host_enforced =
        client_budget_enforcement["output_prefix_host_enforced"]
            .as_bool()
            .unwrap_or(false);
    let client_budget_reply_budget_mode_field =
        client_budget_enforcement["reply_budget_mode_field"]
            .as_str()
            .unwrap_or("reply_budget_mode");
    let client_budget_reply_budget_contract_field =
        client_budget_enforcement["reply_budget_contract_field"]
            .as_str()
            .unwrap_or("reply_budget_contract");
    let client_budget_compact_reply_mode_value =
        client_budget_enforcement["compact_reply_mode_value"]
            .as_str()
            .unwrap_or(working_state::CLIENT_REPLY_BUDGET_MODE_COMPACT_HIGH_SIGNAL);
    let client_budget_compact_reply_contract_version =
        client_budget_enforcement["compact_reply_contract_version"]
            .as_str()
            .unwrap_or(working_state::CLIENT_REPLY_BUDGET_CONTRACT_VERSION);
    let client_budget_guard_enforcement_flag = client_budget_enforcement["guard_enforcement_flag"]
        .as_str()
        .unwrap_or("--enforce-reply-gate");
    let client_budget_guard_enforcement_exit_on_blocking =
        client_budget_enforcement["guard_enforcement_exit_on_blocking"]
            .as_bool()
            .unwrap_or(true);
    let client_budget_compact_diagnostics_command =
        client_budget_enforcement["compact_diagnostics_command"]
            .as_str()
            .unwrap_or("observe client-budget-root-cause");
    let client_budget_compact_diagnostics_shell_command =
        client_budget_enforcement["compact_diagnostics_shell_command"]
            .as_str()
            .map(str::to_owned)
            .unwrap_or_else(|| format!("cargo run -- {client_budget_compact_diagnostics_command}"));
    let client_budget_prefer_compact_diagnostics =
        client_budget_enforcement["must_prefer_compact_diagnostics_over_full_snapshot"]
            .as_bool()
            .unwrap_or(false);
    let client_budget_must_check_before_each_reply =
        client_budget_enforcement["must_check_before_each_substantive_reply"]
            .as_bool()
            .unwrap_or(false);
    let client_budget_continuity_write_exempt_from_reply_guard =
        client_budget_enforcement["continuity_write_exempt_from_reply_guard"]
            .as_bool()
            .unwrap_or(false);
    let client_budget_continuity_write_required_before_rotate =
        client_budget_enforcement["continuity_write_required_before_rotate"]
            .as_bool()
            .unwrap_or(false);
    let client_budget_continuity_write_operations =
        client_budget_enforcement["continuity_write_operations"]
            .as_array()
            .map(|values| {
                values
                    .iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "continuity handoff".to_string());
    let client_budget_max_guard_age_seconds = client_budget_enforcement["max_guard_age_seconds"]
        .as_u64()
        .unwrap_or(10);
    let client_budget_stale_guard_requires_refresh =
        client_budget_enforcement["stale_guard_requires_refresh"]
            .as_bool()
            .unwrap_or(false);
    let client_budget_rotate_now_field = client_budget_enforcement["rotate_now_field"]
        .as_str()
        .unwrap_or("should_rotate_chat_now");
    let client_budget_status_label_field = client_budget_enforcement["status_label_field"]
        .as_str()
        .unwrap_or("status_label");
    let client_budget_rotate_status_labels = client_budget_enforcement["rotate_status_labels"]
        .as_array()
        .map(|values| {
            values
                .iter()
                .filter_map(Value::as_str)
                .map(|value| client_turn_pressure_display_status_label(value, true))
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect::<Vec<_>>()
                .join(", ")
        })
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| CLIENT_TURN_PRESSURE_ROTATE_STATUS_LABELS.join(", "));
    let client_budget_save_handoff_before_rotate =
        client_budget_enforcement["save_handoff_before_rotate"]
            .as_bool()
            .unwrap_or(false);
    let client_budget_fresh_chat_requires_startup =
        client_budget_enforcement["fresh_chat_requires_continuity_startup"]
            .as_bool()
            .unwrap_or(false);
    let client_budget_full_scale_truth_required =
        client_budget_enforcement["full_scale_client_truth_required"]
            .as_bool()
            .unwrap_or(false);
    let client_budget_reply_blocking_removed = client_budget_enforcement["reply_blocking_removed"]
        .as_bool()
        .unwrap_or(false);
    let client_budget_tool_turn_blocking_removed =
        client_budget_enforcement["tool_turn_blocking_removed"]
            .as_bool()
            .unwrap_or(false);
    let _client_budget_blocking_reply_contract_field =
        client_budget_enforcement["blocking_reply_contract_field"]
            .as_str()
            .unwrap_or("blocking_reply_contract");
    let _client_budget_blocking_reply_contract_version =
        client_budget_enforcement["blocking_reply_contract_version"]
            .as_str()
            .unwrap_or(working_state::CLIENT_BUDGET_BLOCKING_REPLY_CONTRACT_VERSION);
    let _client_budget_blocking_reply_response_kind =
        client_budget_enforcement["blocking_reply_response_kind"]
            .as_str()
            .unwrap_or(working_state::CLIENT_BUDGET_BLOCKING_REPLY_RESPONSE_KIND);
    let _client_budget_blocking_reply_max_sentences =
        client_budget_enforcement["blocking_reply_max_sentences"]
            .as_u64()
            .unwrap_or(working_state::CLIENT_BUDGET_BLOCKING_REPLY_MAX_SENTENCES);
    let client_budget_blocking_reply_must_avoid_substantive_work =
        client_budget_enforcement["blocking_reply_must_avoid_substantive_work"]
            .as_bool()
            .unwrap_or(true);
    let client_budget_blocking_reply_must_use_action_bundle_operator_flow =
        client_budget_enforcement["blocking_reply_must_use_action_bundle_operator_flow"]
            .as_bool()
            .unwrap_or(true);
    let _client_budget_blocking_reply_template =
        client_budget_enforcement["blocking_reply_template"]
            .as_str()
            .unwrap_or(working_state::CLIENT_BUDGET_BLOCKING_REPLY_TEMPLATE);
    let client_budget_target_control = &client_budget_enforcement["target_control"];
    let client_budget_target_command_pattern =
        client_budget_target_control["exact_chat_command_pattern"]
            .as_str()
            .map(str::to_string)
            .unwrap_or_else(continuity::client_budget_target_chat_command_pattern);
    let _client_budget_target_allowed_percents =
        client_budget_target_control["allowed_target_percents"]
            .as_array()
            .map(|values| {
                values
                    .iter()
                    .filter_map(Value::as_u64)
                    .map(|value| value.to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| {
                continuity::allowed_client_budget_target_values()
                    .into_iter()
                    .map(|value| value.to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            });
    let client_budget_target_cli_command = client_budget_target_control["cli_command"]
        .as_str()
        .unwrap_or("continuity client-budget-target");
    let client_budget_target_shell_command = client_budget_target_control["shell_command"]
        .as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| format!("cargo run -- {client_budget_target_cli_command}"));
    let client_budget_target_percent_argument = client_budget_target_control["percent_argument"]
        .as_str()
        .unwrap_or("--percent");
    let client_budget_target_namespace_argument =
        client_budget_target_control["namespace_argument"]
            .as_str()
            .unwrap_or("--namespace");
    let client_budget_target_repo_root_argument_required =
        client_budget_target_control["repo_root_argument_required"]
            .as_bool()
            .unwrap_or(true);
    let client_budget_target_switch_immediately =
        client_budget_target_control["switch_immediately_on_exact_chat_command"]
            .as_bool()
            .unwrap_or(true);
    let client_budget_target_reply_with_confirmation =
        client_budget_target_control["reply_with_confirmation_after_switch"]
            .as_bool()
            .unwrap_or(true);
    let client_budget_target_example_command = continuity::client_budget_target_chat_command(50);
    let client_budget_max_guard_age_seconds_text = client_budget_max_guard_age_seconds.to_string();
    let client_budget_stale_guard_requires_refresh_text =
        if client_budget_stale_guard_requires_refresh {
            "true"
        } else {
            "false"
        };
    let client_budget_save_handoff_before_rotate_text = if client_budget_save_handoff_before_rotate
    {
        "true"
    } else {
        "false"
    };
    let client_budget_fresh_chat_requires_startup_text =
        if client_budget_fresh_chat_requires_startup {
            "true"
        } else {
            "false"
        };
    let _client_budget_blocking_reply_must_avoid_substantive_work_text =
        if client_budget_blocking_reply_must_avoid_substantive_work {
            "true"
        } else {
            "false"
        };
    let _client_budget_blocking_reply_must_use_action_bundle_operator_flow_text =
        if client_budget_blocking_reply_must_use_action_bundle_operator_flow {
            "true"
        } else {
            "false"
        };
    let client_budget_target_repo_root_argument_required_text =
        if client_budget_target_repo_root_argument_required {
            "true"
        } else {
            "false"
        };
    let client_budget_target_switch_immediately_text = if client_budget_target_switch_immediately {
        "true"
    } else {
        "false"
    };
    let client_budget_target_reply_with_confirmation_text =
        if client_budget_target_reply_with_confirmation {
            "true"
        } else {
            "false"
        };
    let client_budget_full_scale_truth_required_text = if client_budget_full_scale_truth_required {
        "true"
    } else {
        "false"
    };
    let client_budget_reply_blocking_removed_text = if client_budget_reply_blocking_removed {
        "true"
    } else {
        "false"
    };
    let client_budget_tool_turn_blocking_removed_text = if client_budget_tool_turn_blocking_removed
    {
        "true"
    } else {
        "false"
    };
    let startup_contract_required_before_tool_call_text =
        if startup_contract_required_before_tool_call {
            "true"
        } else {
            "false"
        };
    let startup_contract_missing_or_unreadable_fail_closed_text =
        if startup_contract_missing_or_unreadable_fail_closed {
            "true"
        } else {
            "false"
        };
    let startup_contract_sha256_mismatch_fail_closed_text =
        if startup_contract_sha256_mismatch_fail_closed {
            "true"
        } else {
            "false"
        };
    let gate_semantics_consistent_true_required_text = if gate_semantics_consistent_true_required {
        "true"
    } else {
        "false"
    };
    let must_resume_before_unrelated_text = if must_resume_before_unrelated {
        "true"
    } else {
        "false"
    };
    let previous_session_owner_must_follow_startup_next_action_text =
        if previous_session_owner_must_follow_startup_next_action {
            "true"
        } else {
            "false"
        };
    let no_silent_drop_text = if no_silent_drop { "true" } else { "false" };
    let client_budget_must_check_before_each_reply_text =
        if client_budget_must_check_before_each_reply {
            "true"
        } else {
            "false"
        };
    let client_budget_guard_enforcement_exit_on_blocking_text =
        if client_budget_guard_enforcement_exit_on_blocking {
            "true"
        } else {
            "false"
        };
    let client_budget_continuity_write_exempt_from_reply_guard_text =
        if client_budget_continuity_write_exempt_from_reply_guard {
            "true"
        } else {
            "false"
        };
    let client_budget_continuity_write_required_before_rotate_text =
        if client_budget_continuity_write_required_before_rotate {
            "true"
        } else {
            "false"
        };
    let client_budget_prefer_compact_diagnostics_text = if client_budget_prefer_compact_diagnostics
    {
        "true"
    } else {
        "false"
    };
    let repo_root_display = workspace_root.display().to_string();
    let contract_path_display = contract_path.display().to_string();
    let agent_contract_path_display = agent_contract_path.display().to_string();
    let _startup_agent_contract_relative_path =
        ".amai/onboarding/project-chat-startup-agent-contract.json";
    let reconnect_shell_command = if helper_repo_root != workspace_root {
        let helper = helper_repo_root.display();
        if reconnect_helper_requires_client_argument {
            format!(
                "{reconnect_helper_shell_relative_path} --client {client_key} --cwd {} --workspace-root {} --yes",
                helper,
                workspace_root.display()
            )
        } else {
            format!(
                "{reconnect_helper_shell_relative_path} --cwd {} --workspace-root {} --yes",
                helper,
                workspace_root.display()
            )
        }
    } else if reconnect_helper_requires_client_argument {
        format!("{reconnect_helper_shell_relative_path} --client {client_key}")
    } else {
        reconnect_helper_shell_relative_path.to_string()
    };
    let reconnect_bootstrap_command = if helper_repo_root != workspace_root {
        let helper_exec = helper_repo_root.join("scripts/amai_exec.sh");
        if reconnect_helper_requires_client_argument {
            format!(
                "{} {} --client {client_key} --cwd {} --workspace-root {} --yes",
                helper_exec.display(),
                reconnect_helper_bootstrap_command,
                helper_repo_root.display(),
                workspace_root.display()
            )
        } else {
            format!(
                "{} {} --cwd {} --workspace-root {} --yes",
                helper_exec.display(),
                reconnect_helper_bootstrap_command,
                helper_repo_root.display(),
                workspace_root.display()
            )
        }
    } else if reconnect_helper_requires_client_argument {
        if reconnect_helper_requires_yes_argument {
            format!(
                "./scripts/amai_exec.sh {reconnect_helper_bootstrap_command} --client {client_key} --yes"
            )
        } else {
            format!(
                "./scripts/amai_exec.sh {reconnect_helper_bootstrap_command} --client {client_key}"
            )
        }
    } else if reconnect_helper_requires_yes_argument {
        format!("./scripts/amai_exec.sh {reconnect_helper_bootstrap_command} --yes")
    } else {
        format!("./scripts/amai_exec.sh {reconnect_helper_bootstrap_command}")
    };
    let reconcile_transport_error_case_insensitive_text =
        if reconcile_transport_error_case_insensitive {
            "true"
        } else {
            "false"
        };
    let stale_success_detect_after_any_success_text = if stale_success_detect_after_any_success {
        "true"
    } else {
        "false"
    };
    let stale_success_local_cli_unavailable_blocks_report_text =
        if stale_success_local_cli_unavailable_blocks_report {
            "true"
        } else {
            "false"
        };
    let stale_success_replaces_mcp_success_text = if stale_success_replaces_mcp_success {
        "true"
    } else {
        "false"
    };
    let reconcile_local_cli_success_replaces_transport_failure_text =
        if reconcile_local_cli_success_replaces_transport_failure {
            "true"
        } else {
            "false"
        };
    let client_budget_required_reply_prefix_non_empty_text =
        if client_budget_required_reply_prefix_non_empty {
            "true"
        } else {
            "false"
        };
    let client_budget_reply_prefix_preflight_blocks_substantive_reply_text =
        if client_budget_reply_prefix_preflight_blocks_substantive_reply {
            "true"
        } else {
            "false"
        };
    let client_budget_output_prefix_host_enforced_text =
        if client_budget_output_prefix_host_enforced {
            "true"
        } else {
            "false"
        };
    let client_budget_prefix_preflight_instruction =
        if !client_budget_required_reply_prefix_non_empty
            && !client_budget_reply_prefix_preflight_blocks_substantive_reply
            && client_budget_required_reply_prefix_source == "disabled_by_project_policy"
            && client_budget_output_prefix_enforcement_mode == "disabled_by_project_policy"
        {
            format!(
                "KPI/reply prefix сейчас отключён как обязательный startup-law; `{client_budget_reply_prefix_enforcement_flag}` остаётся diagnostic helper, а не report/reply blocker (`required_reply_prefix_source = {client_budget_required_reply_prefix_source}`, `required_reply_prefix_non_empty = {client_budget_required_reply_prefix_non_empty_text}`, `reply_prefix_preflight_blocks_substantive_reply = {client_budget_reply_prefix_preflight_blocks_substantive_reply_text}`, `output_prefix_enforcement_mode = {client_budget_output_prefix_enforcement_mode}`, `output_prefix_host_enforced = {client_budget_output_prefix_host_enforced_text}`)."
            )
        } else {
            format!(
                "Prefix preflight: `{client_budget_reply_prefix_enforcement_flag}` (`required_reply_prefix_source = {client_budget_required_reply_prefix_source}`, `required_reply_prefix_non_empty = {client_budget_required_reply_prefix_non_empty_text}`, `reply_prefix_preflight_blocks_substantive_reply = {client_budget_reply_prefix_preflight_blocks_substantive_reply_text}`, `output_prefix_enforcement_mode = {client_budget_output_prefix_enforcement_mode}`, `output_prefix_host_enforced = {client_budget_output_prefix_host_enforced_text}`)."
            )
        };
    let client_budget_reply_prefix_instruction = if !client_budget_required_reply_prefix_non_empty
        && !client_budget_reply_prefix_preflight_blocks_substantive_reply
        && client_budget_required_reply_prefix_source == "disabled_by_project_policy"
        && client_budget_output_prefix_enforcement_mode == "disabled_by_project_policy"
    {
        format!(
            "7. Gate version pinned: `{client_budget_reply_execution_gate_version}`. Поле `{client_budget_reply_execution_gate_field}.{client_budget_reply_prefix_field}` может по-прежнему materialize-иться для диагностики, но начинать user-visible reply с KPI-prefix больше не требуется и fail-closed preflight по нему отключён. Если `{client_budget_reply_budget_mode_field} == \"{client_budget_compact_reply_mode_value}\"`, отвечай по `{client_budget_reply_budget_contract_field}` с `contract_version = \"{client_budget_compact_reply_contract_version}\"`: direct answer first, no unrequested recap, no repeated known context, keep only changed facts, prefer patch/result over narration when coding, preserve truthfulness/technical accuracy, disclose unknowns instead of guessing. Target switch: matching `{client_budget_target_command_pattern}` -> `{client_budget_target_shell_command} --repo-root \"{repo_root_display}\" {client_budget_target_namespace_argument} \"{namespace}\" {client_budget_target_percent_argument} N` (`repo_root_argument_required = {client_budget_target_repo_root_argument_required_text}`, `switch_immediately_on_exact_chat_command = {client_budget_target_switch_immediately_text}`, `reply_with_confirmation_after_switch = {client_budget_target_reply_with_confirmation_text}`). Пример exact chat-команды: `{client_budget_target_example_command}`."
        )
    } else {
        format!(
            "7. Gate version pinned: `{client_budget_reply_execution_gate_version}`. Начинать user-visible reply можно только если `{client_budget_reply_execution_gate_field}.{client_budget_reply_prefix_field}` не пустой и источник равен `{client_budget_required_reply_prefix_source}`; иначе сначала нужен `{client_budget_reply_prefix_enforcement_flag}`. Если `{client_budget_reply_budget_mode_field} == \"{client_budget_compact_reply_mode_value}\"`, отвечай по `{client_budget_reply_budget_contract_field}` с `contract_version = \"{client_budget_compact_reply_contract_version}\"`: direct answer first, no unrequested recap, no repeated known context, keep only changed facts, prefer patch/result over narration when coding, preserve truthfulness/technical accuracy, disclose unknowns instead of guessing. Target switch: matching `{client_budget_target_command_pattern}` -> `{client_budget_target_shell_command} --repo-root \"{repo_root_display}\" {client_budget_target_namespace_argument} \"{namespace}\" {client_budget_target_percent_argument} N` (`repo_root_argument_required = {client_budget_target_repo_root_argument_required_text}`, `switch_immediately_on_exact_chat_command = {client_budget_target_switch_immediately_text}`, `reply_with_confirmation_after_switch = {client_budget_target_reply_with_confirmation_text}`). Пример exact chat-команды: `{client_budget_target_example_command}`."
        )
    };

    let instructions = [
        "Перед первым содержательным ответом в новом или resumed чате и дальше перед каждым следующим содержательным ответом:".to_string(),
        format!(
            "1. Workspace = `{repo_root_display}`. Прочитай compact agent contract `{agent_contract_path_display}` и machine-readable startup contract `{contract_path_display}`; startup contract остаётся pinned source-of-truth. До MCP tool call проверь `{startup_contract_sha256_field} = \"{startup_contract_sha256}\"`, `workspace_contract_required_before_tool_call = {startup_contract_required_before_tool_call_text}`, `missing_or_unreadable_fail_closed = {startup_contract_missing_or_unreadable_fail_closed_text}`, `sha256_mismatch_fail_closed = {startup_contract_sha256_mismatch_fail_closed_text}`."
        ),
        format!(
            "2. Затем вызови MCP tool `{tool}` с `repo_root = \"{repo_root_display}\"` и `namespace = \"{namespace}\"`; `project` передавай только при exact binding по repo_root. До `continuity_startup_summary` не переходи к `amai_context_pack`. При `{reconcile_error_class}` с detail `{reconcile_error_detail_contains}` или transport `{reconcile_transport_error_detail_contains}` (`transport_error_detail_case_insensitive = {reconcile_transport_error_case_insensitive_text}`) запускай `{reconcile_local_cli_shell_command} --repo-root \"{repo_root_display}\" --namespace \"{namespace}\" --json` (`requires_repo_root_argument = {reconcile_local_cli_requires_repo_root}`, `requires_namespace_argument = {reconcile_local_cli_requires_namespace}`, `json_required = {reconcile_local_cli_json_required}`). Если local CLI startup succeeds, классифицируй как `{reconcile_local_cli_success_classification}` (`local_cli_success_replaces_mcp_failure = {reconcile_local_cli_success_replaces_mcp_failure}`, `local_cli_success_replaces_transport_failure = {reconcile_local_cli_success_replaces_transport_failure_text}`, `same_session_continuation_allowed_after_local_success = {reconcile_same_session_continuation_allowed}`, `operator_action_required_after_local_success = {reconcile_operator_action_required}`, `must_request_mcp_reconnect_after_local_success = {reconcile_must_request_mcp_reconnect}`, `reconnect_helper_diagnostic_only_after_local_success = {reconnect_helper_diagnostic_only}`, `must_continue_from_local_startup_payload = {reconcile_must_continue_from_local_payload}`), продолжай от локального payload без прерывания пользователя. Reconnect helper `{reconnect_shell_command}` или `{reconnect_bootstrap_command}` держи только как диагностический fallback, если transport остаётся сломанным или следующий MCP startup снова не self-heal-ится. Если оба пути провалились, continuity unavailable."
        ),
        format!(
            "3. После startup проверь runtime artifact `{runtime_state_relative_path}`: `workspace_runtime_state_artifact_version` должен быть `{runtime_state_artifact_version}`, его пишет `{runtime_state_written_by_tool}`, он обязан нести `{runtime_state_source_summary_field}`. Fallback: `{startup_state_fallback_shell_command} --repo-root \"{repo_root_display}\" --json`. Stale-success guard (`detect_after_any_success = {stale_success_detect_after_any_success_text}`, `local_cli_unavailable_blocks_report = {stale_success_local_cli_unavailable_blocks_report_text}`, `local_cli_success_replaces_stale_mcp_success = {stale_success_replaces_mcp_success_text}`): при SHA/`agent_workflow_guard`/`workflow_promotion_state`/event-match/`gate_semantics_consistent` drift = `stale_embedded_mcp_session`; use local payload in the same session and не требуй reconnect как нормальный шаг. Reconnect helper остаётся только diagnostic fallback для повторного transport/runtime failure."
        ),
        format!(
            "4. В runtime artifact смотри только `{startup_execution_gate_field}`, `{resume_state_field}`, `{resume_contract_field}`, `{resume_obligation_field}`, `{startup_next_action_field}`, `{active_lease_field}`. Restore бери из `required_summary_fields`, obligations из `restored_obligations`. Fail-closed, если `{gate_semantics_consistent_field} != true` (`gate_semantics_consistent_true_required = {gate_semantics_consistent_true_required_text}`), `{startup_execution_gate_field}.{gate_must_follow_field} != true`, `{startup_execution_gate_field}.{gate_unrelated_work_allowed_field} != false`, `{startup_execution_gate_field}.{gate_prompt_read_field} != true` или `{startup_execution_gate_field}.{gate_no_silent_drop_field} != true`."
        ),
        format!(
            "5. Resume law: если `{startup_execution_gate_field}.{gate_required_action_kind_field} == \"{required_action_kind}\"`, `{startup_next_action_field}.action_kind == \"{required_action_kind}\"` (`must_resume_required_return_task_before_unrelated_work = {must_resume_before_unrelated_text}`) или `{active_lease_field}.{active_lease_owner_state_field} == \"{previous_session_owner_value}\"` (`previous_session_owner_must_follow_startup_next_action = {previous_session_owner_must_follow_startup_next_action_text}`), follow startup_next_action first. `no_silent_drop = {no_silent_drop_text}`. Для resume смотри `execctl_active_lease_summary`, `required_return_task`, `required_task_set`, `required_task_set_summary`, `project_task_tree`, `project_task_tree_summary`, `project_task_ledger`, `project_task_ledger_summary`."
        ),
        "5a. Если пользователь явно переключил задачу, это новый active workline немедленно: сначала materialize `continuity_handoff` для новой линии, затем продолжай только от неё; старую незавершённую линию, если она ещё не закрыта, паркуй в `pending_return_queue`, не продолжай её по инерции и не проси пользователя повторять указание."
            .to_string(),
        "5b. Agent workflow guard: `agent_workflow_guard.guard_version = \"agent-workflow-guard-v2\"`; `workflow_promotion_state.source_event_match = true` + fresh `workflow_promotion_event_id`; external refs official/primary + local corroboration; mandatory cycle `analysis -> plan -> team_critique -> implementation -> team_verification -> fix -> reverify -> final_audit -> report`; analysis covers `user_goal`, `requirements`, `constraints`, `existing_code`, `dependencies`, `risks`, `done_criteria`, `verification_method`; every plan item needs `goal`, `expected_result`, `risks`, `verification_method`, `completion_criteria`; team roles: `architect`, `senior_developer`, `tester`, `security_engineer`, `devops_if_applicable`, `skeptic`; implementation waits for `согласовано, замечаний нет`; per-item verification waits for `недостатков не найдено`; unresolved issues force return to analysis/plan/implementation as appropriate; signoff: `./scripts/provision_specialist_signoff_trust.sh`, `./scripts/materialize_specialist_signoff.sh`, `./scripts/proof_workflow_before_report.sh`, `./scripts/proof_before_report.sh`, `./scripts/proof_specialist_signoff.sh`; subagents/specialists: only explicit local-or-allowed contour; language en."
            .to_string(),
        format!(
            "6. Перед каждым содержательным ответом обновляй guard `{client_budget_guard_shell_command}` и работай только по `{client_budget_guard_summary_field}.{client_budget_reply_execution_gate_field}`. `must_check_before_each_substantive_reply = {client_budget_must_check_before_each_reply_text}`; stale старше `{client_budget_max_guard_age_seconds_text}` секунд запрещён (`stale_guard_requires_refresh = {client_budget_stale_guard_requires_refresh_text}`). Enforce `{client_budget_guard_enforcement_flag}` (`guard_enforcement_exit_on_blocking = {client_budget_guard_enforcement_exit_on_blocking_text}`). {client_budget_prefix_preflight_instruction} Amai continuity writes ({client_budget_continuity_write_operations}) exempt: `continuity_write_exempt_from_reply_guard = {client_budget_continuity_write_exempt_from_reply_guard_text}`; before rotate: `continuity_write_required_before_rotate = {client_budget_continuity_write_required_before_rotate_text}`. Root-cause first: `{client_budget_compact_diagnostics_shell_command}`; `must_prefer_compact_diagnostics_over_full_snapshot = {client_budget_prefer_compact_diagnostics_text}`."
        ),
        client_budget_reply_prefix_instruction,
        format!(
            "8. Client-budget blocked reply mechanism removed: `reply_blocking_removed = {client_budget_reply_blocking_removed_text}`; `tool_turn_blocking_removed = {client_budget_tool_turn_blocking_removed_text}`. Rotate/wait/`{client_budget_rotate_now_field}`/`{client_budget_status_label_field}` in current normalized same-thread advisory labels [{client_budget_rotate_status_labels}], `same_meter_pure_burn_turn_active`, `must_avoid_new_tool_turn_without_specific_delta_goal` or `max_tool_roundtrips_soft = 0` are only advisory/compact pressure signal. This is a non-binding human-readable snapshot канонического shared advisory source. User-visible blocked wait template использовать запрещено; `amai_context_pack`, continuity write и другие Amai tools не блокируй из-за этих полей. `save_handoff_before_rotate = {client_budget_save_handoff_before_rotate_text}`, `fresh_chat_requires_continuity_startup = {client_budget_fresh_chat_requires_startup_text}`."
        ),
        format!(
            "9. Не подменяй полную клиентскую шкалу внутренним Amai-slice: `full_scale_client_truth_required = {client_budget_full_scale_truth_required_text}`. Любой fail-closed scenario ({fail_closed}) сообщай как блокер и не угадывай continuity."
        ),
    ]
    .join("\n");

    Ok(instructions)
}

fn render_startup_contract_artifact(
    workspace_root: &Path,
    helper_repo_root: &Path,
) -> Result<(String, String)> {
    let (contract, startup_contract_sha256) =
        startup_contract_for_workspace(workspace_root, helper_repo_root)?;
    let tool = contract["tool"]
        .as_str()
        .ok_or_else(|| anyhow!("project_chat_startup contract is missing tool"))?;
    let namespace = contract["default_namespace"]
        .as_str()
        .ok_or_else(|| anyhow!("project_chat_startup contract is missing default_namespace"))?;
    let payload = json!({
        "artifact_version": "workspace-startup-contract-v1",
        "contract_kind": "project_chat_startup",
        "repo_root": workspace_root.display().to_string(),
        "default_namespace": namespace,
        "startup_contract_sha256": startup_contract_sha256,
        "startup_contract_sha256_scope": "startup_contract object only",
        "tool": tool,
        "recommended_startup_call": {
            "tool": tool,
            "arguments": {
                "repo_root": workspace_root.display().to_string(),
                "namespace": namespace
            },
            "project_argument_rule": "pass project when already known, otherwise require exact binding by repo_root"
        },
        "startup_contract": contract
    });
    let content =
        serde_json::to_string(&payload).context("failed to serialize startup contract artifact")?;
    Ok((content, startup_contract_sha256))
}

fn render_startup_agent_contract_artifact(
    workspace_root: &Path,
    helper_repo_root: &Path,
) -> Result<String> {
    let (contract, startup_contract_sha256) =
        startup_contract_for_workspace(workspace_root, helper_repo_root)?;
    let tool = contract["tool"]
        .as_str()
        .ok_or_else(|| anyhow!("project_chat_startup contract is missing tool"))?;
    let namespace = contract["default_namespace"]
        .as_str()
        .ok_or_else(|| anyhow!("project_chat_startup contract is missing default_namespace"))?;
    let payload = json!({
        "artifact_version": "workspace-startup-agent-contract-v1",
        "contract_kind": "project_chat_startup_agent_read",
        "repo_root": workspace_root.display().to_string(),
        "default_namespace": namespace,
        "tool": tool,
        "full_startup_contract_relative_path": ".amai/onboarding/project-chat-startup-contract.json",
        "full_startup_contract_sha256": startup_contract_sha256,
        "recommended_startup_call": {
            "tool": tool,
            "arguments": {
                "repo_root": workspace_root.display().to_string(),
                "namespace": namespace
            }
        },
        "runtime_state_artifact": {
            "workspace_runtime_state_relative_path": contract["runtime_state_artifact"]["workspace_runtime_state_relative_path"].clone(),
            "workspace_runtime_state_artifact_version": contract["runtime_state_artifact"]["workspace_runtime_state_artifact_version"].clone(),
            "source_summary_field": contract["runtime_state_artifact"]["source_summary_field"].clone(),
            "startup_execution_gate_field": contract["runtime_state_artifact"]["startup_execution_gate_field"].clone(),
            "gate_semantics_consistent_field": contract["runtime_state_artifact"]["gate_semantics_consistent_field"].clone(),
            "written_by_tool": contract["runtime_state_artifact"]["written_by_tool"].clone(),
            "inspection_fallback_cli_command": contract["runtime_state_artifact"]["inspection_fallback_cli"]["command"].clone(),
            "inspection_fallback_cli_shell_command": contract["runtime_state_artifact"]["inspection_fallback_cli"]["shell_command"].clone()
        },
        "agent_workflow_guard": contract["agent_workflow_guard"].clone(),
        "required_summary_fields": contract["required_summary_fields"].clone(),
        "restored_obligations": contract["restored_obligations"].clone(),
        "compact_runtime_pointers": {
            "resume_state_field": contract["resume_enforcement"]["resume_state_field"].clone(),
            "resume_contract_field": contract["resume_enforcement"]["contract_field"].clone(),
            "resume_obligation_field": contract["resume_enforcement"]["obligation_field"].clone(),
            "startup_next_action_field": contract["resume_enforcement"]["startup_next_action_field"].clone(),
            "active_lease_field": contract["resume_enforcement"]["active_lease_field"].clone(),
            "previous_session_owner_value": contract["resume_enforcement"]["previous_session_owner_value"].clone(),
            "required_action_kind_when_resume_required": contract["resume_enforcement"]["required_action_kind_when_resume_required"].clone(),
            "reconcile_local_cli_shell_command": contract["tool_runtime_reconcile"]["local_cli"]["shell_command"].clone(),
            "stale_success_detect_after_any_success": contract["tool_runtime_reconcile"]["success_payload_stale_runtime_artifact"]["detect_after_any_success"].clone(),
            "stale_success_conditions": contract["tool_runtime_reconcile"]["success_payload_stale_runtime_artifact"]["stale_conditions"].clone(),
            "stale_success_local_cli_reconcile_required": contract["tool_runtime_reconcile"]["success_payload_stale_runtime_artifact"]["local_cli_reconcile_required"].clone(),
            "stale_success_local_cli_unavailable_blocks_report": contract["tool_runtime_reconcile"]["success_payload_stale_runtime_artifact"]["local_cli_unavailable_blocks_report"].clone(),
            "stale_success_replaces_mcp_success": contract["tool_runtime_reconcile"]["success_payload_stale_runtime_artifact"]["local_cli_success_replaces_stale_mcp_success"].clone(),
            "guard_command": contract["live_client_budget_enforcement"]["guard_command"].clone(),
            "guard_shell_command": contract["live_client_budget_enforcement"]["guard_shell_command"].clone(),
            "compact_diagnostics_command": contract["live_client_budget_enforcement"]["compact_diagnostics_command"].clone(),
            "compact_diagnostics_shell_command": contract["live_client_budget_enforcement"]["compact_diagnostics_shell_command"].clone(),
            "startup_state_fallback_shell_command": contract["runtime_state_artifact"]["inspection_fallback_cli"]["shell_command"].clone(),
            "guard_enforcement_flag": contract["live_client_budget_enforcement"]["guard_enforcement_flag"].clone(),
            "reply_execution_gate_field": contract["live_client_budget_enforcement"]["reply_execution_gate_field"].clone(),
            "reply_prefix_field": contract["live_client_budget_enforcement"]["reply_prefix_field"].clone(),
            "reply_prefix_enforcement_flag": contract["live_client_budget_enforcement"]["reply_prefix_enforcement_flag"].clone(),
            "required_reply_prefix_source": contract["live_client_budget_enforcement"]["required_reply_prefix_source"].clone(),
            "compact_reply_mode_value": contract["live_client_budget_enforcement"]["compact_reply_mode_value"].clone(),
            "blocking_reply_contract_field": contract["live_client_budget_enforcement"]["blocking_reply_contract_field"].clone(),
            "blocking_reply_template": contract["live_client_budget_enforcement"]["blocking_reply_template"].clone(),
            "client_budget_target_exact_chat_command_pattern": contract["live_client_budget_enforcement"]["target_control"]["exact_chat_command_pattern"].clone(),
            "client_budget_target_allowed_percents": contract["live_client_budget_enforcement"]["target_control"]["allowed_target_percents"].clone(),
            "client_budget_target_cli_command": contract["live_client_budget_enforcement"]["target_control"]["cli_command"].clone(),
            "client_budget_target_shell_command": contract["live_client_budget_enforcement"]["target_control"]["shell_command"].clone(),
        },
        "fail_closed_conditions": contract["fail_closed_conditions"].clone()
    });
    serde_json::to_string(&payload).context("failed to serialize startup agent contract artifact")
}

#[derive(Debug, Deserialize)]
struct OpenClawAgentListEntry {
    id: String,
    #[serde(default)]
    workspace: Option<String>,
}

#[derive(Debug, Deserialize)]
struct OpenClawAgentAddSummary {
    #[serde(rename = "agentId")]
    agent_id: String,
    #[serde(rename = "workspace")]
    _workspace: String,
}

fn discover_openclaw_cli_in_home(home: &Path) -> Option<PathBuf> {
    let tools_root = home.join(".openclaw/tools");
    let mut versioned_tool_dirs = match fs::read_dir(&tools_root) {
        Ok(entries) => entries
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.path())
            .filter(|path| {
                path.file_name()
                    .and_then(|value| value.to_str())
                    .is_some_and(|value| value.starts_with("node-"))
            })
            .collect::<Vec<_>>(),
        Err(_) => Vec::new(),
    };
    versioned_tool_dirs.sort_by(|left, right| {
        openclaw_version_sort_key(right)
            .cmp(&openclaw_version_sort_key(left))
            .then_with(|| right.cmp(left))
    });
    for tool_dir in versioned_tool_dirs {
        let candidate = tool_dir.join("bin/openclaw");
        if openclaw_cli_is_executable(&candidate) {
            return Some(candidate);
        }
    }
    let symlink_candidate = home.join(".openclaw/tools/node/bin/openclaw");
    if openclaw_cli_is_executable(&symlink_candidate) {
        return Some(symlink_candidate);
    }
    None
}

fn openclaw_version_sort_key(path: &Path) -> Vec<u64> {
    path.file_name()
        .and_then(|value| value.to_str())
        .and_then(|value| value.strip_prefix("node-v"))
        .map(|value| {
            value
                .split(|ch: char| !ch.is_ascii_digit())
                .filter(|segment| !segment.is_empty())
                .filter_map(|segment| segment.parse::<u64>().ok())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default()
}

fn openclaw_cli_is_executable(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(meta) = fs::metadata(path) {
            return meta.permissions().mode() & 0o111 != 0;
        }
    }
    #[cfg(not(unix))]
    {
        return true;
    }
    false
}

fn openclaw_cli_binary() -> Option<PathBuf> {
    if command_exists_sync("openclaw") {
        return Some(PathBuf::from("openclaw"));
    }
    home_dir().and_then(|home| discover_openclaw_cli_in_home(&home))
}

fn openclaw_base_command(config_path: &Path) -> std::process::Command {
    let binary = openclaw_cli_binary().unwrap_or_else(|| PathBuf::from("openclaw"));
    let mut command = std::process::Command::new(binary);
    command.env("OPENCLAW_CONFIG_PATH", config_path);
    command.env("OPENCLAW_HIDE_BANNER", "1");
    command
}

fn openclaw_agent_id(repo_root: &Path) -> String {
    let basename = repo_root
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("repo")
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() {
                ch.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim_matches('-')
        .to_string();
    let digest = hex::encode(Sha256::digest(repo_root.display().to_string().as_bytes()));
    format!("amai-{}-{}", basename, &digest[..8])
}

fn hermes_profile_id(repo_root: &Path) -> String {
    let basename = repo_root
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("repo")
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() {
                ch.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim_matches('-')
        .to_string();
    let digest = hex::encode(Sha256::digest(repo_root.display().to_string().as_bytes()));
    format!("amai-{}-{}", basename, &digest[..8])
}

fn hermes_runtime_artifact_path(repo_root: &Path) -> PathBuf {
    repo_root
        .join(".amai")
        .join("onboarding")
        .join("hermes-profile-runtime.json")
}

fn hermes_default_home() -> Result<PathBuf> {
    Ok(home_dir()
        .ok_or_else(|| anyhow!("failed to resolve user home directory for Hermes runtime"))?
        .join(".hermes"))
}

fn hermes_profiles_root() -> Result<PathBuf> {
    Ok(hermes_default_home()?.join("profiles"))
}

fn hermes_profile_dir(profile_name: &str) -> Result<PathBuf> {
    Ok(hermes_profiles_root()?.join(profile_name))
}

fn hermes_active_profile_path() -> Result<PathBuf> {
    Ok(hermes_default_home()?.join("active_profile"))
}

fn read_hermes_active_profile() -> Result<String> {
    let path = hermes_active_profile_path()?;
    match fs::read_to_string(&path) {
        Ok(value) => {
            let trimmed = value.trim();
            if trimmed.is_empty() {
                Ok("default".to_string())
            } else {
                Ok(trimmed.to_string())
            }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok("default".to_string()),
        Err(error) => Err(error).with_context(|| format!("failed to read {}", path.display())),
    }
}

fn write_hermes_active_profile(profile_name: &str) -> Result<()> {
    let path = hermes_active_profile_path()?;
    if profile_name == "default" {
        if path.exists() {
            fs::remove_file(&path)
                .with_context(|| format!("failed to remove {}", path.display()))?;
        }
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
    }
    fs::write(&path, format!("{profile_name}\n"))
        .with_context(|| format!("failed to write {}", path.display()))
}

fn ensure_hermes_profile_dirs(profile_dir: &Path) -> Result<()> {
    for dir in [
        "memories",
        "sessions",
        "skills",
        "skins",
        "logs",
        "plans",
        "workspace",
        "cron",
        "home",
    ] {
        fs::create_dir_all(profile_dir.join(dir)).with_context(|| {
            format!(
                "failed to create Hermes profile directory {}",
                profile_dir.join(dir).display()
            )
        })?;
    }
    Ok(())
}

fn copy_optional_file(src: &Path, dst: &Path) -> Result<()> {
    if !src.is_file() {
        return Ok(());
    }
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
    }
    fs::copy(src, dst).with_context(|| {
        format!(
            "failed to copy optional file {} -> {}",
            src.display(),
            dst.display()
        )
    })?;
    Ok(())
}

fn copy_optional_dir_recursive(src: &Path, dst: &Path) -> Result<()> {
    if !src.is_dir() {
        return Ok(());
    }
    fs::create_dir_all(dst).with_context(|| format!("failed to create {}", dst.display()))?;
    for entry in fs::read_dir(src).with_context(|| format!("failed to read {}", src.display()))? {
        let entry = entry.with_context(|| format!("failed to inspect {}", src.display()))?;
        let path = entry.path();
        let dest = dst.join(entry.file_name());
        let file_type = entry
            .file_type()
            .with_context(|| format!("failed to inspect {}", path.display()))?;
        if file_type.is_dir() {
            copy_optional_dir_recursive(&path, &dest)?;
        } else if file_type.is_file() {
            copy_optional_file(&path, &dest)?;
        }
    }
    Ok(())
}

fn upsert_yaml_section_scalar(
    document: &str,
    section_key: &str,
    scalar_key: &str,
    value: &str,
) -> String {
    let spans = yaml_line_spans(document);
    if let Some((section_start, section_end)) =
        find_yaml_section_bounds_local(document, section_key)
    {
        let mut entry_start = None;
        for (start, end) in spans
            .iter()
            .copied()
            .filter(|(start, _)| *start > section_start && *start < section_end)
        {
            let line = &document[start..end];
            if parse_yaml_nested_scalar_key(line).is_some_and(|key| key == scalar_key) {
                entry_start = Some((start, end));
                break;
            }
        }
        if let Some((start, end)) = entry_start {
            return format!(
                "{}  {}: {}\n{}",
                &document[..start],
                scalar_key,
                yaml_scalar_local(value),
                &document[end..]
            );
        }
        let insertion = format!("  {}: {}\n", scalar_key, yaml_scalar_local(value));
        return format!(
            "{}{}{}",
            &document[..section_end],
            insertion,
            &document[section_end..]
        );
    }
    let mut merged = document.to_string();
    if !merged.is_empty() && !merged.ends_with('\n') {
        merged.push('\n');
    }
    merged.push_str(section_key);
    merged.push_str(":\n");
    merged.push_str(&format!("  {}: {}\n", scalar_key, yaml_scalar_local(value)));
    merged
}

fn yaml_scalar_local(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

fn yaml_line_spans(text: &str) -> Vec<(usize, usize)> {
    let mut spans = Vec::new();
    let mut start = 0;
    for (index, byte) in text.as_bytes().iter().enumerate() {
        if *byte == b'\n' {
            spans.push((start, index + 1));
            start = index + 1;
        }
    }
    if start < text.len() {
        spans.push((start, text.len()));
    }
    spans
}

fn parse_yaml_top_level_key_local(line: &str) -> Option<&str> {
    if line.starts_with(' ') || line.starts_with('\t') {
        return None;
    }
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return None;
    }
    trimmed.strip_suffix(':')
}

fn parse_yaml_nested_scalar_key(line: &str) -> Option<String> {
    if !line.starts_with("  ") || line.starts_with("    ") {
        return None;
    }
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return None;
    }
    let (key, _) = trimmed.split_once(':')?;
    Some(key.trim_matches('\'').trim_matches('"').to_string())
}

fn find_yaml_section_bounds_local(existing: &str, section_key: &str) -> Option<(usize, usize)> {
    let spans = yaml_line_spans(existing);
    for (index, (start, _end)) in spans.iter().enumerate() {
        let line = &existing[*start..spans[index].1];
        if parse_yaml_top_level_key_local(line).is_some_and(|key| key == section_key) {
            for (next_start, next_end) in spans.iter().skip(index + 1) {
                let next_line = &existing[*next_start..*next_end];
                if parse_yaml_top_level_key_local(next_line).is_some() {
                    return Some((*start, *next_start));
                }
            }
            return Some((*start, existing.len()));
        }
    }
    None
}

fn render_hermes_profile_soul(base: Option<&str>, startup_instructions: &str) -> String {
    const BEGIN: &str = "<!-- AMAI MANAGED HERMES PROFILE STARTUP v1 -->";
    const END: &str = "<!-- /AMAI MANAGED HERMES PROFILE STARTUP v1 -->";
    let mut body = base.unwrap_or_default().trim().to_string();
    if !body.is_empty() {
        body.push_str("\n\n");
    }
    body.push_str(BEGIN);
    body.push('\n');
    body.push_str(
        "Этот managed block materialized Amai onboarding-ом и должен оставаться в project-bound Hermes profile.\n\n",
    );
    body.push_str(startup_instructions.trim());
    body.push('\n');
    body.push_str(END);
    body.push('\n');
    body
}

fn ensure_hermes_project_profile(
    repo_root: &Path,
    client_config_path: &Path,
    startup_instruction_path: &Path,
) -> Result<HermesProfileInstallSummary> {
    let profile_name = hermes_profile_id(repo_root);
    let profile_dir = hermes_profile_dir(&profile_name)?;
    let runtime_artifact_path = hermes_runtime_artifact_path(repo_root);
    let previous_active_profile = if runtime_artifact_path.is_file() {
        let content = fs::read_to_string(&runtime_artifact_path)
            .with_context(|| format!("failed to read {}", runtime_artifact_path.display()))?;
        serde_json::from_str::<HermesRuntimeArtifact>(&content)
            .with_context(|| format!("failed to parse {}", runtime_artifact_path.display()))?
            .previous_active_profile
    } else {
        read_hermes_active_profile()?
    };

    ensure_hermes_profile_dirs(&profile_dir)?;

    let default_home = hermes_default_home()?;
    let startup_instructions = fs::read_to_string(startup_instruction_path)
        .with_context(|| format!("failed to read {}", startup_instruction_path.display()))?;

    let base_config = fs::read_to_string(client_config_path)
        .with_context(|| format!("failed to read {}", client_config_path.display()))?;
    let updated_config = upsert_yaml_section_scalar(
        &base_config,
        "terminal",
        "cwd",
        &repo_root.display().to_string(),
    );
    fs::write(profile_dir.join("config.yaml"), updated_config.as_bytes()).with_context(|| {
        format!(
            "failed to write {}",
            profile_dir.join("config.yaml").display()
        )
    })?;

    copy_optional_file(&default_home.join(".env"), &profile_dir.join(".env"))?;
    copy_optional_file(
        &default_home.join("memories").join("MEMORY.md"),
        &profile_dir.join("memories").join("MEMORY.md"),
    )?;
    copy_optional_file(
        &default_home.join("memories").join("USER.md"),
        &profile_dir.join("memories").join("USER.md"),
    )?;
    copy_optional_dir_recursive(&default_home.join("skills"), &profile_dir.join("skills"))?;

    let base_soul = fs::read_to_string(default_home.join("SOUL.md")).ok();
    let rendered_soul = render_hermes_profile_soul(base_soul.as_deref(), &startup_instructions);
    fs::write(profile_dir.join("SOUL.md"), rendered_soul.as_bytes())
        .with_context(|| format!("failed to write {}", profile_dir.join("SOUL.md").display()))?;

    if let Some(parent) = runtime_artifact_path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
    }
    let runtime_artifact = HermesRuntimeArtifact {
        profile_name: profile_name.clone(),
        profile_dir: profile_dir.display().to_string(),
        previous_active_profile,
    };
    fs::write(
        &runtime_artifact_path,
        serde_json::to_string_pretty(&runtime_artifact)
            .context("failed to serialize Hermes runtime artifact")?,
    )
    .with_context(|| format!("failed to write {}", runtime_artifact_path.display()))?;
    write_hermes_active_profile(&profile_name)?;

    Ok(HermesProfileInstallSummary {
        profile_name,
        profile_dir,
        runtime_artifact_path,
    })
}

fn remove_hermes_project_profile(repo_root: &Path) -> Result<Option<ClientRuntimeInstallSummary>> {
    let runtime_artifact_path = hermes_runtime_artifact_path(repo_root);
    if !runtime_artifact_path.is_file() {
        return Ok(None);
    }
    let content = fs::read_to_string(&runtime_artifact_path)
        .with_context(|| format!("failed to read {}", runtime_artifact_path.display()))?;
    let artifact: HermesRuntimeArtifact = serde_json::from_str(&content)
        .with_context(|| format!("failed to parse {}", runtime_artifact_path.display()))?;
    let active_profile = read_hermes_active_profile()?;
    if active_profile == artifact.profile_name {
        let previous_profile_dir = if artifact.previous_active_profile == "default" {
            Some(hermes_default_home()?)
        } else {
            Some(hermes_profile_dir(&artifact.previous_active_profile)?)
        };
        let restore_to = if artifact.previous_active_profile == "default"
            || previous_profile_dir.is_some_and(|path| path.is_dir())
        {
            artifact.previous_active_profile.as_str()
        } else {
            "default"
        };
        write_hermes_active_profile(restore_to)?;
    }
    let profile_dir = PathBuf::from(&artifact.profile_dir);
    if profile_dir.is_dir() {
        fs::remove_dir_all(&profile_dir)
            .with_context(|| format!("failed to remove {}", profile_dir.display()))?;
    }
    fs::remove_file(&runtime_artifact_path)
        .with_context(|| format!("failed to remove {}", runtime_artifact_path.display()))?;
    Ok(Some(ClientRuntimeInstallSummary {
        status: "managed_hermes_profile_removed".to_string(),
        output_path: profile_dir,
        install_scope: "user_global".to_string(),
        reason: format!(
            "Hermes project profile `{}` removed and sticky default restored",
            artifact.profile_name
        ),
    }))
}

fn openclaw_list_agents(config_path: &Path) -> Result<Vec<OpenClawAgentListEntry>> {
    let output = openclaw_base_command(config_path)
        .arg("agents")
        .arg("list")
        .arg("--json")
        .output()
        .with_context(|| "failed to run openclaw agents list")?;
    if !output.status.success() {
        bail!(
            "openclaw agents list failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    serde_json::from_slice(&output.stdout).context("failed to parse openclaw agents list json")
}

fn openclaw_agent_exists(config_path: &Path, agent_id: &str) -> Result<bool> {
    Ok(openclaw_list_agents(config_path)?
        .iter()
        .any(|agent| agent.id == agent_id))
}

fn ensure_openclaw_project_agent(
    config_path: &Path,
    agent_id: &str,
    workspace_root: &Path,
) -> Result<OpenClawAgentAddSummary> {
    let workspace = workspace_root.display().to_string();
    let agents = openclaw_list_agents(config_path)?;
    if agents
        .iter()
        .any(|agent| agent.id == agent_id && agent.workspace.as_deref() == Some(workspace.as_str()))
    {
        return Ok(OpenClawAgentAddSummary {
            agent_id: agent_id.to_string(),
            _workspace: workspace,
        });
    }
    if agents.iter().any(|agent| agent.id == agent_id) {
        delete_openclaw_project_agent(config_path, agent_id)?;
    }
    let output = openclaw_base_command(config_path)
        .arg("agents")
        .arg("add")
        .arg(agent_id)
        .arg("--workspace")
        .arg(&workspace)
        .arg("--non-interactive")
        .arg("--json")
        .output()
        .with_context(|| "failed to run openclaw agents add")?;
    if !output.status.success() {
        bail!(
            "openclaw agents add failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    serde_json::from_slice(&output.stdout).context("failed to parse openclaw agents add json")
}

fn delete_openclaw_project_agent(config_path: &Path, agent_id: &str) -> Result<()> {
    let output = openclaw_base_command(config_path)
        .arg("agents")
        .arg("delete")
        .arg(agent_id)
        .arg("--force")
        .arg("--json")
        .output()
        .with_context(|| "failed to run openclaw agents delete")?;
    if output.status.success() {
        return Ok(());
    }
    bail!(
        "openclaw agents delete failed: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
}

fn startup_contract_for_workspace(
    workspace_root: &Path,
    helper_repo_root: &Path,
) -> Result<(Value, String)> {
    let mut contract = mcp::project_chat_startup_contract();
    if workspace_root != helper_repo_root {
        let helper_script = |name: &str| {
            helper_repo_root
                .join("scripts")
                .join(name)
                .display()
                .to_string()
        };
        contract["tool_runtime_reconcile"]["local_cli"]["shell_command"] =
            json!(helper_script("continuity_startup.sh"));
        contract["tool_runtime_reconcile"]["reconnect_helper"]["shell_helper_relative_path"] =
            json!(helper_script("reconnect_local.sh"));
        contract["runtime_state_artifact"]["inspection_fallback_cli"]["shell_command"] =
            json!(helper_script("continuity_startup_state.sh"));
        contract["live_client_budget_enforcement"]["guard_shell_command"] =
            json!(helper_script("client_budget_gate.sh"));
        contract["live_client_budget_enforcement"]["compact_diagnostics_shell_command"] =
            json!(helper_script("client_budget_root_cause.sh"));
        contract["live_client_budget_enforcement"]["target_control"]["shell_command"] =
            json!(helper_script("continuity_client_budget_target.sh"));
    }
    let sha256 = startup_contract_sha256(&contract)?;
    Ok((contract, sha256))
}

fn startup_contract_sha256(contract: &Value) -> Result<String> {
    let bytes = serde_json::to_vec(contract)
        .context("failed to serialize project_chat_startup contract")?;
    Ok(hex_sha256(&bytes))
}

fn hex_sha256(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{byte:02x}");
    }
    hex
}

fn install_scope_status(scope: &str) -> &'static str {
    match scope {
        "workspace_local" => "внутри текущего репозитория",
        "user_global" => "в профиле пользователя",
        "manual_generated" => "сгенерирован для ручного импорта",
        _ => "сгенерирован",
    }
}

fn detection_score(repo_root: &Path, home: &Path, target: &ClientTarget) -> Option<i64> {
    let mut score = 0_i64;
    if target
        .detect_workspace_markers
        .iter()
        .any(|marker| repo_root.join(marker).exists())
    {
        score += 1000;
    }
    if target
        .detect_env_vars
        .iter()
        .any(|key| env::var_os(key).is_some())
    {
        score += 100;
    }
    if target
        .detect_home_markers
        .iter()
        .any(|marker| home.join(marker).exists())
    {
        score += 10;
    }
    if score == 0 {
        return None;
    }
    Some(score + target.priority)
}

fn detection_reason(repo_root: &Path, home: &Path, target: &ClientTarget) -> Option<String> {
    if let Some(env_key) = target
        .detect_env_vars
        .iter()
        .find(|key| env::var_os(key).is_some())
    {
        return Some(format!("env_var:{env_key}"));
    }
    if let Some(marker) = target
        .detect_workspace_markers
        .iter()
        .find(|marker| repo_root.join(marker).exists())
    {
        return Some(format!("workspace_marker:{marker}"));
    }
    if let Some(marker) = target
        .detect_home_markers
        .iter()
        .find(|marker| home.join(marker).exists())
    {
        return Some(format!("home_marker:{marker}"));
    }
    None
}

fn maybe_backup_user_global(path: &Path, install_scope: &str) -> Result<Option<PathBuf>> {
    if install_scope != "user_global" || !path.is_file() {
        return Ok(None);
    }

    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .context("system clock error while creating backup name")?
        .as_secs();
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| anyhow!("failed to derive backup filename for {}", path.display()))?;
    let backup = path.with_file_name(format!("{file_name}.bak-{timestamp}"));
    fs::copy(path, &backup).with_context(|| {
        format!(
            "failed to create backup before modifying user-global config {}",
            path.display()
        )
    })?;
    Ok(Some(backup))
}

#[cfg(test)]
mod tests {
    use super::{
        InstallState, LEGACY_STARTUP_INSTRUCTIONS_END_MARKER, LEGACY_STARTUP_INSTRUCTIONS_MARKER,
        STARTUP_INSTRUCTIONS_END_MARKER, STARTUP_INSTRUCTIONS_MARKER, describe_client_surface,
        detection_score, ensure_hermes_project_profile, env_keys, expand_target_template,
        hermes_profile_id, inspect_startup_artifacts, install_memory_bridge, install_scope_status,
        install_startup_instructions, merge_managed_startup_block, remove_hermes_project_profile,
        remove_startup_instructions, install_startup_contract_artifact,
        render_agent_preflight_contract_artifact,
        render_agent_preflight_state_artifact, render_generic_system_prompt_body,
        render_startup_agent_contract_artifact, render_startup_contract_artifact,
        render_startup_instructions, resolve_client_target, resolve_output_path,
        save_install_state, startup_agent_contract_artifact_path, startup_contract_artifact_path,
        startup_contract_sha256, startup_contract_for_workspace, strip_managed_startup_block,
        preflight_startup_instructions, resolve_client_target_with_roots,
        working_state_reason_summary,
    };
    use crate::mcp;
    use crate::working_state;
    use serde_json::{Value, json};
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::OnceLock;
    use std::time::{SystemTime, UNIX_EPOCH};
    use tokio::sync::Mutex;
    use uuid::Uuid;

    fn hermes_env_lock() -> &'static Mutex<()> {
        static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
        LOCK.get_or_init(|| Mutex::new(()))
    }

    fn unique_test_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock before epoch")
            .as_nanos();
        std::env::temp_dir().join(format!("amai-{label}-{nanos}"))
    }

    #[test]
    fn temporary_architect_diagnostic_dump_current_codex_startup_renderer() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let rendered = render_startup_instructions(
            repo,
            repo,
            "Codex",
            "codex",
            "codex_agents_snippet",
        )
        .expect("render current Codex managed block");
        fs::write("/tmp/amai-current-codex-startup-render.md", rendered)
            .expect("write temporary renderer diagnostic outside the workspace");
    }

    fn legacy_startup_block(text: &str) -> String {
        text.replace(
            STARTUP_INSTRUCTIONS_MARKER,
            LEGACY_STARTUP_INSTRUCTIONS_MARKER,
        )
        .replace(
            STARTUP_INSTRUCTIONS_END_MARKER,
            LEGACY_STARTUP_INSTRUCTIONS_END_MARKER,
        )
    }

    fn stale_legacy_codex_block_fixture(workspace: &Path, repo: &Path) -> (String, String, String) {
        let (current_contract, current_sha) =
            startup_contract_for_workspace(workspace, repo).expect("render current contract");
        let mut stale_contract = current_contract.clone();
        let removed = stale_contract["startup_execution_gate_enforcement"]
            .as_object_mut()
            .expect("startup execution gate enforcement object")
            .remove("required_task_set_nonempty_when_resume_required");
        assert_eq!(removed, Some(json!(true)));
        let stale_sha = startup_contract_sha256(&stale_contract).expect("hash stale contract");

        let artifact_path = startup_contract_artifact_path(workspace);
        fs::create_dir_all(artifact_path.parent().expect("artifact parent"))
            .expect("create contract directory");
        fs::write(
            &artifact_path,
            serde_json::to_vec(&json!({
                "artifact_version": "workspace-startup-contract-v1",
                "repo_root": workspace.display().to_string(),
                "startup_contract_sha256_scope": "startup_contract object only",
                "startup_contract_sha256": stale_sha,
                "startup_contract": stale_contract
            }))
            .expect("serialize stale contract artifact"),
        )
        .expect("write stale contract artifact");

        let rendered = render_startup_instructions(
            workspace,
            repo,
            "Codex",
            "codex",
            "codex_agents_snippet",
        )
        .expect("render current Codex startup block")
        .replacen(
            &format!("startup_contract_sha256 = \"{current_sha}\""),
            &format!("startup_contract_sha256 = \"{stale_sha}\""),
            1,
        );
        assert!(rendered.contains(&format!("startup_contract_sha256 = \"{stale_sha}\"")));
        (rendered, stale_sha, current_sha)
    }

    #[cfg(unix)]
    fn write_executable_file(path: &Path) {
        use std::os::unix::fs::PermissionsExt;

        fs::write(path, "#!/bin/sh\nexit 0\n").expect("write executable file");
        let mut perms = fs::metadata(path).expect("file metadata").permissions();
        perms.set_mode(0o755);
        fs::set_permissions(path, perms).expect("set executable permissions");
    }

    #[cfg(unix)]
    #[test]
    fn discover_openclaw_cli_in_home_prefers_highest_executable_versioned_binary() {
        let home = unique_test_dir("openclaw-discovery-versioned");
        let stale = home.join(".openclaw/tools/node-v9.9.9/bin/openclaw");
        let newest = home.join(".openclaw/tools/node-v22.22.0/bin/openclaw");
        let broken = home.join(".openclaw/tools/node-v99.0.0/bin/openclaw");
        fs::create_dir_all(stale.parent().expect("stale parent")).expect("create stale parent");
        fs::create_dir_all(newest.parent().expect("newest parent")).expect("create newest parent");
        fs::create_dir_all(broken.parent().expect("broken parent")).expect("create broken parent");
        write_executable_file(&stale);
        write_executable_file(&newest);
        fs::write(&broken, "#!/bin/sh\nexit 0\n").expect("write broken file");

        assert_eq!(
            super::discover_openclaw_cli_in_home(&home),
            Some(newest.clone())
        );

        fs::remove_dir_all(&home).expect("cleanup temp home");
    }

    #[cfg(unix)]
    #[test]
    fn discover_openclaw_cli_in_home_falls_back_to_node_layout() {
        let home = unique_test_dir("openclaw-discovery-node-layout");
        let candidate = home.join(".openclaw/tools/node/bin/openclaw");
        fs::create_dir_all(candidate.parent().expect("candidate parent"))
            .expect("create candidate parent");
        write_executable_file(&candidate);

        assert_eq!(
            super::discover_openclaw_cli_in_home(&home),
            Some(candidate.clone())
        );

        fs::remove_dir_all(&home).expect("cleanup temp home");
    }

    #[test]
    fn env_keys_ignore_comments_and_blanks() {
        let keys = env_keys(
            r#"
# comment
AMI_STACK_NAME=amai

AMI_DEFAULT_RETRIEVAL_MODE=local_strict
"#,
        );
        assert!(keys.contains("AMI_STACK_NAME"));
        assert!(keys.contains("AMI_DEFAULT_RETRIEVAL_MODE"));
        assert_eq!(keys.len(), 2);
    }

    #[test]
    fn install_memory_bridge_skips_when_release_binary_is_absent() {
        let _guard = hermes_env_lock().blocking_lock();
        let repo_root = unique_test_dir("memory-bridge-skip-repo");
        let home_root = unique_test_dir("memory-bridge-skip-home");
        fs::create_dir_all(repo_root.join("target")).expect("repo target dir");
        fs::create_dir_all(home_root.join(".local/bin")).expect("home local bin dir");
        let previous_home = std::env::var_os("HOME");
        unsafe {
            std::env::set_var("HOME", &home_root);
        }

        let summary = install_memory_bridge(&repo_root).expect("skip summary");
        assert!(!summary.installed);
        assert!(summary.status.contains("Пропущен"));
        assert!(!summary.bridge_path.exists());

        unsafe {
            match previous_home {
                Some(value) => std::env::set_var("HOME", value),
                None => std::env::remove_var("HOME"),
            }
        }
        fs::remove_dir_all(repo_root).ok();
        fs::remove_dir_all(home_root).ok();
    }

    #[test]
    fn load_client_targets_manifest() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let target = resolve_client_target(repo, "vscode", false)
            .expect("vscode target must exist")
            .target;
        assert_eq!(target.install_scope, "workspace_local");
        assert_eq!(target.display_name, "VS Code");
        let startup = target
            .startup_instructions
            .expect("vscode startup instructions must be configured");
        assert_eq!(startup.mode, "managed_workspace_file");
        assert_eq!(startup.format, "vscode_instructions_md");
        let codex = resolve_client_target(repo, "codex", false)
            .expect("codex target must exist")
            .target;
        let codex_startup = codex
            .startup_instructions
            .expect("codex startup instructions must be configured");
        assert_eq!(codex_startup.mode, "managed_append_block");
        assert_eq!(codex_startup.install_scope, "workspace_local");
        let hermes = resolve_client_target(repo, "hermes", false)
            .expect("hermes target must exist")
            .target;
        let hermes_startup = hermes
            .startup_instructions
            .expect("hermes startup instructions must be configured");
        assert_eq!(hermes.default_output, "${home}/.hermes/config.yaml");
        assert_eq!(hermes_startup.mode, "managed_workspace_file");
        assert_eq!(hermes_startup.install_scope, "workspace_local");
        let openclaw = resolve_client_target(repo, "openclaw", false)
            .expect("openclaw target must exist")
            .target;
        let openclaw_startup = openclaw
            .startup_instructions
            .expect("openclaw startup instructions must be configured");
        assert_eq!(openclaw.default_output, "${home}/.openclaw/openclaw.json");
        assert_eq!(openclaw_startup.mode, "managed_workspace_file");
        assert_eq!(openclaw_startup.install_scope, "workspace_local");

        let continue_target =
            resolve_client_target(repo, "continue", false).expect("Continue target must exist");
        assert_eq!(continue_target.target.tier_or_default(), 2);
        assert_eq!(
            continue_target.target.default_output,
            "${repo_root}/.continue/mcpServers/amai.json"
        );
        assert_eq!(
            continue_target
                .target
                .startup_instructions
                .as_ref()
                .unwrap()
                .default_output,
            "${repo_root}/.continue/rules/amai-continuity-startup.md"
        );
        assert_eq!(
            continue_target
                .target
                .startup_instructions
                .as_ref()
                .unwrap()
                .format,
            "continue_rule_md"
        );

        let cline_target =
            resolve_client_target(repo, "cline", false).expect("Cline target must exist");
        assert_eq!(cline_target.target.tier_or_default(), 2);
        assert_eq!(
            cline_target.target.default_output,
            "${home}/.cline/data/settings/cline_mcp_settings.json"
        );
        assert_eq!(
            cline_target.target.output_path_env_var.as_deref(),
            Some("CLINE_MCP_SETTINGS_PATH")
        );
        assert_eq!(
            cline_target
                .target
                .startup_instructions
                .as_ref()
                .unwrap()
                .default_output,
            "${repo_root}/.clinerules/amai-continuity-startup.md"
        );
    }

    #[test]
    fn cline_config_path_override_must_be_absolute() {
        let _guard = hermes_env_lock().blocking_lock();
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let target = resolve_client_target(repo, "cline", false)
            .expect("Cline target must exist")
            .target;
        let previous = std::env::var_os("CLINE_MCP_SETTINGS_PATH");
        unsafe {
            std::env::set_var(
                "CLINE_MCP_SETTINGS_PATH",
                "/tmp/cline-override/settings.json",
            );
        }
        let resolved =
            resolve_output_path(repo, &target, None).expect("absolute override accepted");
        assert_eq!(resolved, PathBuf::from("/tmp/cline-override/settings.json"));

        unsafe {
            std::env::set_var("CLINE_MCP_SETTINGS_PATH", "relative/config.json");
        }
        let result = resolve_output_path(repo, &target, None);
        unsafe {
            match previous {
                Some(value) => std::env::set_var("CLINE_MCP_SETTINGS_PATH", value),
                None => std::env::remove_var("CLINE_MCP_SETTINGS_PATH"),
            }
        }
        assert!(
            result
                .expect_err("relative override must fail closed")
                .to_string()
                .contains("must be an absolute path")
        );
    }

    #[test]
    fn installs_and_removes_continue_and_cline_rules_without_touching_sibling_rules() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let workspace = unique_test_dir("continue-cline-startup-lifecycle");
        fs::create_dir_all(workspace.join(".continue/rules")).expect("Continue rules dir");
        fs::create_dir_all(workspace.join(".clinerules")).expect("Cline rules dir");
        let continue_custom = workspace.join(".continue/rules/custom.md");
        let cline_custom = workspace.join(".clinerules/custom.md");
        fs::write(&continue_custom, "keep Continue rule\n").expect("write Continue custom rule");
        fs::write(&cline_custom, "keep Cline rule\n").expect("write Cline custom rule");

        for (client, relative_path) in [
            ("continue", ".continue/rules/amai-continuity-startup.md"),
            ("cline", ".clinerules/amai-continuity-startup.md"),
        ] {
            let resolution = resolve_client_target(repo, client, false)
                .unwrap_or_else(|error| panic!("{client} target must resolve: {error}"));
            let summary = install_startup_instructions(&workspace, repo, &resolution)
                .expect("startup rule install must succeed")
                .expect("startup rule summary must exist");
            assert!(
                summary.auto_start_ready,
                "{client} should be instruction-backed"
            );
            let installed_path = workspace.join(relative_path);
            let installed = fs::read_to_string(&installed_path).expect("read managed rule");
            assert!(installed.contains(STARTUP_INSTRUCTIONS_MARKER));
            assert!(installed.contains("amai_continuity_startup"));
            if client == "continue" {
                assert!(installed.contains("alwaysApply: true"));
            }
            remove_startup_instructions(&workspace, repo, client, &resolution.target)
                .expect("startup rule removal must succeed");
            assert!(
                !installed_path.exists(),
                "{client} managed rule should be removed"
            );
        }

        assert_eq!(
            fs::read_to_string(continue_custom).unwrap(),
            "keep Continue rule\n"
        );
        assert_eq!(
            fs::read_to_string(cline_custom).unwrap(),
            "keep Cline rule\n"
        );
        fs::remove_dir_all(&workspace).expect("cleanup workspace");
    }

    #[test]
    fn renders_continue_rule_as_always_apply() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let instructions =
            render_startup_instructions(repo, repo, "Continue", "continue", "continue_rule_md")
                .expect("Continue rule must render");
        assert!(
            instructions.starts_with("---\nname: Amai continuity startup\nalwaysApply: true\n")
        );
        assert!(instructions.contains("alwaysApply: true"));
        assert!(instructions.contains("name: Amai continuity startup"));
        assert!(instructions.contains("amai_continuity_startup"));
        assert!(instructions.contains(STARTUP_INSTRUCTIONS_MARKER));
        assert!(instructions.contains(STARTUP_INSTRUCTIONS_END_MARKER));
    }

    #[test]
    fn resolves_default_output_paths() {
        let repo = Path::new("/tmp/amai");
        let home = Path::new("/tmp/home");
        assert_eq!(
            expand_target_template("${repo_root}/.vscode/mcp.json", repo, home),
            repo.join(".vscode/mcp.json")
        );
        assert_eq!(
            expand_target_template("${home}/.codex/config.toml", repo, home),
            home.join(".codex/config.toml")
        );
    }

    #[test]
    fn describe_client_surface_reports_managed_and_manual_targets() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let codex = describe_client_surface(repo, Some("codex")).expect("codex surface");
        assert_eq!(codex["client_key"], json!("codex"));
        assert_eq!(codex["display_name"], json!("Codex"));
        assert_eq!(
            codex["startup_instruction_mode"],
            json!("managed_append_block")
        );
        assert_eq!(
            codex["startup_instruction_path"],
            json!(repo.join("AGENTS.md").display().to_string())
        );
        assert_eq!(
            codex["reconnect_shell_command"],
            json!("./scripts/reconnect_local.sh --client codex")
        );
        assert_eq!(
            codex["reconnect_bootstrap_command"],
            json!("./scripts/amai_exec.sh bootstrap reconnect --client codex --yes")
        );

        let generic = describe_client_surface(repo, Some("generic")).expect("generic surface");
        assert_eq!(generic["client_key"], json!("generic"));
        assert_eq!(generic["tier"], json!(2));
        assert_eq!(generic["auto_start_ready"], json!(false));
        assert_eq!(
            generic["startup_instruction_mode"],
            json!("manual_snippet_only")
        );
        assert!(
            generic["startup_instruction_path"]
                .as_str()
                .is_some_and(|value| value.ends_with("tmp/onboarding/generic-amai-startup.md"))
        );
        assert!(
            generic["system_prompt_path"].as_str().is_some_and(
                |value| value.ends_with("tmp/onboarding/generic-amai-system-prompt.txt")
            )
        );
        assert!(
            generic["fresh_chat_assist_summary"]
                .as_str()
                .is_some_and(|value| value.contains("generic-amai-system-prompt.txt"))
        );
        assert_eq!(
            generic["delivery_surface_assist_summary"],
            generic["fresh_chat_assist_summary"]
        );

        let hermes = describe_client_surface(repo, Some("hermes")).expect("hermes surface");
        assert_eq!(hermes["client_key"], json!("hermes"));
        assert_eq!(hermes["display_name"], json!("Hermes"));
        assert_eq!(
            hermes["startup_instruction_mode"],
            json!("managed_workspace_file")
        );
        assert!(
            hermes["config_output_path"]
                .as_str()
                .is_some_and(|value| value.ends_with(".hermes/config.yaml"))
        );
        assert_eq!(
            hermes["delivery_surface_assist_summary"],
            hermes["fresh_chat_assist_summary"]
        );
        assert!(
            hermes["startup_instruction_path"]
                .as_str()
                .is_some_and(|value| value.ends_with(".hermes.md"))
        );

        let openclaw = describe_client_surface(repo, Some("openclaw")).expect("openclaw surface");
        assert_eq!(openclaw["client_key"], json!("openclaw"));
        assert_eq!(openclaw["display_name"], json!("OpenClaw"));
        assert_eq!(
            openclaw["startup_instruction_mode"],
            json!("managed_workspace_file")
        );
        assert!(
            openclaw["config_output_path"]
                .as_str()
                .is_some_and(|value| value.ends_with(".openclaw/openclaw.json"))
        );
        assert!(
            openclaw["startup_instruction_path"]
                .as_str()
                .is_some_and(|value| value.ends_with(".openclaw/AGENTS.md"))
        );
        assert!(
            openclaw["client_runtime_agent_id"]
                .as_str()
                .is_some_and(|value| value.starts_with("amai-"))
        );
        assert!(
            openclaw["client_runtime_workspace_path"]
                .as_str()
                .is_some_and(|value| value.ends_with(".openclaw"))
        );
    }

    #[test]
    fn reports_install_scope_statuses() {
        assert_eq!(
            install_scope_status("workspace_local"),
            "внутри текущего репозитория"
        );
        assert_eq!(
            install_scope_status("user_global"),
            "в профиле пользователя"
        );
        assert_eq!(
            install_scope_status("manual_generated"),
            "сгенерирован для ручного импорта"
        );
    }

    #[test]
    fn hermes_runtime_profile_install_and_remove_manage_sticky_default() {
        let _guard = hermes_env_lock().blocking_lock();
        let previous_home = std::env::var_os("HOME");
        let home = unique_test_dir("hermes-runtime-profile");
        let repo_root = home.join("repo");
        let startup_path = repo_root.join(".hermes.md");
        let runtime_artifact_path = repo_root
            .join(".amai")
            .join("onboarding")
            .join("hermes-profile-runtime.json");
        let client_config_path = home.join(".hermes").join("config.yaml");
        let skills_src = home.join(".hermes").join("skills");
        let active_profile_path = home.join(".hermes").join("active_profile");
        let managed_profile_name = hermes_profile_id(&repo_root);
        let managed_profile_dir = home
            .join(".hermes")
            .join("profiles")
            .join(&managed_profile_name);

        fs::create_dir_all(repo_root.join(".amai").join("onboarding"))
            .expect("failed to create repo onboarding dir");
        fs::create_dir_all(client_config_path.parent().expect("config parent"))
            .expect("failed to create Hermes config dir");
        fs::create_dir_all(home.join(".hermes").join("memories"))
            .expect("failed to create Hermes memories dir");
        fs::create_dir_all(&skills_src).expect("failed to create Hermes skills dir");
        fs::write(
            &client_config_path,
            "model:\n  default: gemma4:e4b\nmcp_servers:\n  amai:\n    command: amai\n",
        )
        .expect("failed to write Hermes config");
        fs::write(
            startup_path
                .parent()
                .expect("startup parent")
                .join(".hermes.md"),
            "<!-- AMAI MANAGED STARTUP INSTRUCTIONS v2 -->\namai_continuity_startup\n",
        )
        .expect("failed to write startup instructions");
        fs::write(home.join(".hermes").join("SOUL.md"), "Base Hermes soul\n")
            .expect("failed to write base SOUL");
        fs::write(
            home.join(".hermes").join("memories").join("MEMORY.md"),
            "remember this\n",
        )
        .expect("failed to write MEMORY");
        fs::write(
            home.join(".hermes").join("memories").join("USER.md"),
            "prefer concise answers\n",
        )
        .expect("failed to write USER");
        fs::write(skills_src.join("sample.txt"), "skill payload\n")
            .expect("failed to write sample skill");
        fs::write(&active_profile_path, "default\n").expect("failed to seed active profile");

        unsafe { std::env::set_var("HOME", &home) };
        let install = ensure_hermes_project_profile(&repo_root, &client_config_path, &startup_path)
            .expect("failed to install Hermes profile");

        assert_eq!(install.profile_name, managed_profile_name);
        assert_eq!(install.profile_dir, managed_profile_dir);
        assert!(install.runtime_artifact_path.is_file());
        assert_eq!(
            fs::read_to_string(&active_profile_path).expect("active profile"),
            format!("{}\n", install.profile_name)
        );
        let managed_config =
            fs::read_to_string(managed_profile_dir.join("config.yaml")).expect("managed config");
        assert!(managed_config.contains("mcp_servers:"));
        assert!(managed_config.contains("  amai:"));
        assert!(managed_config.contains("terminal:"));
        assert!(managed_config.contains(&format!("  cwd: '{}'", repo_root.display())));
        let managed_soul =
            fs::read_to_string(managed_profile_dir.join("SOUL.md")).expect("managed SOUL");
        assert!(managed_soul.contains("AMAI MANAGED HERMES PROFILE STARTUP v1"));
        assert!(managed_soul.contains("amai_continuity_startup"));
        assert!(managed_soul.contains("Base Hermes soul"));
        assert_eq!(
            fs::read_to_string(managed_profile_dir.join("memories").join("MEMORY.md"))
                .expect("managed MEMORY"),
            "remember this\n"
        );
        assert_eq!(
            fs::read_to_string(managed_profile_dir.join("memories").join("USER.md"))
                .expect("managed USER"),
            "prefer concise answers\n"
        );
        assert_eq!(
            fs::read_to_string(managed_profile_dir.join("skills").join("sample.txt"))
                .expect("managed skill"),
            "skill payload\n"
        );
        let runtime_artifact: Value = serde_json::from_str(
            &fs::read_to_string(&runtime_artifact_path).expect("runtime artifact"),
        )
        .expect("runtime artifact json");
        assert_eq!(
            runtime_artifact["profile_name"],
            json!(install.profile_name.clone())
        );
        assert_eq!(
            runtime_artifact["previous_active_profile"],
            json!("default")
        );

        let remove_summary = remove_hermes_project_profile(&repo_root)
            .expect("remove should succeed")
            .expect("remove summary");
        assert_eq!(remove_summary.status, "managed_hermes_profile_removed");
        assert!(!active_profile_path.exists());
        assert!(!managed_profile_dir.exists());
        assert!(!runtime_artifact_path.exists());

        if let Some(previous_home) = previous_home {
            unsafe { std::env::set_var("HOME", previous_home) };
        } else {
            unsafe { std::env::remove_var("HOME") };
        }
        fs::remove_dir_all(&home).expect("failed to remove test home");
    }

    #[test]
    fn codex_home_is_a_config_directory_and_rejects_unsafe_values() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut target = resolve_client_target(repo, "codex", false).unwrap().target;
        target.output_directory_env_var = Some("AMAI_TEST_CODEX_HOME_OVERRIDE".to_string());
        target.fallback_directory = None;
        let temp_root = std::env::temp_dir().join(format!("amai-codex-home-{}", Uuid::new_v4()));
        fs::create_dir_all(&temp_root).expect("create temporary CODEX_HOME");
        unsafe { std::env::set_var("AMAI_TEST_CODEX_HOME_OVERRIDE", &temp_root) };
        let resolved = super::resolve_output_path(repo, &target, None).expect("resolve CODEX_HOME");
        assert_eq!(resolved, temp_root.join("config.toml"));
        unsafe { std::env::set_var("AMAI_TEST_CODEX_HOME_OVERRIDE", "relative/codex") };
        assert!(super::resolve_output_path(repo, &target, None).is_err());
        let not_directory = temp_root.join("not-a-directory");
        fs::write(&not_directory, "user data").expect("create non-directory override");
        unsafe { std::env::set_var("AMAI_TEST_CODEX_HOME_OVERRIDE", &not_directory) };
        assert!(super::resolve_output_path(repo, &target, None).is_err());
        unsafe { std::env::remove_var("AMAI_TEST_CODEX_HOME_OVERRIDE") };
        fs::remove_dir_all(&temp_root).ok();
    }

    #[cfg(unix)]
    #[test]
    fn codex_snap_fallback_requires_current_symlink_and_executable_launcher() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let temp = std::env::temp_dir().join(format!("amai-codex-snap-{}", Uuid::new_v4()));
        let snap = temp.join("snap/codex");
        let version = snap.join("versions/1");
        let launcher = temp.join("bin/codex");
        fs::create_dir_all(&version).expect("create snap version directory");
        fs::create_dir_all(launcher.parent().unwrap()).expect("create launcher directory");
        symlink("versions/1", snap.join("current")).expect("create current symlink");
        fs::write(&launcher, "#!/bin/sh\nexit 0\n").expect("write fake launcher");
        fs::set_permissions(&launcher, fs::Permissions::from_mode(0o644))
            .expect("make launcher non-executable");

        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut target = super::resolve_client_target(repo, "codex", false)
            .unwrap()
            .target;
        target.output_path_env_var = None;
        target.output_directory_env_var = None;
        target.default_output = temp.join("default/config.toml").display().to_string();
        target.fallback_directory = Some(snap.display().to_string());
        target.fallback_launcher = Some(launcher.display().to_string());
        assert_eq!(
            super::resolve_output_path(repo, &target, None).unwrap(),
            temp.join("default/config.toml")
        );

        fs::set_permissions(&launcher, fs::Permissions::from_mode(0o755))
            .expect("make launcher executable");
        assert_eq!(
            super::resolve_output_path(repo, &target, None).unwrap(),
            snap.join("current/config.toml")
        );
        fs::remove_dir_all(&temp).ok();
    }

    #[test]
    fn resolve_output_path_prefers_explicit_path() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let target = resolve_client_target(repo, "vscode", false).unwrap().target;
        let explicit = repo.join("custom/mcp.json");
        assert_eq!(
            resolve_output_path(repo, &target, Some(&explicit)).unwrap(),
            explicit
        );
    }

    #[test]
    fn resolve_client_target_auto_prefers_workspace_marker() {
        let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let repo = std::env::temp_dir().join("amai-test-resolve-client-target");
        let _ = std::fs::remove_dir_all(&repo);
        std::fs::create_dir_all(repo.join(".vscode")).unwrap();
        std::fs::create_dir_all(repo.join("config")).unwrap();
        std::fs::copy(
            base.join("config/client_targets.toml"),
            repo.join("config/client_targets.toml"),
        )
        .unwrap();
        let resolution = resolve_client_target(&repo, "auto", false).unwrap();
        assert_eq!(resolution.client_key, "vscode");
        assert!(resolution.auto_selected);
        assert!(resolution.reason.starts_with("workspace_marker:"));
        let _ = std::fs::remove_dir_all(&repo);
    }

    #[test]
    fn detection_score_requires_some_signal() {
        let target = super::ClientTarget {
            display_name: "Example".to_string(),
            default_output: "${repo_root}/tmp/example.json".to_string(),
            install_scope: "workspace_local".to_string(),
            priority: 50,
            tier: None,
            detect_env_vars: Vec::new(),
            detect_workspace_markers: vec!["missing-marker".to_string()],
            detect_home_markers: Vec::new(),
            output_path_env_var: None,
            output_directory_env_var: None,
            fallback_directory: None,
            fallback_launcher: None,
            startup_instructions: None,
        };
        let repo = PathBuf::from("/tmp/amai-nonexistent");
        let home = PathBuf::from("/tmp/amai-home-nonexistent");
        assert!(detection_score(&repo, &home, &target).is_none());
    }

    #[cfg(unix)]
    #[test]
    fn workspace_preflight_rejects_managed_directory_and_config_symlink_escape() {
        use std::os::unix::fs::symlink;
        let temp =
            std::env::temp_dir().join(format!("amai-workspace-preflight-{}", Uuid::new_v4()));
        let workspace = temp.join("workspace");
        let outside = temp.join("outside");
        fs::create_dir_all(&workspace).expect("create workspace");
        fs::create_dir_all(&outside).expect("create outside directory");
        symlink(&outside, workspace.join(".amai")).expect("create managed directory symlink");
        assert!(super::preflight_workspace_managed_paths(&workspace, "opencode").is_err());
        fs::remove_file(workspace.join(".amai")).expect("remove managed directory symlink");

        let outside_config = outside.join("opencode.json");
        fs::write(&outside_config, "{}\n").expect("create outside config");
        symlink(&outside_config, workspace.join("opencode.json")).expect("create config symlink");
        assert!(
            super::preflight_workspace_config_symlink(
                &workspace.join("opencode.json"),
                &workspace,
                "workspace_local"
            )
            .is_err()
        );
        assert!(
            super::preflight_workspace_config_symlink(
                &workspace.join("opencode.json"),
                &workspace,
                "user_global"
            )
            .is_ok()
        );
        fs::remove_dir_all(&temp).ok();
    }

    #[test]
    fn opencode_plugin_ownership_validation_fails_closed_on_unowned_or_edited_files() {
        let workspace = Path::new("/tmp/project");
        let amai_root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let rendered = super::render_opencode_continuity_plugin(workspace, amai_root);
        assert!(
            super::validate_opencode_managed_plugin("export const userPlugin = true;", &rendered,)
                .expect("unowned file is not owned by Amai")
                .is_none()
        );
        assert!(
            super::validate_opencode_managed_plugin(&rendered, &rendered)
                .expect("valid managed block")
                .is_some()
        );

        let previous = super::render_previous_opencode_plugin_without_live_source_kind(&rendered)
            .expect("current renderer should derive the one known previous version");
        assert!(!previous.contains("--token-source-kind"));
        assert!(previous.contains("\nconst startup = `"));
        assert!(!previous.contains("\n    const startup = `"));
        assert!(
            super::validate_opencode_managed_plugin(&previous, &rendered)
                .expect("exact previous Amai rendering is migratable")
                .is_some()
        );

        let previous_edited = previous.replace("session.created", "session.deleted");
        let (_, previous_rest) = previous_edited.split_once('\n').expect("previous header");
        let (previous_payload, previous_trailing) = previous_rest
            .split_once("// /AMAI MANAGED OPENCODE CONTINUITY v1")
            .expect("previous end marker");
        let previous_edited_with_valid_hash = format!(
            "{}{}\n{}{}{}",
            super::OPENCODE_PLUGIN_MARKER_PREFIX,
            super::hex_sha256(previous_payload.as_bytes()),
            previous_payload,
            super::OPENCODE_PLUGIN_END_MARKER,
            previous_trailing
        );
        let previous_edit_error = super::validate_opencode_managed_plugin(
            &previous_edited_with_valid_hash,
            &rendered,
        )
        .expect_err("prior plugin with any non-source-kind edit is not migratable");
        assert!(previous_edit_error.to_string().contains("expected renderer"));

        let edited = rendered.replace("session.created", "session.deleted");
        let error = super::validate_opencode_managed_plugin(&edited, &rendered)
            .expect_err("edited managed plugin must be rejected");
        assert!(error.to_string().contains("checksum mismatch"));

        let duplicated = format!("{rendered}{rendered}");
        assert!(super::validate_opencode_managed_plugin(&duplicated, &rendered).is_err());

        let forged = rendered.replace("session.created", "session.deleted");
        let forged_payload = forged
            .split_once('\n')
            .expect("managed header")
            .1
            .split_once("// /AMAI MANAGED OPENCODE CONTINUITY v1")
            .expect("managed end marker")
            .0;
        let forged_with_matching_hash = format!(
            "// AMAI MANAGED OPENCODE CONTINUITY v1 sha256={}\n{}// /AMAI MANAGED OPENCODE CONTINUITY v1\n",
            super::hex_sha256(forged_payload.as_bytes()),
            forged_payload
        );
        let error = super::validate_opencode_managed_plugin(&forged_with_matching_hash, &rendered)
            .expect_err("self-consistent but unexpected payload must be rejected");
        assert!(error.to_string().contains("expected renderer"));

        let malformed = rendered.replace(
            "// /AMAI MANAGED OPENCODE CONTINUITY v1",
            "// wrong end marker",
        );
        assert!(super::validate_opencode_managed_plugin(&malformed, &rendered).is_err());
    }

    #[test]
    fn client_lifecycle_journal_resumes_same_operation_and_rejects_conflicting_operation() {
        let temp =
            std::env::temp_dir().join(format!("amai-lifecycle-journal-test-{}", Uuid::new_v4()));
        let state_root = temp.join("state");
        let workspace = temp.join("workspace");
        fs::create_dir_all(&workspace).expect("create workspace");
        let output = workspace.join("config.json");

        let mut first = super::ClientLifecycleTxn::begin_at(
            &state_root,
            "opencode",
            &workspace,
            &output,
            "connect",
        )
        .expect("begin connect transaction");
        let transaction_id = first.transaction_id().to_string();
        first
            .set_phase("client_config_written")
            .expect("persist phase");

        let mut resumed = super::ClientLifecycleTxn::begin_at(
            &state_root,
            "opencode",
            &workspace,
            &output,
            "connect",
        )
        .expect("resume same connect transaction");
        assert_eq!(resumed.transaction_id(), transaction_id);
        assert_eq!(resumed.record.phase, "client_config_written");
        assert!(
            super::ClientLifecycleTxn::begin_at(
                &state_root,
                "opencode",
                &workspace,
                &output,
                "disconnect",
            )
            .is_err(),
            "opposite operation must not overtake an unfinished transaction"
        );

        resumed
            .set_phase("ready_to_commit")
            .expect("mark resumed transaction ready to commit");
        resumed.commit().expect("commit resumed transaction");
        let mut disconnect = super::ClientLifecycleTxn::begin_at(
            &state_root,
            "opencode",
            &workspace,
            &output,
            "disconnect",
        )
        .expect("begin disconnect after prior transaction committed");
        disconnect
            .set_phase("ready_to_commit")
            .expect("mark disconnect transaction ready to commit");
        disconnect.commit().expect("commit disconnect transaction");
        fs::remove_dir_all(&temp).ok();
    }

    #[test]
    fn kimi_hook_dispatcher_is_generic_and_config_merge_fails_closed() {
        let temp_root = std::env::temp_dir().join(format!("amai-kimi-dispatch-{}", Uuid::new_v4()));
        fs::create_dir_all(&temp_root).expect("create temp root");
        let amai_root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let script = super::resolve_kimi_code_session_hook_script(amai_root)
            .expect("tracked dispatcher must be present and valid");
        let script_text = fs::read_to_string(&script).expect("read dispatcher");
        assert!(script_text.contains("jq -er '.cwd"));
        assert!(script_text.contains("[ -e \"$probe/.git\" ]"));
        assert!(script_text.contains("mcpServers.amai"));
        assert!(!script_text.contains("/tmp/project"));

        let kimi_home = temp_root.join("kimi");
        fs::create_dir_all(&kimi_home).expect("create Kimi home");
        let config = kimi_home.join("config.toml");
        let malformed = "default_model = \"x\"\n# AMAI MANAGED KIMI SESSION HOOK v1\n";
        fs::write(&config, malformed).expect("write malformed config");
        let before = fs::read(&config).expect("read original config");
        let error = super::ensure_kimi_code_session_hook_in(&script, &kimi_home)
            .expect_err("unmatched marker must fail closed");
        assert!(
            error
                .to_string()
                .contains("ambiguous Amai Kimi hook markers")
        );
        assert_eq!(fs::read(&config).expect("read preserved config"), before);
        fs::remove_dir_all(&temp_root).ok();
    }

    #[test]
    fn renders_opencode_session_created_hook_with_exact_thread_binding() {
        let plugin = super::render_opencode_continuity_plugin(
            Path::new("/tmp/project"),
            Path::new("/tmp/amai"),
        );
        assert!(plugin.contains("event.type === \"session.created\""));
        assert!(plugin.contains("AMAI_PLATFORM_THREAD_ID: sessionID"));
        assert!(plugin.contains("await runStartup(sessionID)"));
        assert!(plugin.contains("existsSync(disabledMarker)"));
        assert!(plugin.contains("existsSync(inProgressMarker)"));
        assert!(plugin.contains("const workspaceRoot = \"/tmp/project\""));
        assert!(plugin.contains("const amaiRoot = \"/tmp/amai\""));
        assert!(plugin.contains("`${amaiRoot}/scripts/continuity_startup.sh`"));
        assert!(plugin.contains("\"--token-source-kind\", \"live_continuity_startup\""));
        assert!(plugin.contains("reject(new Error"));
    }

    #[test]
    fn renders_kimi_code_session_hook_script_with_exact_thread_binding() {
        let script_path =
            super::resolve_kimi_code_session_hook_script(Path::new(env!("CARGO_MANIFEST_DIR")))
                .expect("tracked hook script must be available without mutation");
        let script = fs::read_to_string(&script_path).expect("read hook script");
        assert!(script.contains("AMAI_PLATFORM_THREAD_ID=\"$session_id\""));
        assert!(script.contains("continuity_startup.sh"));
        assert!(script.contains("--namespace continuity"));
        assert!(script.contains("--token-source-kind live_continuity_startup"));
        assert!(script.contains("exit 0"));
        assert!(script.contains("session_id"));
        assert!(script.contains("KIMI_CODE_HOME"));
        assert!(script.contains("amai-workspaces.json"));
        assert!(script.contains("amai-continuity.disabled"));
        assert!(script.contains("amai-continuity.in-progress"));
        assert!(script.contains("mcpServers.amai"));
        assert!(!script.contains("/tmp/project"));
    }

    #[test]
    fn canonical_kimi_dispatcher_is_read_only_and_matches_embedded_source() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let script = super::resolve_kimi_code_session_hook_script(repo)
            .expect("canonical dispatcher must resolve without mutation");
        let contents = fs::read_to_string(&script).expect("read tracked dispatcher");
        assert_eq!(
            contents,
            include_str!("../scripts/kimi_code_session_start_hook.sh")
        );
        assert!(contents.contains("amai-workspaces.json"));
        assert!(contents.contains("amai-continuity.disabled"));
        assert!(contents.contains("amai-continuity.in-progress"));
    }

    #[test]
    fn kimi_code_session_hook_merges_into_existing_config_toml() {
        let temp_home = std::env::temp_dir().join(format!("amai-kimi-cfg-test-{}", Uuid::new_v4()));
        let kimi_home = temp_home.join(".kimi-code");
        fs::create_dir_all(&kimi_home).expect("create kimi home");
        let config_path = kimi_home.join("config.toml");
        fs::write(&config_path, "default_model = \"kimi-code/k3\"\n").expect("seed config");
        let script_path = Path::new("/tmp/amai/scripts/kimi_code_session_start_hook.sh");
        let written = super::ensure_kimi_code_session_hook_in(script_path, &kimi_home)
            .expect("hook config must merge");
        let content = fs::read_to_string(&written).expect("read merged config");
        assert!(content.contains("default_model = \"kimi-code/k3\""));
        assert!(content.contains("AMAI MANAGED KIMI SESSION HOOK v1"));
        assert!(content.contains("[[hooks]]"));
        assert!(content.contains("event = \"SessionStart\""));
        assert!(content.contains("kimi_code_session_start_hook.sh"));
        // Re-run must replace the managed block, not duplicate it.
        super::ensure_kimi_code_session_hook_in(script_path, &kimi_home)
            .expect("second merge must succeed");
        let content2 = fs::read_to_string(&written).expect("read re-merged config");
        assert_eq!(
            content2
                .matches("AMAI MANAGED KIMI SESSION HOOK v1")
                .count(),
            2
        );
        assert_eq!(content2.matches("[[hooks]]").count(), 1);
        fs::remove_dir_all(&temp_home).ok();
    }

    #[test]
    fn renders_vscode_startup_instructions_with_repo_root() {
        let repo = Path::new("/tmp/amai");
        let text =
            render_startup_instructions(repo, repo, "VS Code", "vscode", "vscode_instructions_md")
                .expect("startup instructions must render");
        assert!(text.contains("AMAI MANAGED STARTUP INSTRUCTIONS v2"));
        assert!(text.contains(
            "Перед первым содержательным ответом в новом или resumed чате и дальше перед каждым следующим содержательным ответом:"
        ));
        assert!(text.contains("/AMAI MANAGED STARTUP INSTRUCTIONS v2"));
        assert!(text.contains("amai_continuity_startup"));
        assert!(text.contains("/tmp/amai"));
        assert!(text.contains("pinned source-of-truth"));
        assert!(text.contains("continuity_startup_summary"));
        assert!(text.contains("required_summary_fields"));
        assert!(text.contains("restored_obligations"));
        assert!(text.contains("startup_next_action"));
        assert!(text.contains("execctl_active_lease"));
        assert!(text.contains("lease_owner_state"));
        assert!(text.contains("previous_session_owner"));
        assert!(text.contains("resume_required_return_task"));
        assert!(
            text.contains(
                startup_contract_artifact_path(repo)
                    .display()
                    .to_string()
                    .as_str()
            )
        );
        assert!(
            text.contains(
                startup_agent_contract_artifact_path(repo)
                    .display()
                    .to_string()
                    .as_str()
            )
        );
        assert!(text.contains("machine-readable startup contract"));
        assert!(text.contains("compact agent contract"));
        assert!(text.contains("workspace_contract_required_before_tool_call = true"));
        assert!(text.contains("missing_or_unreadable_fail_closed = true"));
        assert!(text.contains("sha256_mismatch_fail_closed = true"));
        assert!(text.contains(".amai/continuity/project-chat-startup-state.json"));
        assert!(text.contains(
            "`workspace_runtime_state_artifact_version` должен быть `workspace-startup-runtime-state-v4`"
        ));
        assert!(text.contains("его пишет `amai_continuity_startup`"));
        assert!(text.contains("он обязан нести `continuity_startup_summary`"));
        assert!(text.contains("startup_execution_gate"));
        assert!(text.contains("startup_execution_gate.must_follow_startup_next_action != true"));
        assert!(text.contains("startup_execution_gate.unrelated_work_allowed != false"));
        assert!(text.contains("startup_execution_gate.must_read_prompt_text_before_reply != true"));
        assert!(text.contains("startup_execution_gate.no_silent_drop != true"));
        assert!(text.contains(
            "startup_execution_gate.required_action_kind_when_resume_required == \"resume_required_return_task\""
        ));
        assert!(
            text.contains("startup_next_action.action_kind == \"resume_required_return_task\"")
        );
        assert!(text.contains("materialize `continuity_handoff`"));
        assert!(text.contains("pending_return_queue"));
        assert!(text.contains("не продолжай её по инерции"));
        assert!(text.contains("agent_workflow_guard.guard_version = \"agent-workflow-guard-v2\""));
        assert!(text.contains("workflow_promotion_state.source_event_match = true"));
        assert!(text.contains("analysis -> plan -> team_critique -> implementation"));
        assert!(text.contains("team_verification -> fix -> reverify -> final_audit -> report"));
        assert!(text.contains("user_goal"));
        assert!(text.contains("completion_criteria"));
        assert!(text.contains("architect"));
        assert!(text.contains("devops_if_applicable"));
        assert!(text.contains("согласовано, замечаний нет"));
        assert!(text.contains("недостатков не найдено"));
        assert!(text.contains("./scripts/proof_workflow_before_report.sh"));
        assert!(text.contains("./scripts/proof_specialist_signoff.sh"));
        assert!(text.contains("official/primary"));
        assert!(text.contains("local corroboration"));
        assert!(text.contains(
            "subagents/specialists: only explicit local-or-allowed contour; language en"
        ));
        assert!(text.contains("gate_semantics_consistent != true"));
        assert!(text.contains("gate_semantics_consistent_true_required = true"));
        assert!(text.contains("./scripts/continuity_startup_state.sh --repo-root"));
        assert!(text.contains("tool_execution_failed"));
        assert!(text.contains("no continuity import found for"));
        assert!(text.contains("Transport closed"));
        assert!(text.contains("./scripts/continuity_startup.sh --repo-root"));
        assert!(text.contains("requires_namespace_argument = true"));
        assert!(text.contains("Stale-success guard"));
        assert!(text.contains("detect_after_any_success = true"));
        assert!(text.contains("local_cli_unavailable_blocks_report = true"));
        assert!(text.contains("при SHA"));
        assert!(text.contains("agent_workflow_guard"));
        assert!(text.contains("workflow_promotion_state"));
        assert!(text.contains("event-match"));
        assert!(text.contains("gate_semantics_consistent"));
        assert!(text.contains("local_cli_success_replaces_stale_mcp_success = true"));
        assert!(text.contains("stale_embedded_mcp_session"));
        assert!(text.contains("local_cli_success_replaces_transport_failure = true"));
        assert!(text.contains("same_session_continuation_allowed_after_local_success = true"));
        assert!(text.contains("operator_action_required_after_local_success = false"));
        assert!(text.contains("must_request_mcp_reconnect_after_local_success = false"));
        assert!(text.contains("reconnect_helper_diagnostic_only_after_local_success = true"));
        assert!(text.contains("must_continue_from_local_startup_payload = true"));
        assert!(text.contains("./scripts/reconnect_local.sh --client vscode"));
        assert!(text.contains("./scripts/amai_exec.sh bootstrap reconnect --client vscode --yes"));
        let expected_sha = startup_contract_sha256(&mcp::project_chat_startup_contract())
            .expect("startup contract hash");
        assert!(text.contains(expected_sha.as_str()));
        assert!(text.contains("previous_session_owner_must_follow_startup_next_action = true"));
        assert!(text.contains("no_silent_drop = true"));
        assert!(text.contains("./scripts/client_budget_gate.sh"));
        assert!(text.contains("must_check_before_each_substantive_reply = true"));
        assert!(text.contains("continuity_write_exempt_from_reply_guard = true"));
        assert!(text.contains("continuity_write_required_before_rotate = true"));
        assert!(
            text.contains("continuity import, continuity handoff, observe /api/continuity-handoff")
        );
        assert!(text.contains("--enforce-reply-gate"));
        assert!(text.contains("--enforce-online-reply-prefix"));
        assert!(text.contains("guard_enforcement_exit_on_blocking = true"));
        assert!(text.contains("required_reply_prefix_source = disabled_by_project_policy"));
        assert!(text.contains("required_reply_prefix_non_empty = false"));
        assert!(text.contains("reply_prefix_preflight_blocks_substantive_reply = false"));
        assert!(text.contains("output_prefix_enforcement_mode = disabled_by_project_policy"));
        assert!(text.contains("KPI-prefix больше не требуется"));
        assert!(text.contains("fail-closed preflight по нему отключён"));
        assert!(text.contains("output_prefix_host_enforced = false"));
        assert!(text.contains("./scripts/client_budget_root_cause.sh"));
        assert!(text.contains("must_prefer_compact_diagnostics_over_full_snapshot = true"));
        assert!(text.contains("client_budget_reply_gate.reply_execution_gate"));
        assert!(text.contains("Gate version pinned: `client-reply-budget-gate-v1`"));
        assert!(text.contains("reply_execution_gate.reply_prefix"));
        assert!(text.contains("direct answer first"));
        assert!(text.contains("no unrequested recap"));
        assert!(text.contains("no repeated known context"));
        assert!(text.contains("stale старше `10` секунд"));
        assert!(text.contains("stale_guard_requires_refresh = true"));
        assert!(text.contains("Client-budget blocked reply mechanism removed"));
        assert!(text.contains("reply_blocking_removed = true"));
        assert!(text.contains("tool_turn_blocking_removed = true"));
        assert!(text.contains("User-visible blocked wait template использовать запрещено"));
        assert!(text.contains("amai_context_pack"));
        assert!(text.contains("current normalized same-thread advisory labels"));
        assert!(
            text.contains(
                "non-binding human-readable snapshot канонического shared advisory source"
            )
        );
        assert!(!text.contains("новый чат нужен сейчас"));
        assert!(!text.contains("новый чат рекомендован"));
        assert!(text.contains("advisory/compact pressure signal"));
        assert!(text.contains("full_scale_client_truth_required = true"));
        assert!(text.contains("внутренним Amai-slice"));
        assert!(
            text.len() < 11000,
            "startup instruction length = {}",
            text.len()
        );
    }

    #[test]
    fn renders_machine_readable_startup_contract_artifact() {
        let repo = Path::new("/tmp/amai");
        let (text, sha256) =
            render_startup_contract_artifact(repo, repo).expect("startup contract must render");
        let payload: Value = serde_json::from_str(&text).expect("startup contract json");
        assert_eq!(
            payload["artifact_version"],
            json!("workspace-startup-contract-v1")
        );
        assert_eq!(payload["repo_root"], json!("/tmp/amai"));
        assert_eq!(payload["startup_contract_sha256"], json!(sha256));
        assert_eq!(
            payload["startup_contract_sha256"],
            json!(startup_contract_sha256(&payload["startup_contract"]).expect("recompute contract SHA")),
            "the declared SHA must be over the compact serialized contract object, not the envelope"
        );
        assert_eq!(
            payload["startup_contract"]["artifact_enforcement"]["workspace_contract_relative_path"],
            json!(".amai/onboarding/project-chat-startup-contract.json")
        );
        assert_eq!(
            payload["startup_contract"]["agent_workflow_guard"]["guard_version"],
            json!("agent-workflow-guard-v2")
        );
        assert_eq!(
            payload["startup_contract"]["agent_workflow_guard"]["planning"]["specialist_consensus_required_before_implementation"],
            json!(true)
        );
        assert_eq!(
            payload["startup_contract"]["agent_workflow_guard"]["workflow_cycle"]["ordered_stage_codes"],
            json!([
                "analysis",
                "plan",
                "team_critique",
                "implementation",
                "team_verification",
                "fix",
                "reverify",
                "final_audit",
                "report"
            ])
        );
        assert_eq!(
            payload["startup_contract"]["agent_workflow_guard"]["team_critique"]["approval_status_label_before_implementation"],
            json!("согласовано, замечаний нет")
        );
        assert_eq!(
            payload["startup_contract"]["agent_workflow_guard"]["promotion_identity"]["runtime_state_field"],
            json!("workflow_promotion_state")
        );
        assert_eq!(
            payload["startup_contract"]["agent_workflow_guard"]["promotion_identity"]["source_event_match_required"],
            json!(true)
        );
        assert_eq!(
            payload["startup_contract"]["agent_workflow_guard"]["promotion_identity"]["workflow_promotion_event_id_field"],
            json!("workflow_promotion_event_id")
        );
        assert_eq!(
            payload["startup_contract"]["agent_workflow_guard"]["report_gate"]["workflow_before_report_guard_command"],
            json!("./scripts/proof_workflow_before_report.sh")
        );
        assert_eq!(
            payload["startup_contract"]["agent_workflow_guard"]["report_gate"]["specialist_signoff_materialize_command"],
            json!("./scripts/materialize_specialist_signoff.sh")
        );
        assert_eq!(
            payload["startup_contract"]["agent_workflow_guard"]["report_gate"]["specialist_signoff_trust_provision_command"],
            json!("./scripts/provision_specialist_signoff_trust.sh")
        );
        assert_eq!(
            payload["startup_contract"]["artifact_enforcement"]["missing_or_unreadable_fail_closed"],
            json!(true)
        );
        assert_eq!(
            payload["recommended_startup_call"]["arguments"]["repo_root"],
            json!("/tmp/amai")
        );
        assert_eq!(
            payload["startup_contract"]["resume_enforcement"]["required_action_kind_when_resume_required"],
            json!("resume_required_return_task")
        );
        assert_eq!(
            payload["startup_contract"]["startup_execution_gate_enforcement"]["required_task_set_nonempty_when_resume_required"],
            json!(true)
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["blocking_reply_contract_field"],
            json!("blocking_reply_contract")
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["blocking_reply_contract_version"],
            json!(working_state::CLIENT_BUDGET_BLOCKING_REPLY_CONTRACT_VERSION)
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["blocking_reply_response_kind"],
            Value::Null
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["reply_blocking_removed"],
            json!(true)
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["tool_turn_blocking_removed"],
            json!(true)
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["blocking_reply_max_sentences"],
            json!(0)
        );
        assert_eq!(
            payload["startup_contract"]["runtime_state_artifact"]["workspace_runtime_state_relative_path"],
            json!(".amai/continuity/project-chat-startup-state.json")
        );
        assert_eq!(
            payload["startup_contract"]["runtime_state_artifact"]["workspace_runtime_state_artifact_version"],
            json!("workspace-startup-runtime-state-v4")
        );
        assert_eq!(
            payload["startup_contract"]["runtime_state_artifact"]["source_summary_field"],
            json!("continuity_startup_summary")
        );
        assert_eq!(
            payload["startup_contract"]["runtime_state_artifact"]["startup_execution_gate_field"],
            json!("startup_execution_gate")
        );
        assert_eq!(
            payload["startup_contract"]["runtime_state_artifact"]["inspection_fallback_cli"]["command"],
            json!("continuity startup-state")
        );
        assert_eq!(
            payload["startup_contract"]["runtime_state_artifact"]["inspection_fallback_cli"]["shell_command"],
            json!("./scripts/continuity_startup_state.sh")
        );
        assert_eq!(
            payload["startup_contract"]["runtime_state_artifact"]["gate_semantics_consistent_field"],
            json!("gate_semantics_consistent")
        );
        assert_eq!(
            payload["startup_contract"]["runtime_state_artifact"]["gate_semantics_consistent_true_required"],
            json!(true)
        );
        assert_eq!(
            payload["startup_contract"]["startup_execution_gate_enforcement"]["gate_field"],
            json!("startup_execution_gate")
        );
        assert_eq!(
            payload["startup_contract"]["startup_execution_gate_enforcement"]["must_follow_field"],
            json!("must_follow_startup_next_action")
        );
        assert_eq!(
            payload["startup_contract"]["startup_execution_gate_enforcement"]["unrelated_work_allowed_field"],
            json!("unrelated_work_allowed")
        );
        assert_eq!(
            payload["startup_contract"]["startup_execution_gate_enforcement"]["must_read_prompt_text_before_reply_field"],
            json!("must_read_prompt_text_before_reply")
        );
        assert_eq!(
            payload["startup_contract"]["startup_execution_gate_enforcement"]["required_action_kind_field"],
            json!("required_action_kind_when_resume_required")
        );
        assert_eq!(
            payload["startup_contract"]["startup_execution_gate_enforcement"]["no_silent_drop_field"],
            json!("no_silent_drop")
        );
        assert_eq!(
            payload["startup_contract"]["startup_execution_gate_enforcement"]["blocking_true_requires_must_follow"],
            json!(true)
        );
        assert_eq!(
            payload["startup_contract"]["startup_execution_gate_enforcement"]["blocking_true_blocks_unrelated_work"],
            json!(true)
        );
        assert_eq!(
            payload["startup_contract"]["startup_execution_gate_enforcement"]["must_follow_true_blocks_unrelated_work"],
            json!(true)
        );
        assert_eq!(
            payload["startup_contract"]["startup_execution_gate_enforcement"]["required_action_kind_resume_required_value"],
            json!("resume_required_return_task")
        );
        assert_eq!(
            payload["startup_contract"]["contract_version"],
            json!("continuity-startup-contract-v20")
        );
        assert_eq!(
            payload["startup_contract"]["tool_runtime_reconcile"]["error_class"],
            json!("tool_execution_failed")
        );
        assert_eq!(
            payload["startup_contract"]["tool_runtime_reconcile"]["error_detail_contains"],
            json!("no continuity import found for")
        );
        assert_eq!(
            payload["startup_contract"]["tool_runtime_reconcile"]["transport_error_detail_contains"],
            json!("Transport closed")
        );
        assert_eq!(
            payload["startup_contract"]["tool_runtime_reconcile"]["success_payload_stale_runtime_artifact"]
                ["detect_after_any_success"],
            json!(true)
        );
        assert_eq!(
            payload["startup_contract"]["tool_runtime_reconcile"]["success_payload_stale_runtime_artifact"]
                ["local_cli_success_replaces_stale_mcp_success"],
            json!(true)
        );
        assert_eq!(
            payload["startup_contract"]["tool_runtime_reconcile"]["success_payload_stale_runtime_artifact"]
                ["local_cli_unavailable_blocks_report"],
            json!(true)
        );
        assert!(
            payload["startup_contract"]["tool_runtime_reconcile"]
                ["success_payload_stale_runtime_artifact"]["stale_conditions"]
                .as_array()
                .is_some_and(|items| items
                    .iter()
                    .any(|item| item == "missing_agent_workflow_guard"))
        );
        assert!(
            payload["startup_contract"]["tool_runtime_reconcile"]
                ["success_payload_stale_runtime_artifact"]["stale_conditions"]
                .as_array()
                .is_some_and(|items| items
                    .iter()
                    .any(|item| item == "missing_working_state_lineage_event_id"))
        );
        assert_eq!(
            payload["startup_contract"]["tool_runtime_reconcile"]["local_cli"]["command"],
            json!("continuity startup")
        );
        assert_eq!(
            payload["startup_contract"]["tool_runtime_reconcile"]["local_cli"]["shell_command"],
            json!("./scripts/continuity_startup.sh")
        );
        assert_eq!(
            payload["startup_contract"]["tool_runtime_reconcile"]["local_cli_success_classification"],
            json!("stale_embedded_mcp_session")
        );
        assert_eq!(
            payload["startup_contract"]["tool_runtime_reconcile"]["local_cli_success_replaces_transport_failure"],
            json!(true)
        );
        assert_eq!(
            payload["startup_contract"]["tool_runtime_reconcile"]["must_request_mcp_reconnect_after_local_success"],
            json!(false)
        );
        assert_eq!(
            payload["startup_contract"]["tool_runtime_reconcile"]["same_session_continuation_allowed_after_local_success"],
            json!(true)
        );
        assert_eq!(
            payload["startup_contract"]["tool_runtime_reconcile"]["operator_action_required_after_local_success"],
            json!(false)
        );
        assert_eq!(
            payload["startup_contract"]["tool_runtime_reconcile"]["reconnect_helper_diagnostic_only_after_local_success"],
            json!(true)
        );
        assert_eq!(
            payload["startup_contract"]["tool_runtime_reconcile"]["reconnect_helper"]["shell_helper_relative_path"],
            json!("./scripts/reconnect_local.sh")
        );
        assert_eq!(
            payload["startup_contract"]["purpose"],
            json!(
                "project-scoped continuity restore plus live client-budget discipline before each substantive reply on a new, resumed, or ongoing work surface"
            )
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["guard_command"],
            json!("observe client-budget-gate")
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["guard_shell_command"],
            json!("./scripts/client_budget_gate.sh")
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["reply_execution_gate_field"],
            json!("reply_execution_gate")
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["reply_execution_gate_version"],
            json!("client-reply-budget-gate-v1")
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["reply_prefix_field"],
            json!("reply_prefix")
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["reply_prefix_enforcement_flag"],
            json!("--enforce-online-reply-prefix")
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["required_reply_prefix_source"],
            json!("disabled_by_project_policy")
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["required_reply_prefix_non_empty"],
            json!(false)
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["reply_prefix_preflight_blocks_substantive_reply"],
            json!(false)
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["output_prefix_enforcement_mode"],
            json!("disabled_by_project_policy")
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["output_prefix_host_enforced"],
            json!(false)
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["reply_budget_mode_field"],
            json!("reply_budget_mode")
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["reply_budget_contract_field"],
            json!("reply_budget_contract")
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["compact_reply_mode_value"],
            json!(working_state::CLIENT_REPLY_BUDGET_MODE_COMPACT_HIGH_SIGNAL)
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["compact_reply_contract_version"],
            json!(working_state::CLIENT_REPLY_BUDGET_CONTRACT_VERSION)
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["compact_diagnostics_command"],
            json!("observe client-budget-root-cause")
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["compact_diagnostics_shell_command"],
            json!("./scripts/client_budget_root_cause.sh")
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["must_prefer_compact_diagnostics_over_full_snapshot"],
            json!(true)
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["guard_enforcement_flag"],
            json!("--enforce-reply-gate")
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["guard_enforcement_exit_on_blocking"],
            json!(true)
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["must_check_before_each_substantive_reply"],
            json!(true)
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["continuity_write_exempt_from_reply_guard"],
            json!(true)
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["continuity_write_required_before_rotate"],
            json!(true)
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["continuity_write_operations"],
            json!([
                "continuity import",
                "continuity handoff",
                "observe /api/continuity-handoff"
            ])
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["max_guard_age_seconds"],
            json!(10)
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["stale_guard_requires_refresh"],
            json!(true)
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["target_control"]["exact_chat_command_pattern"],
            json!("^экономия_(0|10|20|30|40|50|60|70|80|90)%$")
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["target_control"]["cli_command"],
            json!("continuity client-budget-target")
        );
        assert_eq!(
            payload["startup_contract"]["live_client_budget_enforcement"]["target_control"]["shell_command"],
            json!("./scripts/continuity_client_budget_target.sh")
        );
    }

    #[test]
    fn renders_compact_startup_agent_contract_artifact() {
        let repo = Path::new("/tmp/amai");
        let (full_text, sha256) =
            render_startup_contract_artifact(repo, repo).expect("startup contract must render");
        let text = render_startup_agent_contract_artifact(repo, repo)
            .expect("startup agent contract must render");
        let payload: Value = serde_json::from_str(&text).expect("startup agent contract json");

        assert_eq!(
            payload["artifact_version"],
            json!("workspace-startup-agent-contract-v1")
        );
        assert_eq!(
            payload["full_startup_contract_relative_path"],
            json!(".amai/onboarding/project-chat-startup-contract.json")
        );
        assert_eq!(payload["full_startup_contract_sha256"], json!(sha256));
        assert_eq!(
            payload["runtime_state_artifact"]["workspace_runtime_state_artifact_version"],
            json!("workspace-startup-runtime-state-v4")
        );
        assert_eq!(
            payload["agent_workflow_guard"]["guard_version"],
            json!("agent-workflow-guard-v2")
        );
        assert_eq!(
            payload["agent_workflow_guard"]["report_gate"]["workflow_before_report_guard_command"],
            json!("./scripts/proof_workflow_before_report.sh")
        );
        assert_eq!(
            payload["agent_workflow_guard"]["team_verification"]["approval_status_label_after_verification"],
            json!("недостатков не найдено")
        );
        assert_eq!(
            payload["agent_workflow_guard"]["promotion_identity"]["runtime_state_field"],
            json!("workflow_promotion_state")
        );
        assert_eq!(
            payload["compact_runtime_pointers"]["compact_diagnostics_command"],
            json!("observe client-budget-root-cause")
        );
        assert_eq!(
            payload["compact_runtime_pointers"]["compact_diagnostics_shell_command"],
            json!("./scripts/client_budget_root_cause.sh")
        );
        assert_eq!(
            payload["compact_runtime_pointers"]["reconcile_local_cli_shell_command"],
            json!("./scripts/continuity_startup.sh")
        );
        assert_eq!(
            payload["compact_runtime_pointers"]["stale_success_detect_after_any_success"],
            json!(true)
        );
        assert_eq!(
            payload["compact_runtime_pointers"]["stale_success_replaces_mcp_success"],
            json!(true)
        );
        assert_eq!(
            payload["compact_runtime_pointers"]["stale_success_local_cli_unavailable_blocks_report"],
            json!(true)
        );
        assert!(
            payload["compact_runtime_pointers"]["stale_success_conditions"]
                .as_array()
                .is_some_and(|items| items
                    .iter()
                    .any(|item| item == "missing_agent_workflow_guard"))
        );
        assert_eq!(
            payload["compact_runtime_pointers"]["startup_state_fallback_shell_command"],
            json!("./scripts/continuity_startup_state.sh")
        );
        assert_eq!(
            payload["compact_runtime_pointers"]["guard_command"],
            json!("observe client-budget-gate")
        );
        assert_eq!(
            payload["compact_runtime_pointers"]["guard_shell_command"],
            json!("./scripts/client_budget_gate.sh")
        );
        assert_eq!(
            payload["compact_runtime_pointers"]["reply_prefix_field"],
            json!("reply_prefix")
        );
        assert_eq!(
            payload["compact_runtime_pointers"]["reply_prefix_enforcement_flag"],
            json!("--enforce-online-reply-prefix")
        );
        assert_eq!(
            payload["compact_runtime_pointers"]["required_reply_prefix_source"],
            json!("disabled_by_project_policy")
        );
        assert_eq!(
            payload["compact_runtime_pointers"]["client_budget_target_exact_chat_command_pattern"],
            json!("^экономия_(0|10|20|30|40|50|60|70|80|90)%$")
        );
        assert_eq!(
            payload["compact_runtime_pointers"]["client_budget_target_cli_command"],
            json!("continuity client-budget-target")
        );
        assert!(
            text.len() < full_text.len(),
            "startup agent contract must be smaller than full contract"
        );
    }

    #[test]
    fn renders_machine_readable_agent_preflight_contract_artifact() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let (text, sha256) = render_agent_preflight_contract_artifact(repo, repo)
            .expect("agent preflight contract must render");
        let payload: Value = serde_json::from_str(&text).expect("agent preflight json");
        assert_eq!(
            payload["artifact_version"],
            json!("workspace-agent-preflight-contract-v1")
        );
        assert_eq!(
            payload["preflight_contract_sha256_scope"],
            json!("preflight_contract object only")
        );
        assert_eq!(payload["preflight_contract_sha256"], json!(sha256));
        assert_eq!(
            payload["preflight_contract"]["contract_version"],
            json!("agent-preflight-contract-v1")
        );
        assert_eq!(
            payload["preflight_contract"]["status_sources"]["status_snapshot_path"],
            json!("docs/IMPLEMENTATION_STATUS.md")
        );
        assert_eq!(
            payload["preflight_contract"]["refresh_commands"]["shell_command"],
            json!("./scripts/agent_preflight.sh")
        );
        assert_eq!(
            payload["preflight_contract"]["runtime_state_artifact"]["workspace_runtime_state_relative_path"],
            json!(".amai/onboarding/project-agent-preflight-state.json")
        );
        assert_eq!(
            payload["preflight_contract"]["required_documents"][0]["path"],
            json!("AGENTS.md")
        );
    }

    #[test]
    fn renders_agent_preflight_state_artifact_with_live_stage_snapshot() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let text =
            render_agent_preflight_state_artifact(repo, repo).expect("agent preflight state");
        let payload: Value = serde_json::from_str(&text).expect("agent preflight state json");
        assert_eq!(
            payload["artifact_version"],
            json!("workspace-agent-preflight-state-v1")
        );
        assert_eq!(
            payload["agent_preflight_summary"]["status_snapshot_path"],
            json!("docs/IMPLEMENTATION_STATUS.md")
        );
        assert!(
            payload["agent_preflight_summary"]["stage_checklist"]
                .as_array()
                .is_some_and(|items| !items.is_empty())
        );
        let stage_progress_state = payload["agent_preflight_summary"]["stage_progress_state"]
            .as_str()
            .expect("stage_progress_state must be surfaced");
        assert!(
            matches!(
                stage_progress_state,
                "next_stage_required" | "all_stages_closed"
            ),
            "unexpected stage_progress_state: {stage_progress_state}"
        );
        if stage_progress_state == "next_stage_required" {
            assert!(
                payload["agent_preflight_summary"]["next_required_stage"]["label"]
                    .as_str()
                    .is_some_and(|label| !label.is_empty())
            );
            assert!(
                payload["agent_preflight_summary"]["next_stage_ready_mechanisms"]
                    .as_array()
                    .is_some_and(|items| !items.is_empty())
            );
        } else {
            assert!(payload["agent_preflight_summary"]["next_required_stage"].is_null());
            assert!(
                payload["agent_preflight_summary"]["next_stage_ready_mechanisms"]
                    .as_array()
                    .is_some_and(|items| items.is_empty())
            );
            assert!(
                payload["agent_preflight_summary"]["stage_checklist"]
                    .as_array()
                    .is_some_and(|items| items
                        .iter()
                        .all(|item| item["checked"].as_bool() == Some(true)))
            );
        }
        assert!(
            payload["source_documents"]
                .as_array()
                .is_some_and(|items| items.iter().any(|item| item["path"] == json!("AGENTS.md")))
        );
    }

    #[test]
    fn renders_external_workspace_startup_artifacts_with_helper_repo_paths() {
        let helper_repo = Path::new("/tmp/amai-helper");
        let workspace = Path::new("/tmp/bug-bounty");
        let (contract_text, contract_sha) =
            render_startup_contract_artifact(workspace, helper_repo)
                .expect("external startup contract must render");
        let contract: Value =
            serde_json::from_str(&contract_text).expect("external startup contract json");
        assert_eq!(contract["repo_root"], json!("/tmp/bug-bounty"));
        assert_eq!(contract["startup_contract_sha256"], json!(contract_sha));
        assert_eq!(
            contract["startup_contract"]["tool_runtime_reconcile"]["local_cli"]["shell_command"],
            json!("/tmp/amai-helper/scripts/continuity_startup.sh")
        );
        assert_eq!(
            contract["startup_contract"]["runtime_state_artifact"]["inspection_fallback_cli"]["shell_command"],
            json!("/tmp/amai-helper/scripts/continuity_startup_state.sh")
        );
        assert_eq!(
            contract["startup_contract"]["live_client_budget_enforcement"]["guard_shell_command"],
            json!("/tmp/amai-helper/scripts/client_budget_gate.sh")
        );
        assert_eq!(
            contract["startup_contract"]["live_client_budget_enforcement"]["compact_diagnostics_shell_command"],
            json!("/tmp/amai-helper/scripts/client_budget_root_cause.sh")
        );
        assert_eq!(
            contract["startup_contract"]["live_client_budget_enforcement"]["target_control"]["shell_command"],
            json!("/tmp/amai-helper/scripts/continuity_client_budget_target.sh")
        );

        let agent_text = render_startup_agent_contract_artifact(workspace, helper_repo)
            .expect("external startup agent contract must render");
        let agent: Value =
            serde_json::from_str(&agent_text).expect("external startup agent contract json");
        assert_eq!(
            agent["compact_runtime_pointers"]["guard_shell_command"],
            json!("/tmp/amai-helper/scripts/client_budget_gate.sh")
        );
        assert_eq!(
            agent["compact_runtime_pointers"]["reconcile_local_cli_shell_command"],
            json!("/tmp/amai-helper/scripts/continuity_startup.sh")
        );

        let instructions = render_startup_instructions(
            workspace,
            helper_repo,
            "Codex",
            "codex",
            "codex_agents_snippet",
        )
        .expect("external startup instructions must render");
        assert!(instructions.contains("Workspace = `/tmp/bug-bounty`"));
        assert!(instructions.contains("/tmp/amai-helper/scripts/client_budget_gate.sh"));
        assert!(instructions.contains("/tmp/amai-helper/scripts/continuity_startup.sh"));
        assert!(instructions.contains("/tmp/amai-helper/scripts/reconnect_local.sh --client codex --cwd /tmp/amai-helper --workspace-root /tmp/bug-bounty --yes"));
        assert!(instructions.contains("/tmp/amai-helper/scripts/amai_exec.sh bootstrap reconnect --client codex --cwd /tmp/amai-helper --workspace-root /tmp/bug-bounty --yes"));
    }

    #[test]
    fn startup_artifact_audit_reports_ok_for_matching_install_state() {
        let unique = format!(
            "amai-startup-artifact-audit-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("epoch")
                .as_nanos()
        );
        let repo = std::env::temp_dir().join(unique);
        fs::create_dir_all(&repo).expect("temp repo");

        let startup_contract_path = startup_contract_artifact_path(&repo);
        if let Some(parent) = startup_contract_path.parent() {
            fs::create_dir_all(parent).expect("startup contract dir");
        }
        let (contract_text, contract_sha) =
            render_startup_contract_artifact(&repo, &repo).expect("startup contract");
        fs::write(&startup_contract_path, contract_text).expect("write startup contract");

        let startup_instruction_path =
            repo.join(".github/instructions/amai-continuity-startup.instructions.md");
        if let Some(parent) = startup_instruction_path.parent() {
            fs::create_dir_all(parent).expect("startup instruction dir");
        }
        let startup_instructions = render_startup_instructions(
            &repo,
            &repo,
            "VS Code",
            "vscode",
            "vscode_instructions_md",
        )
        .expect("startup instructions");
        fs::write(&startup_instruction_path, startup_instructions)
            .expect("write startup instructions");

        save_install_state(
            &repo,
            &InstallState {
                package_version: "0.1.0".to_string(),
                repo_revision: "test".to_string(),
                client_key: "vscode".to_string(),
                client_config: repo.join(".vscode/mcp.json").display().to_string(),
                stack_profile: "default".to_string(),
                installed_at_epoch_seconds: 1,
                memory_bridge_path: None,
                memory_bridge_backup_path: None,
                startup_instruction_path: Some(startup_instruction_path.display().to_string()),
                startup_instruction_status: Some(
                    "managed_workspace_instruction_installed".to_string(),
                ),
                startup_contract_path: Some(startup_contract_path.display().to_string()),
                startup_contract_status: Some(
                    "workspace_startup_contract_materialized".to_string(),
                ),
                startup_contract_sha256: Some(contract_sha),
                client_runtime_path: None,
                client_runtime_status: None,
                agent_preflight_contract_path: None,
                agent_preflight_agent_contract_path: None,
                agent_preflight_state_path: None,
                agent_preflight_contract_status: None,
                agent_preflight_contract_sha256: None,
            },
        )
        .expect("save install state");

        let audit = inspect_startup_artifacts(&repo)
            .expect("startup artifact audit")
            .expect("startup artifact audit payload");
        assert_eq!(audit.status, "ok");
        assert_eq!(audit.startup_instruction_contains_expected_sha, Some(true));
        assert_eq!(
            audit.startup_instruction_contains_required_before_tool_call,
            Some(true)
        );
        assert_eq!(
            audit.startup_instruction_contains_missing_fail_closed,
            Some(true)
        );
        assert_eq!(
            audit.startup_instruction_contains_sha_mismatch_fail_closed,
            Some(true)
        );
        assert_eq!(
            audit.startup_instruction_contains_startup_next_action,
            Some(true)
        );
        assert_eq!(
            audit.startup_instruction_contains_required_return_task,
            Some(true)
        );
        assert_eq!(
            audit.startup_instruction_contains_resume_required_action_kind,
            Some(true)
        );
        assert_eq!(
            audit.startup_instruction_contains_execctl_resume_contract_summary,
            Some(true)
        );
        assert_eq!(
            audit.startup_instruction_contains_execctl_resume_obligation,
            Some(true)
        );
        assert_eq!(
            audit.startup_instruction_contains_execctl_active_lease_summary,
            Some(true)
        );
        assert_eq!(
            audit.startup_instruction_contains_lease_owner_state,
            Some(true)
        );
        assert_eq!(
            audit.startup_instruction_contains_previous_session_owner_value,
            Some(true)
        );
        assert_eq!(
            audit.startup_instruction_contains_previous_session_owner_follow,
            Some(true)
        );
        assert_eq!(
            audit.startup_instruction_contains_no_silent_drop,
            Some(true)
        );
        assert_eq!(
            audit.startup_instruction_contains_runtime_state_artifact,
            Some(true)
        );
        assert_eq!(
            audit.startup_instruction_contains_runtime_state_artifact_version,
            Some(true)
        );
        assert_eq!(
            audit.startup_instruction_contains_runtime_state_written_by_tool,
            Some(true)
        );
        assert_eq!(
            audit.startup_instruction_contains_runtime_state_source_summary_field,
            Some(true)
        );
        assert_eq!(
            audit.startup_instruction_contains_project_task_tree,
            Some(true)
        );
        assert_eq!(
            audit.startup_instruction_contains_project_task_tree_summary,
            Some(true)
        );
        assert_eq!(
            audit.startup_instruction_contains_project_task_ledger,
            Some(true)
        );
        assert_eq!(
            audit.startup_instruction_contains_project_task_ledger_summary,
            Some(true)
        );
        assert_eq!(
            audit.startup_instruction_contains_startup_execution_gate,
            Some(true)
        );
        assert_eq!(
            audit.startup_instruction_contains_startup_state_fallback_cli,
            Some(true)
        );
        assert_eq!(
            audit.startup_instruction_contains_gate_field_enforcement,
            Some(true)
        );
        assert_eq!(
            audit.startup_instruction_contains_gate_semantics_consistent,
            Some(true)
        );
        assert_eq!(
            audit.startup_contract_sha_matches_current_contract,
            Some(true)
        );
        assert_eq!(audit.install_state_sha_matches_current_contract, Some(true));
        assert_eq!(audit.startup_contract_enforces_fail_closed, Some(true));
        assert_eq!(
            audit.startup_contract_contains_startup_execution_gate_field,
            Some(true)
        );
        assert_eq!(
            audit.startup_contract_contains_startup_next_action_field,
            Some(true)
        );
        assert_eq!(
            audit.startup_contract_contains_required_return_task_field,
            Some(true)
        );
        assert_eq!(
            audit.startup_contract_contains_resume_required_action_kind,
            Some(true)
        );
        assert_eq!(
            audit.startup_contract_contains_active_lease_owner_state_field,
            Some(true)
        );
        assert_eq!(
            audit.startup_contract_contains_previous_session_owner_value,
            Some(true)
        );
        assert_eq!(
            audit.startup_contract_contains_previous_session_owner_follow,
            Some(true)
        );
        assert_eq!(audit.startup_contract_contains_no_silent_drop, Some(true));
        assert_eq!(
            audit.startup_contract_contains_runtime_state_artifact,
            Some(true)
        );
        assert_eq!(
            audit.startup_contract_contains_runtime_state_artifact_version,
            Some(true)
        );
        assert_eq!(
            audit.startup_contract_contains_startup_execution_gate,
            Some(true)
        );
        assert_eq!(
            audit.startup_contract_contains_startup_state_fallback_cli,
            Some(true)
        );
        assert_eq!(
            audit.startup_contract_contains_gate_semantics_consistent_field,
            Some(true)
        );
        assert_eq!(
            audit.startup_contract_requires_gate_semantics_consistent_true,
            Some(true)
        );
        assert_eq!(
            audit.startup_contract_contains_gate_field_enforcement,
            Some(true)
        );
        assert_eq!(
            audit.startup_contract_enforces_gate_field_semantics,
            Some(true)
        );

        fs::remove_dir_all(&repo).expect("cleanup temp repo");
    }

    #[test]
    fn hermes_compact_startup_instructions_render_as_contract_pointer() {
        let repo = Path::new("/tmp/amai-hermes");
        let instructions =
            render_startup_instructions(repo, repo, "Hermes", "hermes", "hermes_compact_markdown")
                .expect("hermes startup instructions must render");
        assert!(instructions.contains("compact contract-pointer"));
        assert!(instructions.contains("startup_contract_sha256 = \""));
        assert!(instructions.contains("./scripts/client_budget_gate.sh --enforce-reply-gate"));
        assert!(instructions.contains("./scripts/reconnect_local.sh --client hermes"));
        assert!(instructions.contains(".amai/continuity/project-chat-startup-state.json"));
        assert!(!instructions.contains("Exact operator-switch для target режима"));
    }

    #[test]
    fn startup_artifact_audit_reports_ok_for_external_workspace_install_state() {
        let unique = format!(
            "amai-external-startup-artifact-audit-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("epoch")
                .as_nanos()
        );
        let helper_repo = std::env::temp_dir().join(format!("{unique}-helper"));
        let workspace = std::env::temp_dir().join(format!("{unique}-workspace"));
        fs::create_dir_all(&helper_repo).expect("temp helper repo");
        fs::create_dir_all(&workspace).expect("temp workspace");

        let startup_contract_path = startup_contract_artifact_path(&workspace);
        if let Some(parent) = startup_contract_path.parent() {
            fs::create_dir_all(parent).expect("startup contract dir");
        }
        let (contract_text, contract_sha) =
            render_startup_contract_artifact(&workspace, &helper_repo).expect("startup contract");
        fs::write(&startup_contract_path, contract_text).expect("write startup contract");

        let startup_instruction_path = workspace.join("AGENTS.md");
        let startup_instructions = render_startup_instructions(
            &workspace,
            &helper_repo,
            "Codex",
            "codex",
            "codex_agents_snippet",
        )
        .expect("startup instructions");
        fs::write(&startup_instruction_path, startup_instructions)
            .expect("write startup instructions");

        save_install_state(
            &helper_repo,
            &InstallState {
                package_version: "0.1.0".to_string(),
                repo_revision: "test".to_string(),
                client_key: "codex".to_string(),
                client_config: helper_repo.join(".codex/config.toml").display().to_string(),
                stack_profile: "default".to_string(),
                installed_at_epoch_seconds: 1,
                memory_bridge_path: None,
                memory_bridge_backup_path: None,
                startup_instruction_path: Some(startup_instruction_path.display().to_string()),
                startup_instruction_status: Some(
                    "managed_append_instruction_installed".to_string(),
                ),
                startup_contract_path: Some(startup_contract_path.display().to_string()),
                startup_contract_status: Some(
                    "workspace_startup_contract_materialized".to_string(),
                ),
                startup_contract_sha256: Some(contract_sha),
                client_runtime_path: None,
                client_runtime_status: None,
                agent_preflight_contract_path: None,
                agent_preflight_agent_contract_path: None,
                agent_preflight_state_path: None,
                agent_preflight_contract_status: None,
                agent_preflight_contract_sha256: None,
            },
        )
        .expect("save install state");

        let audit = inspect_startup_artifacts(&helper_repo)
            .expect("startup artifact audit")
            .expect("startup artifact audit payload");
        assert_eq!(audit.status, "ok");
        assert_eq!(audit.startup_instruction_contains_expected_sha, Some(true));
        assert_eq!(audit.install_state_sha_matches_current_contract, Some(true));
        assert_eq!(
            audit.startup_contract_sha_matches_current_contract,
            Some(true)
        );

        fs::remove_dir_all(&helper_repo).expect("cleanup helper repo");
        fs::remove_dir_all(&workspace).expect("cleanup workspace");
    }

    #[test]
    fn startup_artifact_audit_accepts_hermes_compact_contract_pointer() {
        let unique = format!(
            "amai-hermes-compact-audit-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("epoch")
                .as_nanos()
        );
        let helper_repo = std::env::temp_dir().join(format!("{unique}-helper"));
        let workspace = std::env::temp_dir().join(format!("{unique}-workspace"));
        fs::create_dir_all(&helper_repo).expect("temp helper repo");
        fs::create_dir_all(&workspace).expect("temp workspace");

        let startup_contract_path = startup_contract_artifact_path(&workspace);
        if let Some(parent) = startup_contract_path.parent() {
            fs::create_dir_all(parent).expect("startup contract dir");
        }
        let (contract_text, contract_sha) =
            render_startup_contract_artifact(&workspace, &helper_repo).expect("startup contract");
        fs::write(&startup_contract_path, contract_text).expect("write startup contract");

        let startup_instruction_path = workspace.join(".hermes.md");
        let startup_instructions = render_startup_instructions(
            &workspace,
            &helper_repo,
            "Hermes",
            "hermes",
            "hermes_compact_markdown",
        )
        .expect("hermes startup instructions");
        fs::write(&startup_instruction_path, startup_instructions)
            .expect("write startup instructions");

        save_install_state(
            &helper_repo,
            &InstallState {
                package_version: "0.1.0".to_string(),
                repo_revision: "test".to_string(),
                client_key: "hermes".to_string(),
                client_config: helper_repo
                    .join(".hermes/config.yaml")
                    .display()
                    .to_string(),
                stack_profile: "default".to_string(),
                installed_at_epoch_seconds: 1,
                memory_bridge_path: None,
                memory_bridge_backup_path: None,
                startup_instruction_path: Some(startup_instruction_path.display().to_string()),
                startup_instruction_status: Some(
                    "managed_workspace_instruction_installed".to_string(),
                ),
                startup_contract_path: Some(startup_contract_path.display().to_string()),
                startup_contract_status: Some(
                    "workspace_startup_contract_materialized".to_string(),
                ),
                startup_contract_sha256: Some(contract_sha),
                client_runtime_path: None,
                client_runtime_status: None,
                agent_preflight_contract_path: None,
                agent_preflight_agent_contract_path: None,
                agent_preflight_state_path: None,
                agent_preflight_contract_status: None,
                agent_preflight_contract_sha256: None,
            },
        )
        .expect("save install state");

        let audit = inspect_startup_artifacts(&helper_repo)
            .expect("startup artifact audit")
            .expect("startup artifact audit payload");
        assert_eq!(audit.status, "ok");
        assert_eq!(audit.startup_instruction_contains_expected_sha, Some(true));
        assert_eq!(
            audit.startup_instruction_contains_execctl_active_lease_summary,
            Some(false)
        );
        assert_eq!(
            audit.startup_instruction_contains_runtime_state_artifact_version,
            Some(false)
        );
        assert_eq!(audit.install_state_sha_matches_current_contract, Some(true));
        assert_eq!(
            audit.startup_contract_sha_matches_current_contract,
            Some(true)
        );

        fs::remove_dir_all(&helper_repo).expect("cleanup helper repo");
        fs::remove_dir_all(&workspace).expect("cleanup workspace");
    }

    #[tokio::test]
    async fn remove_vscode_bridge_install_removes_bundle_and_registry_entries() {
        let _guard = hermes_env_lock().lock().await;
        let unique = format!(
            "amai-vscode-bridge-remove-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("epoch")
                .as_nanos()
        );
        let home = std::env::temp_dir().join(unique);
        let vscode_root = home.join(".vscode/extensions");
        let vscodium_root = home.join(".vscode-oss/extensions");
        fs::create_dir_all(&vscode_root).expect("vscode extensions root");
        fs::create_dir_all(&vscodium_root).expect("vscodium extensions root");
        let current_bundle = vscode_root.join("amai.amai-vscode-bridge-0.0.3");
        let legacy_bundle = vscodium_root.join("art-local.amai-vscode-bridge-0.0.2");
        fs::create_dir_all(&current_bundle).expect("current bundle");
        fs::create_dir_all(&legacy_bundle).expect("legacy bundle");
        fs::write(current_bundle.join("package.json"), "{}").expect("current package");
        fs::write(legacy_bundle.join("package.json"), "{}").expect("legacy package");
        fs::write(
            vscode_root.join("extensions.json"),
            r#"[
  {"identifier":{"id":"amai.amai-vscode-bridge"},"version":"0.0.3"},
  {"identifier":{"id":"other.vscode"},"version":"1.0.0"}
]"#,
        )
        .expect("vscode registry");
        fs::write(
            vscodium_root.join("extensions.json"),
            r#"[
  {"identifier":{"id":"art-local.amai-vscode-bridge"},"version":"0.0.2"},
  {"identifier":{"id":"other.vscodium"},"version":"1.0.0"}
]"#,
        )
        .expect("registry");

        let previous_home = std::env::var_os("HOME");
        unsafe { std::env::set_var("HOME", &home) };
        let removed = super::remove_vscode_bridge_install()
            .await
            .expect("remove vscode bridge install");

        assert!(removed);
        assert!(!current_bundle.exists());
        assert!(!legacy_bundle.exists());
        let vscode_registry: Value = serde_json::from_str(
            &fs::read_to_string(vscode_root.join("extensions.json")).expect("read vscode registry"),
        )
        .expect("parse vscode registry");
        let vscode_ids: Vec<String> = vscode_registry
            .as_array()
            .expect("vscode registry array")
            .iter()
            .filter_map(|entry| {
                entry["identifier"]["id"]
                    .as_str()
                    .map(|value| value.to_string())
            })
            .collect();
        assert_eq!(vscode_ids, vec!["other.vscode".to_string()]);
        let vscodium_registry: Value = serde_json::from_str(
            &fs::read_to_string(vscodium_root.join("extensions.json"))
                .expect("read vscodium registry"),
        )
        .expect("parse vscodium registry");
        let vscodium_ids: Vec<String> = vscodium_registry
            .as_array()
            .expect("vscodium registry array")
            .iter()
            .filter_map(|entry| {
                entry["identifier"]["id"]
                    .as_str()
                    .map(|value| value.to_string())
            })
            .collect();
        assert_eq!(vscodium_ids, vec!["other.vscodium".to_string()]);

        if let Some(previous_home) = previous_home {
            unsafe { std::env::set_var("HOME", previous_home) };
        } else {
            unsafe { std::env::remove_var("HOME") };
        }
        fs::remove_dir_all(&home).expect("cleanup temp home");
    }

    #[tokio::test]
    async fn remove_vscode_bridge_install_tolerates_empty_registry_file() {
        let _guard = hermes_env_lock().lock().await;
        let unique = format!(
            "amai-vscode-bridge-remove-empty-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("epoch")
                .as_nanos()
        );
        let home = std::env::temp_dir().join(unique);
        let vscode_root = home.join(".vscode/extensions");
        fs::create_dir_all(&vscode_root).expect("vscode extensions root");
        let current_bundle = vscode_root.join("amai.amai-vscode-bridge-0.0.3");
        fs::create_dir_all(&current_bundle).expect("current bundle");
        fs::write(current_bundle.join("package.json"), "{}").expect("current package");
        fs::write(vscode_root.join("extensions.json"), "").expect("empty registry");

        let previous_home = std::env::var_os("HOME");
        unsafe { std::env::set_var("HOME", &home) };
        let removed = super::remove_vscode_bridge_install()
            .await
            .expect("remove vscode bridge install with empty registry");

        assert!(removed);
        assert!(!current_bundle.exists());
        assert_eq!(
            fs::read_to_string(vscode_root.join("extensions.json")).expect("read empty registry"),
            ""
        );

        if let Some(previous_home) = previous_home {
            unsafe { std::env::set_var("HOME", previous_home) };
        } else {
            unsafe { std::env::remove_var("HOME") };
        }
        fs::remove_dir_all(&home).expect("cleanup temp home");
    }

    #[test]
    fn managed_startup_block_appends_to_existing_rules_file() {
        let repo = Path::new("/tmp/amai");
        let block =
            render_startup_instructions(repo, repo, "Codex", "codex", "codex_agents_snippet")
                .expect("codex startup instructions must render");
        let existing = "# Existing project rules\n\n- keep this content\n";
        let merged = merge_managed_startup_block(existing, &block).expect("managed merge");
        assert!(merged.contains("# Existing project rules"));
        assert!(merged.contains("AMAI MANAGED STARTUP INSTRUCTIONS v2"));
        assert!(merged.contains("/AMAI MANAGED STARTUP INSTRUCTIONS v2"));
        assert!(merged.contains("project `AGENTS.md`"));
    }

    #[test]
    fn client_keyed_startup_blocks_coexist_idempotently_and_disconnect_independently() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let workspace = unique_test_dir("client-keyed-startup-blocks");
        fs::create_dir_all(&workspace).expect("create workspace");
        let opencode = super::resolve_client_target_with_roots(repo, &workspace, "opencode", false)
            .expect("resolve OpenCode client");
        let codex_block = render_startup_instructions(
            &workspace,
            repo,
            "Codex",
            "codex",
            "codex_agents_snippet",
        )
        .expect("render Codex legacy block");
        let rules_path = workspace.join("AGENTS.md");
        let initial = format!("# User header\n\n{codex_block}\n## User-owned rules\n");
        fs::write(&rules_path, &initial).expect("write existing Codex rules");

        super::preflight_startup_instructions(&workspace, repo, &opencode)
            .expect("OpenCode preflight must recognize and preserve the foreign Codex block");
        install_startup_instructions(&workspace, repo, &opencode)
            .expect("install the client-keyed OpenCode block");
        let installed = fs::read_to_string(&rules_path).expect("read merged rules");
        assert!(!installed.contains("<!-- AMAI MANAGED STARTUP INSTRUCTIONS v2 -->"));
        assert!(installed.contains("<!-- AMAI MANAGED STARTUP INSTRUCTIONS v3 client=codex -->"));
        assert!(installed.contains("<!-- AMAI MANAGED STARTUP INSTRUCTIONS v3 client=opencode -->"));
        assert!(installed.contains("<!-- /AMAI MANAGED STARTUP INSTRUCTIONS v3 client=opencode -->"));
        assert!(installed.contains("<!-- /AMAI MANAGED STARTUP INSTRUCTIONS v3 client=codex -->"));
        assert!(installed.contains("# User header"));
        assert!(installed.contains("## User-owned rules"));

        install_startup_instructions(&workspace, repo, &opencode)
            .expect("rerunning install must be idempotent");
        assert_eq!(
            fs::read_to_string(&rules_path).expect("read idempotent rules"),
            installed,
            "same client install must not rewrite or duplicate blocks"
        );

        super::remove_startup_instructions(&workspace, repo, "opencode", &opencode.target)
            .expect("disconnect only OpenCode instructions");
        let after_disconnect = fs::read_to_string(&rules_path).expect("read rules after disconnect");
        assert!(!after_disconnect.contains("<!-- AMAI MANAGED STARTUP INSTRUCTIONS v2 -->"));
        assert!(after_disconnect.contains("<!-- AMAI MANAGED STARTUP INSTRUCTIONS v3 client=codex -->"));
        assert!(!after_disconnect.contains("client=opencode"));
        assert!(!after_disconnect.contains("/v3 client=opencode"));
        assert!(after_disconnect.contains("# User header"));
        assert!(after_disconnect.contains("## User-owned rules"));

        fs::remove_dir_all(&workspace).expect("cleanup test workspace");
    }

    #[test]
    fn stale_legacy_contract_hash_migrates_codex_block_before_installing_opencode() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let workspace = unique_test_dir("stale-legacy-contract-hash-migration");
        fs::create_dir_all(&workspace).expect("create workspace");
        let (legacy, stale_sha, current_sha) = stale_legacy_codex_block_fixture(&workspace, repo);
        assert_ne!(stale_sha, current_sha);

        let rules_path = workspace.join("AGENTS.md");
        let original = format!("# User header\n\n{legacy}\n\n# User footer\n");
        fs::write(&rules_path, &original).expect("write stale Codex startup block");
        let opencode = resolve_client_target_with_roots(repo, &workspace, "opencode", false)
            .expect("resolve OpenCode client");
        preflight_startup_instructions(&workspace, repo, &opencode)
            .expect("hash-only change with matching old artifact must prove legacy ownership");

        install_startup_contract_artifact(&workspace, repo)
            .expect("connect path refreshes the stale contract before writing startup instructions");
        let refreshed_artifact: Value = serde_json::from_slice(
            &fs::read(startup_contract_artifact_path(&workspace)).expect("read refreshed artifact"),
        )
        .expect("parse refreshed artifact");
        assert_eq!(
            refreshed_artifact["startup_contract"]["startup_execution_gate_enforcement"]["required_task_set_nonempty_when_resume_required"],
            json!(true)
        );
        assert_eq!(
            refreshed_artifact["startup_contract_sha256"],
            json!(startup_contract_sha256(&refreshed_artifact["startup_contract"]).expect("recompute refreshed contract SHA"))
        );

        install_startup_instructions(&workspace, repo, &opencode)
            .expect("post-refresh validation must still migrate stale Codex pin and add OpenCode block");
        let installed = fs::read_to_string(&rules_path).expect("read migrated AGENTS.md");
        assert!(installed.starts_with("# User header\n"));
        assert!(installed.contains("# User footer"));
        assert!(!installed.contains(LEGACY_STARTUP_INSTRUCTIONS_MARKER));
        assert!(installed.contains("<!-- AMAI MANAGED STARTUP INSTRUCTIONS v3 client=codex -->"));
        assert!(installed.contains("<!-- AMAI MANAGED STARTUP INSTRUCTIONS v3 client=opencode -->"));
        assert!(installed.contains(&format!("startup_contract_sha256 = \"{current_sha}\"")));
        assert!(!installed.contains(&format!("startup_contract_sha256 = \"{stale_sha}\"")));

        fs::remove_dir_all(&workspace).expect("cleanup workspace");
    }

    #[test]
    fn legacy_codex_block_with_exact_removed_advisory_tail_migrates_to_current_v3() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let workspace = unique_test_dir("legacy-codex-removed-advisory-tail");
        fs::create_dir_all(&workspace).expect("create workspace");
        let (legacy, stale_sha, current_sha) = stale_legacy_codex_block_fixture(&workspace, repo);
        let anchor = super::LEGACY_CODEX_REMOVED_COMPACT_CHAT_ADVISORY_ANCHOR;
        assert_eq!(legacy.matches(anchor).count(), 1, "fixture anchor must be unique");
        let legacy_with_old_tail = legacy.replacen(
            anchor,
            &format!("{anchor}{}", super::LEGACY_CODEX_REMOVED_COMPACT_CHAT_ADVISORY_TAIL),
            1,
        );
        assert!(legacy_with_old_tail.contains(&format!("startup_contract_sha256 = \"{stale_sha}\"")));
        let prefix = "# User header\n\n";
        let suffix = "# User footer\n";
        let rules_path = workspace.join("AGENTS.md");
        fs::write(
            &rules_path,
            format!("{prefix}{legacy_with_old_tail}{suffix}"),
        )
        .expect("write recognized legacy Codex block");
        let opencode = resolve_client_target_with_roots(repo, &workspace, "opencode", false)
            .expect("resolve OpenCode client");

        preflight_startup_instructions(&workspace, repo, &opencode)
            .expect("exact known legacy Codex tail plus stale pin must prove ownership");
        install_startup_contract_artifact(&workspace, repo)
            .expect("refresh current contract before second validation");
        install_startup_instructions(&workspace, repo, &opencode)
            .expect("migrate legacy Codex block and install OpenCode v3");

        let installed = fs::read_to_string(&rules_path).expect("read migrated document");
        assert!(installed.starts_with(prefix));
        assert_eq!(installed.matches(suffix).count(), 1, "user footer must be retained exactly once");
        assert!(installed.contains("<!-- AMAI MANAGED STARTUP INSTRUCTIONS v3 client=codex -->"));
        assert!(installed.contains("<!-- AMAI MANAGED STARTUP INSTRUCTIONS v3 client=opencode -->"));
        assert!(
            installed.find(suffix).expect("footer remains")
                < installed.find("<!-- AMAI MANAGED STARTUP INSTRUCTIONS v3 client=opencode -->")
                    .expect("OpenCode block appended after user footer"),
            "new OpenCode block must be appended after all pre-existing user content"
        );
        assert!(!installed.contains(super::LEGACY_CODEX_REMOVED_COMPACT_CHAT_ADVISORY_TAIL));
        assert_eq!(
            installed.matches(&format!("startup_contract_sha256 = \"{current_sha}\"")).count(),
            2,
            "both managed client blocks must pin the current contract"
        );

        fs::remove_dir_all(&workspace).expect("cleanup workspace");
    }

    #[test]
    fn legacy_codex_block_rejects_near_miss_of_removed_advisory_tail() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let workspace = unique_test_dir("legacy-codex-removed-advisory-tail-near-miss");
        fs::create_dir_all(&workspace).expect("create workspace");
        let (legacy, _, _) = stale_legacy_codex_block_fixture(&workspace, repo);
        let anchor = super::LEGACY_CODEX_REMOVED_COMPACT_CHAT_ADVISORY_ANCHOR;
        let altered_tail = super::LEGACY_CODEX_REMOVED_COMPACT_CHAT_ADVISORY_TAIL.replace(
            "follow `startup_next_action`",
            "follow `altered_startup_next_action`",
        );
        assert_ne!(altered_tail, super::LEGACY_CODEX_REMOVED_COMPACT_CHAT_ADVISORY_TAIL);
        let legacy_with_near_miss = legacy.replacen(anchor, &format!("{anchor}{altered_tail}"), 1);
        let original = format!("# User header\n\n{legacy_with_near_miss}\n# User footer\n");
        let rules_path = workspace.join("AGENTS.md");
        fs::write(&rules_path, &original).expect("write altered legacy tail");
        let opencode = resolve_client_target_with_roots(repo, &workspace, "opencode", false)
            .expect("resolve OpenCode client");

        let error = preflight_startup_instructions(&workspace, repo, &opencode)
            .expect_err("a near-miss body difference must not be normalized");
        assert!(error.to_string().contains("ownership is not uniquely provable"));
        assert_eq!(
            fs::read_to_string(&rules_path).expect("read unchanged file"),
            original,
            "failed preflight must preserve the original file bytes"
        );

        fs::remove_dir_all(&workspace).expect("cleanup workspace");
    }

    #[test]
    fn legacy_codex_block_rejects_exact_removed_advisory_tail_at_wrong_location() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let workspace = unique_test_dir("legacy-codex-removed-advisory-tail-wrong-location");
        fs::create_dir_all(&workspace).expect("create workspace");
        let (legacy, _, _) = stale_legacy_codex_block_fixture(&workspace, repo);
        let legacy_with_misplaced_tail = legacy.replacen(
            STARTUP_INSTRUCTIONS_END_MARKER,
            &format!(
                "{}\n{}",
                super::LEGACY_CODEX_REMOVED_COMPACT_CHAT_ADVISORY_TAIL.trim_start(),
                STARTUP_INSTRUCTIONS_END_MARKER
            ),
            1,
        );
        assert!(legacy_with_misplaced_tail.contains(super::LEGACY_CODEX_REMOVED_COMPACT_CHAT_ADVISORY_TAIL.trim_start()));
        let original = format!("# User header\n\n{legacy_with_misplaced_tail}\n# User footer\n");
        let rules_path = workspace.join("AGENTS.md");
        fs::write(&rules_path, &original).expect("write misplaced legacy tail");
        let opencode = resolve_client_target_with_roots(repo, &workspace, "opencode", false)
            .expect("resolve OpenCode client");

        let error = preflight_startup_instructions(&workspace, repo, &opencode)
            .expect_err("exact tail at the wrong location must not be normalized");
        assert!(error.to_string().contains("ownership is not uniquely provable"));
        assert_eq!(
            fs::read_to_string(&rules_path).expect("read unchanged file"),
            original,
            "failed preflight must preserve the entire source file"
        );

        fs::remove_dir_all(&workspace).expect("cleanup workspace");
    }

    #[test]
    fn legacy_codex_block_with_removed_advisory_tail_and_current_sha_is_rejected() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let workspace = unique_test_dir("legacy-codex-removed-tail-current-sha");
        fs::create_dir_all(&workspace).expect("create workspace");
        let (legacy, stale_sha, current_sha) = stale_legacy_codex_block_fixture(&workspace, repo);
        let anchor = super::LEGACY_CODEX_REMOVED_COMPACT_CHAT_ADVISORY_ANCHOR;
        let assignment = format!("startup_contract_sha256 = \"{stale_sha}\"");
        let with_tail = legacy.replacen(
            anchor,
            &format!("{anchor}{}", super::LEGACY_CODEX_REMOVED_COMPACT_CHAT_ADVISORY_TAIL),
            1,
        );
        let current_pinned = with_tail.replacen(
            &assignment,
            &format!("startup_contract_sha256 = \"{current_sha}\""),
            1,
        );
        assert!(!current_pinned.contains(&assignment));
        assert!(current_pinned.contains(&format!("startup_contract_sha256 = \"{current_sha}\"")));
        let original = format!("# User header\n\n{current_pinned}\n# User footer\n");
        let rules_path = workspace.join("AGENTS.md");
        fs::write(&rules_path, &original).expect("write legacy tail with current SHA");
        let opencode = resolve_client_target_with_roots(repo, &workspace, "opencode", false)
            .expect("resolve OpenCode client");

        let error = preflight_startup_instructions(&workspace, repo, &opencode)
            .expect_err("body drift must not be accepted when SHA already matches current renderer");
        assert!(error.to_string().contains("ownership is not uniquely provable"));
        assert_eq!(
            fs::read_to_string(&rules_path).expect("read unchanged file"),
            original,
            "failed preflight must leave original bytes unchanged"
        );

        fs::remove_dir_all(&workspace).expect("cleanup workspace");
    }

    #[test]
    fn stale_legacy_contract_hash_migration_rejects_any_other_body_edit() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let workspace = unique_test_dir("stale-legacy-contract-hash-edited-body");
        fs::create_dir_all(&workspace).expect("create workspace");
        let (legacy, _, _) = stale_legacy_codex_block_fixture(&workspace, repo);
        let edited = legacy.replace(
            "project `AGENTS.md`, а не в global config.",
            "project `AGENTS.md`, а не в altered config.",
        );
        assert_ne!(edited, legacy, "fixture edit must change the body");
        let rules_path = workspace.join("AGENTS.md");
        let original = format!("# User header\n\n{edited}\n\n# User footer\n");
        fs::write(&rules_path, &original).expect("write edited legacy block");
        let opencode = resolve_client_target_with_roots(repo, &workspace, "opencode", false)
            .expect("resolve OpenCode client");

        let error = preflight_startup_instructions(&workspace, repo, &opencode)
            .expect_err("non-hash edit must not pass legacy ownership migration");
        assert!(error.to_string().contains("ownership is not uniquely provable"));
        assert_eq!(
            fs::read_to_string(&rules_path).expect("read unchanged edited file"),
            original,
            "failed preflight must not rewrite user or managed content"
        );

        fs::remove_dir_all(&workspace).expect("cleanup workspace");
    }

    #[test]
    fn stale_legacy_contract_hash_migration_rejects_malformed_or_duplicate_sha_pins() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let workspace = unique_test_dir("stale-legacy-contract-hash-invalid-pin");
        fs::create_dir_all(&workspace).expect("create workspace");
        let (legacy, stale_sha, _) = stale_legacy_codex_block_fixture(&workspace, repo);
        let assignment = format!("startup_contract_sha256 = \"{stale_sha}\"");
        let short_pin = legacy.replacen(
            &assignment,
            &format!("startup_contract_sha256 = \"{}\"", &stale_sha[..63]),
            1,
        );
        let long_pin = legacy.replacen(
            &assignment,
            &format!("startup_contract_sha256 = \"{stale_sha}0\""),
            1,
        );
        let uppercase_pin = legacy.replacen(
            &assignment,
            &format!("startup_contract_sha256 = \"{}\"", stale_sha.to_uppercase()),
            1,
        );
        let non_hex_pin = legacy.replacen(
            &assignment,
            &format!("startup_contract_sha256 = \"{}g\"", &stale_sha[..63]),
            1,
        );
        let empty_pin = legacy.replacen(&assignment, "startup_contract_sha256 = \"\"", 1);
        let missing_pin = legacy.replacen(&assignment, "", 1);
        let duplicate_pin = legacy.replacen(&assignment, &format!("{assignment} {assignment}"), 1);
        let candidates = [
            short_pin,
            long_pin,
            uppercase_pin,
            non_hex_pin,
            empty_pin,
            missing_pin,
            duplicate_pin,
        ];
        let opencode = resolve_client_target_with_roots(repo, &workspace, "opencode", false)
            .expect("resolve OpenCode client");
        let rules_path = workspace.join("AGENTS.md");

        for edited in candidates {
            let original = format!("# User header\n\n{edited}\n\n# User footer\n");
            fs::write(&rules_path, &original).expect("write malformed SHA pin");
            let error = preflight_startup_instructions(&workspace, repo, &opencode)
                .expect_err("malformed/ambiguous SHA pin must not prove legacy ownership");
            assert!(error.to_string().contains("ownership is not uniquely provable"));
            assert_eq!(
                fs::read_to_string(&rules_path).expect("read unchanged file"),
                original,
                "failed preflight must preserve user content"
            );
        }

        fs::remove_dir_all(&workspace).expect("cleanup workspace");
    }

    #[test]
    fn stale_legacy_contract_hash_migration_rejects_marker_whitespace_edits() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let workspace = unique_test_dir("stale-legacy-contract-hash-marker-whitespace");
        fs::create_dir_all(&workspace).expect("create workspace");
        let (legacy, _, _) = stale_legacy_codex_block_fixture(&workspace, repo);
        let leading_space = legacy.replacen(
            STARTUP_INSTRUCTIONS_MARKER,
            &format!("  {STARTUP_INSTRUCTIONS_MARKER}"),
            1,
        );
        let trailing_space = legacy.replacen(
            STARTUP_INSTRUCTIONS_END_MARKER,
            &format!("{STARTUP_INSTRUCTIONS_END_MARKER}  "),
            1,
        );
        let opencode = resolve_client_target_with_roots(repo, &workspace, "opencode", false)
            .expect("resolve OpenCode client");
        let rules_path = workspace.join("AGENTS.md");

        for edited in [leading_space, trailing_space] {
            let original = format!("# User header\n\n{edited}\n\n# User footer\n");
            fs::write(&rules_path, &original).expect("write marker-whitespace edit");
            let error = preflight_startup_instructions(&workspace, repo, &opencode)
                .expect_err("marker-line whitespace edits must not be hidden by trimming");
            assert!(error.to_string().contains("ownership is not uniquely provable"));
            assert_eq!(
                fs::read_to_string(&rules_path).expect("read unchanged file"),
                original,
                "failed preflight must preserve all user bytes"
            );
        }

        fs::remove_dir_all(&workspace).expect("cleanup workspace");
    }

    #[test]
    fn crlf_legacy_startup_migration_preserves_user_prefix_and_suffix_line_endings() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let workspace = unique_test_dir("crlf-legacy-startup-migration");
        fs::create_dir_all(&workspace).expect("create workspace");
        let (legacy, _, _) = stale_legacy_codex_block_fixture(&workspace, repo);
        let legacy_crlf = legacy.replace('\n', "\r\n");
        let prefix = "# User header\r\n\r\n";
        let suffix = "# User footer\r\n";
        let rules_path = workspace.join("AGENTS.md");
        let original = format!("{prefix}{legacy_crlf}{suffix}");
        fs::write(&rules_path, &original).expect("write CRLF managed document");

        let opencode = resolve_client_target_with_roots(repo, &workspace, "opencode", false)
            .expect("resolve OpenCode client");
        preflight_startup_instructions(&workspace, repo, &opencode)
            .expect("CRLF legacy block should remain recognizable");
        install_startup_contract_artifact(&workspace, repo)
            .expect("refresh contract as the common onboarding path does");
        install_startup_instructions(&workspace, repo, &opencode)
            .expect("migrate CRLF Codex block and install OpenCode block");

        let installed = fs::read_to_string(&rules_path).expect("read migrated document");
        assert!(installed.starts_with(prefix), "user prefix bytes must be preserved");
        assert_eq!(installed.matches(suffix).count(), 1, "user suffix and CRLF must be preserved exactly once");
        assert!(installed.contains("<!-- AMAI MANAGED STARTUP INSTRUCTIONS v3 client=codex -->"));
        assert!(installed.contains("<!-- AMAI MANAGED STARTUP INSTRUCTIONS v3 client=opencode -->"));

        fs::remove_dir_all(&workspace).expect("cleanup workspace");
    }

    #[test]
    fn legacy_startup_migration_preserves_no_final_newline() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let workspace = unique_test_dir("legacy-startup-no-final-newline");
        fs::create_dir_all(&workspace).expect("create workspace");
        let (legacy, _, _) = stale_legacy_codex_block_fixture(&workspace, repo);
        let legacy_without_final_newline = legacy.trim_end_matches('\n');
        let original = format!("# User header\n\n{legacy_without_final_newline}");
        let rules_path = workspace.join("AGENTS.md");
        fs::write(&rules_path, &original).expect("write document without final newline");

        let codex = resolve_client_target_with_roots(repo, &workspace, "codex", false)
            .expect("resolve Codex client");
        preflight_startup_instructions(&workspace, repo, &codex)
            .expect("legacy no-final-newline block should be recognized");
        install_startup_contract_artifact(&workspace, repo)
            .expect("refresh contract before startup instructions");
        install_startup_instructions(&workspace, repo, &codex)
            .expect("migrate the existing Codex block in place");

        let installed = fs::read_to_string(&rules_path).expect("read migrated document");
        assert!(installed.starts_with("# User header\n\n"));
        assert!(!installed.ends_with('\n'), "a no-final-newline source must stay without a final newline");
        assert!(installed.contains("<!-- AMAI MANAGED STARTUP INSTRUCTIONS v3 client=codex -->"));

        fs::remove_dir_all(&workspace).expect("cleanup workspace");
    }

    #[test]
    fn stale_legacy_contract_hash_disconnect_removes_only_owned_block_after_artifact_refresh() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let workspace = unique_test_dir("stale-legacy-contract-hash-disconnect");
        fs::create_dir_all(&workspace).expect("create workspace");
        let (legacy, _, current_sha) = stale_legacy_codex_block_fixture(&workspace, repo);
        let prefix = "# User header\n\n";
        let suffix = "# User footer\n";
        let original = format!("{prefix}{legacy}{suffix}");
        let rules_path = workspace.join("AGENTS.md");
        fs::write(&rules_path, &original).expect("write stale legacy block");
        let codex = resolve_client_target_with_roots(repo, &workspace, "codex", false)
            .expect("resolve Codex client");
        preflight_startup_instructions(&workspace, repo, &codex)
            .expect("preflight should identify the hash-only stale block");
        install_startup_contract_artifact(&workspace, repo)
            .expect("simulate the artifact refresh preceding a later disconnect");
        let refreshed_artifact: Value = serde_json::from_slice(
            &fs::read(startup_contract_artifact_path(&workspace)).expect("read refreshed artifact"),
        )
        .expect("parse refreshed artifact");
        assert_eq!(
            refreshed_artifact["startup_contract"]["startup_execution_gate_enforcement"]["required_task_set_nonempty_when_resume_required"],
            json!(true)
        );
        assert_eq!(
            refreshed_artifact["startup_contract_sha256"],
            json!(startup_contract_sha256(&refreshed_artifact["startup_contract"]).expect("recompute refreshed contract SHA"))
        );
        assert_eq!(
            refreshed_artifact["startup_contract_sha256"],
            json!(current_sha),
            "the materialized contract must be current, not merely self-consistent"
        );

        remove_startup_instructions(&workspace, repo, "codex", &codex.target)
            .expect("disconnect should recognize and remove only the legacy Codex block");
        let removed = fs::read_to_string(&rules_path).expect("read document after disconnect");
        assert_eq!(
            removed,
            format!("{prefix}\n{suffix}"),
            "disconnect keeps exact user bytes; the managed closing-line separator intentionally remains"
        );

        fs::remove_dir_all(&workspace).expect("cleanup workspace");
    }

    #[test]
    fn stale_legacy_contract_hash_disconnect_preserves_crlf_user_bytes_exactly() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let workspace = unique_test_dir("stale-legacy-contract-hash-disconnect-crlf");
        fs::create_dir_all(&workspace).expect("create workspace");
        let (legacy, _, _) = stale_legacy_codex_block_fixture(&workspace, repo);
        let prefix = "# User header\r\n\r\n";
        let suffix = "# User footer\r\n";
        let original = format!("{prefix}{}{suffix}", legacy.replace('\n', "\r\n"));
        let rules_path = workspace.join("AGENTS.md");
        fs::write(&rules_path, &original).expect("write CRLF legacy block");
        let codex = resolve_client_target_with_roots(repo, &workspace, "codex", false)
            .expect("resolve Codex client");
        preflight_startup_instructions(&workspace, repo, &codex)
            .expect("CRLF legacy ownership must be recognized before disconnect");
        install_startup_contract_artifact(&workspace, repo)
            .expect("refresh contract before disconnect revalidation");

        remove_startup_instructions(&workspace, repo, "codex", &codex.target)
            .expect("disconnect must remove the owned CRLF block");
        let removed = fs::read_to_string(&rules_path).expect("read CRLF file after disconnect");
        assert_eq!(removed, format!("{prefix}\r\n{suffix}"));
        assert!(!removed.contains("AMAI MANAGED STARTUP INSTRUCTIONS"));

        fs::remove_dir_all(&workspace).expect("cleanup workspace");
    }

    #[test]
    fn stale_legacy_contract_hash_disconnect_preserves_exact_user_prefix_at_eof() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let workspace = unique_test_dir("stale-legacy-contract-hash-disconnect-eof");
        fs::create_dir_all(&workspace).expect("create workspace");
        let (legacy, _, _) = stale_legacy_codex_block_fixture(&workspace, repo);
        let prefix = "# User header\n\n";
        let original = format!("{prefix}{}", legacy.trim_end_matches('\n'));
        assert!(!original.ends_with('\n'), "fixture must have no final newline");
        let rules_path = workspace.join("AGENTS.md");
        fs::write(&rules_path, &original).expect("write EOF legacy block");
        let codex = resolve_client_target_with_roots(repo, &workspace, "codex", false)
            .expect("resolve Codex client");
        preflight_startup_instructions(&workspace, repo, &codex)
            .expect("EOF legacy block must be recognized");
        install_startup_contract_artifact(&workspace, repo)
            .expect("refresh contract before disconnect revalidation");

        remove_startup_instructions(&workspace, repo, "codex", &codex.target)
            .expect("disconnect must remove only the managed EOF block");
        let removed = fs::read_to_string(&rules_path).expect("read file after EOF disconnect");
        assert_eq!(
            removed, prefix,
            "EOF removal preserves the user's byte-exact prefix, including its existing newline"
        );

        fs::remove_dir_all(&workspace).expect("cleanup workspace");
    }

    #[test]
    fn stale_legacy_codex_disconnect_preserves_foreign_opencode_v3_block() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let workspace = unique_test_dir("stale-legacy-codex-disconnect-foreign-opencode");
        fs::create_dir_all(&workspace).expect("create workspace");
        let (legacy, _, _) = stale_legacy_codex_block_fixture(&workspace, repo);
        let codex = resolve_client_target_with_roots(repo, &workspace, "codex", false)
            .expect("resolve Codex client");
        let opencode = resolve_client_target_with_roots(repo, &workspace, "opencode", false)
            .expect("resolve OpenCode client");
        let opencode_block = super::render_client_managed_append_block(&workspace, repo, &opencode)
            .expect("render foreign OpenCode block");
        let prefix = "# User header\n\n";
        let suffix = "# User footer\n";
        let original = format!("{prefix}{legacy}{opencode_block}{suffix}");
        let rules_path = workspace.join("AGENTS.md");
        fs::write(&rules_path, &original).expect("write mixed-client legacy/v3 blocks");
        preflight_startup_instructions(&workspace, repo, &codex)
            .expect("different-owner legacy/v3 blocks are allowed");
        install_startup_contract_artifact(&workspace, repo)
            .expect("refresh contract before disconnect revalidation");

        remove_startup_instructions(&workspace, repo, "codex", &codex.target)
            .expect("disconnect must remove only legacy Codex block");
        let removed = fs::read_to_string(&rules_path).expect("read mixed-client file after disconnect");
        assert_eq!(removed, format!("{prefix}\n{opencode_block}{suffix}"));
        assert!(!removed.contains("AMAI MANAGED STARTUP INSTRUCTIONS v2"));
        assert!(removed.contains("<!-- AMAI MANAGED STARTUP INSTRUCTIONS v3 client=opencode -->"));
        assert!(removed.contains("# User header"));
        assert!(removed.contains("# User footer"));

        fs::remove_dir_all(&workspace).expect("cleanup workspace");
    }

    #[test]
    fn startup_block_splice_does_not_duplicate_crlf_at_replacement_boundary() {
        let existing =
            "# Before\r\n<!-- AMAI MANAGED STARTUP INSTRUCTIONS v2 -->\r\nold body\r\n<!-- /AMAI MANAGED STARTUP INSTRUCTIONS v2 -->\r\n# After\r\n";
        let marker = "<!-- AMAI MANAGED STARTUP INSTRUCTIONS v2 -->";
        let start = existing.find(marker).expect("managed block start");
        let end_marker = "<!-- /AMAI MANAGED STARTUP INSTRUCTIONS v2 -->";
        let end = existing.find(end_marker).expect("managed block end") + end_marker.len();
        let replacement =
            "<!-- AMAI MANAGED STARTUP INSTRUCTIONS v3 client=codex -->\r\nnew body\r\n<!-- /AMAI MANAGED STARTUP INSTRUCTIONS v3 client=codex -->\r\n";

        let spliced = super::splice_managed_startup_block(
            existing,
            start,
            end,
            Some(replacement),
        );

        assert_eq!(
            spliced,
            "# Before\r\n<!-- AMAI MANAGED STARTUP INSTRUCTIONS v3 client=codex -->\r\nnew body\r\n<!-- /AMAI MANAGED STARTUP INSTRUCTIONS v3 client=codex -->\r\n# After\r\n"
        );
        assert!(!spliced.contains("\r\r\n"));
    }


    #[test]
    fn client_keyed_startup_markers_require_matching_client_identity() {
        let malformed = format!(
            "{}opencode -->\n# Amai continuity startup (OpenCode)\n{}codex -->\n",
            super::CLIENT_STARTUP_MARKER_PREFIX,
            super::CLIENT_STARTUP_END_MARKER_PREFIX,
        );
        let error = super::managed_startup_blocks(&malformed)
            .expect_err("start/end client identity mismatch must fail closed");
        assert!(error.to_string().contains("startup marker generations do not match"));

        let valid = format!(
            "{}opencode -->\n# Amai continuity startup (OpenCode)\n{}opencode -->\n",
            super::CLIENT_STARTUP_MARKER_PREFIX,
            super::CLIENT_STARTUP_END_MARKER_PREFIX,
        );
        let parsed = super::managed_startup_blocks(&valid).expect("matching client markers parse");
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].client_key.as_deref(), Some("opencode"));
        assert_eq!(parsed[0].generation, 3);
    }

    #[test]
    fn duplicate_legacy_and_client_keyed_blocks_for_same_client_fail_preflight_without_changes() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let workspace = unique_test_dir("duplicate-legacy-and-client-keyed-startup");
        fs::create_dir_all(&workspace).expect("create workspace");
        let codex = super::resolve_client_target_with_roots(repo, &workspace, "codex", false)
            .expect("resolve Codex client");
        let legacy = render_startup_instructions(
            &workspace,
            repo,
            "Codex",
            "codex",
            "codex_agents_snippet",
        )
        .expect("render legacy Codex block");
        let client_keyed = super::render_client_managed_append_block(&workspace, repo, &codex)
            .expect("render client-keyed Codex block");
        let original = format!("# User header\n\n{legacy}\n\n{client_keyed}\n# User footer\n");
        let rules_path = workspace.join("AGENTS.md");
        fs::write(&rules_path, &original).expect("write duplicate owned blocks");

        let error = super::preflight_startup_instructions(&workspace, repo, &codex)
            .expect_err("duplicate legacy and client-keyed blocks must fail closed");
        assert!(error.to_string().contains("both a legacy and client-keyed Amai block"));
        assert_eq!(
            fs::read_to_string(&rules_path).expect("read unchanged rules"),
            original,
            "preflight must preserve the ambiguous source file"
        );

        fs::remove_dir_all(&workspace).expect("cleanup workspace");
    }

    #[test]
    fn malformed_or_unowned_legacy_block_fails_preflight_without_file_changes() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let workspace = unique_test_dir("client-keyed-startup-preflight-reject");
        fs::create_dir_all(&workspace).expect("create workspace");
        let opencode = super::resolve_client_target_with_roots(repo, &workspace, "opencode", false)
            .expect("resolve OpenCode client");
        let rules_path = workspace.join("AGENTS.md");
        let original = format!(
            "# User-owned prefix\n\n{STARTUP_INSTRUCTIONS_MARKER}\nunknown edited content\n{STARTUP_INSTRUCTIONS_END_MARKER}\n# User-owned suffix\n"
        );
        fs::write(&rules_path, &original).expect("write unknown legacy block");

        let error = super::preflight_startup_instructions(&workspace, repo, &opencode)
            .expect_err("unknown legacy ownership must fail closed");
        assert!(error.to_string().contains("ownership is not uniquely provable"));
        assert_eq!(
            fs::read_to_string(&rules_path).expect("read unchanged rules"),
            original,
            "preflight must reject before it changes any user or client content"
        );

        fs::remove_dir_all(&workspace).expect("cleanup test workspace");
    }

    #[test]
    fn managed_startup_block_replaces_legacy_v1_block_with_v2() {
        let repo = Path::new("/tmp/amai");
        let block =
            render_startup_instructions(repo, repo, "Codex", "codex", "codex_agents_snippet")
                .expect("codex startup instructions must render");
        let legacy_block = legacy_startup_block(&block);
        let existing = format!("# Existing project rules\n\n{legacy_block}\n## Keep me too\n");
        let merged = merge_managed_startup_block(&existing, &block).expect("managed merge");
        assert!(merged.contains("# Existing project rules"));
        assert!(merged.contains("## Keep me too"));
        assert!(merged.contains("AMAI MANAGED STARTUP INSTRUCTIONS v2"));
        assert!(!merged.contains("AMAI MANAGED STARTUP INSTRUCTIONS v1"));
    }

    #[test]
    fn strip_managed_startup_block_removes_only_embedded_block() {
        let repo = Path::new("/tmp/amai");
        let block =
            render_startup_instructions(repo, repo, "Codex", "codex", "codex_agents_snippet")
                .expect("codex startup instructions must render");
        let existing = format!("# Existing project rules\n\n{block}\n## Keep me too\n");
        let stripped = strip_managed_startup_block(&existing)
            .expect("managed strip should succeed")
            .expect("managed block should be found");
        assert!(stripped.contains("# Existing project rules"));
        assert!(stripped.contains("## Keep me too"));
        assert!(!stripped.contains("AMAI MANAGED STARTUP INSTRUCTIONS v2"));
        assert!(!stripped.contains("amai_continuity_startup"));
    }

    #[test]
    fn strip_managed_startup_block_removes_legacy_v1_block() {
        let repo = Path::new("/tmp/amai");
        let block =
            render_startup_instructions(repo, repo, "Codex", "codex", "codex_agents_snippet")
                .expect("codex startup instructions must render");
        let legacy_block = legacy_startup_block(&block);
        let existing = format!("# Existing project rules\n\n{legacy_block}\n## Keep me too\n");
        let stripped = strip_managed_startup_block(&existing)
            .expect("managed strip should succeed")
            .expect("managed block should be found");
        assert!(stripped.contains("# Existing project rules"));
        assert!(stripped.contains("## Keep me too"));
        assert!(!stripped.contains("AMAI MANAGED STARTUP INSTRUCTIONS v1"));
        assert!(!stripped.contains("AMAI MANAGED STARTUP INSTRUCTIONS v2"));
    }

    #[test]
    fn install_startup_instructions_overwrites_legacy_managed_workspace_file() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let workspace = unique_test_dir("legacy-managed-startup-install");
        fs::create_dir_all(workspace.join(".github/instructions")).expect("workspace startup dir");
        let client_resolution =
            resolve_client_target(repo, "vscode", false).expect("vscode target must exist");
        let legacy_rendered = legacy_startup_block(
            &render_startup_instructions(
                &workspace,
                repo,
                "VS Code",
                "vscode",
                "vscode_instructions_md",
            )
            .expect("legacy startup instructions"),
        );
        let startup_path =
            workspace.join(".github/instructions/amai-continuity-startup.instructions.md");
        fs::write(&startup_path, legacy_rendered).expect("write legacy startup instructions");

        let summary = install_startup_instructions(&workspace, repo, &client_resolution)
            .expect("install startup instructions")
            .expect("startup summary");
        assert_eq!(summary.status, "managed_workspace_instruction_installed");
        let installed = fs::read_to_string(&startup_path).expect("read installed startup file");
        assert!(installed.contains("AMAI MANAGED STARTUP INSTRUCTIONS v2"));
        assert!(!installed.contains("AMAI MANAGED STARTUP INSTRUCTIONS v1"));
        assert!(
            !workspace
                .join("tmp/onboarding/vscode-amai-startup-manual.md")
                .exists()
        );

        fs::remove_dir_all(&workspace).expect("cleanup workspace");
    }

    #[test]
    fn install_startup_instructions_rejects_malformed_managed_workspace_file() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let workspace = unique_test_dir("malformed-managed-startup-install");
        fs::create_dir_all(workspace.join(".github/instructions")).expect("workspace startup dir");
        let client_resolution =
            resolve_client_target(repo, "vscode", false).expect("vscode target must exist");
        let startup_path =
            workspace.join(".github/instructions/amai-continuity-startup.instructions.md");
        fs::write(
            &startup_path,
            format!("{STARTUP_INSTRUCTIONS_MARKER}\namai_continuity_startup\n"),
        )
        .expect("write malformed startup instructions");

        let err = install_startup_instructions(&workspace, repo, &client_resolution)
            .expect_err("malformed managed startup file must fail closed");
        assert!(
            err.to_string().contains(
                "managed startup block is malformed: expected both start and end markers"
            )
        );

        fs::remove_dir_all(&workspace).expect("cleanup workspace");
    }

    #[test]
    fn generic_system_prompt_body_contains_stale_reconcile_rule() {
        let body = render_generic_system_prompt_body();
        let required = [
            "amai_continuity_startup",
            "runtime artifact",
            ".amai/continuity/project-chat-startup-state.json",
            "./scripts/continuity_startup.sh",
            "stale",
            "namespace continuity",
        ];
        for phrase in required {
            assert!(
                body.contains(phrase),
                "generic system prompt seed must mention '{phrase}', got: {body}"
            );
        }
    }

    #[test]
    fn all_client_startup_instruction_bodies_contain_stale_success_rule() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let workspace = unique_test_dir("stale-success-rule-coverage");
        let clients = [
            ("vscode", "vscode_instructions_md"),
            ("cursor", "cursor_rules_mdc"),
            ("claude-code", "generic_markdown"),
            ("codex", "codex_agents_snippet"),
            ("hermes", "hermes_compact_markdown"),
            ("openclaw", "generic_markdown"),
            ("claude-desktop", "generic_markdown"),
            ("generic", "generic_markdown"),
        ];
        let required = ["runtime artifact", "stale", "continuity_startup.sh"];
        for (client_key, format) in clients {
            let body =
                render_startup_instructions(&workspace, repo, client_key, client_key, format)
                    .unwrap_or_else(|err| {
                        panic!("failed to render startup instructions for {client_key}: {err}")
                    });
            for phrase in required {
                assert!(
                    body.contains(phrase),
                    "client '{client_key}' startup instructions must mention '{phrase}', got: {body}"
                );
            }
        }
        fs::remove_dir_all(&workspace).ok();
    }

    #[test]
    fn remove_startup_instructions_removes_legacy_managed_workspace_file() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let workspace = unique_test_dir("legacy-managed-startup-remove");
        fs::create_dir_all(workspace.join(".openclaw")).expect("workspace startup dir");
        let target = resolve_client_target(repo, "openclaw", false)
            .expect("openclaw target must exist")
            .target;
        let legacy_rendered = legacy_startup_block(
            &render_startup_instructions(
                &workspace,
                repo,
                "OpenClaw",
                "openclaw",
                "generic_markdown",
            )
            .expect("legacy startup instructions"),
        );
        let startup_path = workspace.join(".openclaw/AGENTS.md");
        fs::write(&startup_path, legacy_rendered).expect("write legacy startup instructions");

        let summary = remove_startup_instructions(&workspace, repo, "openclaw", &target)
            .expect("remove startup instructions")
            .expect("remove summary");
        assert_eq!(summary.status, "startup_instructions_removed");
        assert!(!startup_path.exists());

        fs::remove_dir_all(&workspace).expect("cleanup workspace");
    }

    #[test]
    fn remove_startup_instructions_rejects_malformed_managed_workspace_file() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let workspace = unique_test_dir("malformed-managed-startup-remove");
        fs::create_dir_all(workspace.join(".openclaw")).expect("workspace startup dir");
        let target = resolve_client_target(repo, "openclaw", false)
            .expect("openclaw target must exist")
            .target;
        let startup_path = workspace.join(".openclaw/AGENTS.md");
        fs::write(
            &startup_path,
            format!("{LEGACY_STARTUP_INSTRUCTIONS_MARKER}\namai_continuity_startup\n"),
        )
        .expect("write malformed startup instructions");

        let err = remove_startup_instructions(&workspace, repo, "openclaw", &target)
            .expect_err("malformed managed startup file must fail closed");
        assert!(
            err.to_string().contains(
                "managed startup block is malformed: expected both start and end markers"
            )
        );

        fs::remove_dir_all(&workspace).expect("cleanup workspace");
    }

    #[test]
    fn working_state_reason_summary_uses_summary_field_then_trace_fallback() {
        let snapshot = json!({
            "latest_working_state_restore": {
                "working_state_restore": {
                    "included_reasons_summary": "точные совпадения (1) — Нашлись точные совпадения.",
                    "latest_decision_trace": {
                        "included": [{
                            "strategy": "exact_documents",
                            "count": 1,
                            "reason": "fallback should not win"
                        }],
                        "not_included": [{
                            "strategy": "semantic_chunks",
                            "reason": "Semantic layer abstained."
                        }]
                    }
                }
            }
        });
        assert_eq!(
            working_state_reason_summary(&snapshot, "included_reasons_summary", "included")
                .as_deref(),
            Some("точные совпадения (1) — Нашлись точные совпадения.")
        );
        assert_eq!(
            working_state_reason_summary(&snapshot, "excluded_reasons_summary", "not_included")
                .as_deref(),
            Some("смысловые фрагменты — Semantic layer abstained.")
        );
    }

    #[test]
    fn working_state_reason_summary_prefers_repo_restore_over_stale_global_restore() {
        let snapshot = json!({
            "latest_working_state_restore": {
                "working_state_restore": {
                    "included_reasons_summary": "stale_global_exact (9) — stale global summary must stay hidden.",
                    "latest_decision_trace": {
                        "included": [{
                            "strategy": "stale_global_exact",
                            "count": 9,
                            "reason": "stale global trace must stay hidden"
                        }],
                        "not_included": [{
                            "strategy": "stale_global_semantic",
                            "reason": "stale global exclusion must stay hidden"
                        }]
                    }
                }
            },
            "latest_repo_working_state_restore": {
                "working_state_restore": {
                    "included_reasons_summary": "repo_exact (1) — repo-scoped summary must win.",
                    "latest_decision_trace": {
                        "not_included": [{
                            "strategy": "repo_semantic",
                            "count": 2,
                            "reason": "repo-scoped exclusion trace must win"
                        }]
                    }
                }
            }
        });

        assert_eq!(
            working_state_reason_summary(&snapshot, "included_reasons_summary", "included")
                .as_deref(),
            Some("repo_exact (1) — repo-scoped summary must win.")
        );
        assert_eq!(
            working_state_reason_summary(&snapshot, "excluded_reasons_summary", "not_included")
                .as_deref(),
            Some("repo_semantic (2) — repo-scoped exclusion trace must win")
        );
    }

    #[test]
    fn working_state_reason_summary_does_not_fall_back_to_global_when_repo_restore_exists() {
        let snapshot = json!({
            "latest_working_state_restore": {
                "working_state_restore": {
                    "included_reasons_summary": "stale_global_exact (9) — global reason must stay hidden.",
                    "excluded_reasons_summary": "stale_global_semantic — global exclusion must stay hidden."
                }
            },
            "latest_repo_working_state_restore": {
                "working_state_restore": {
                    "current_goal": "repo restore exists, but reason data is absent"
                }
            }
        });

        assert!(
            working_state_reason_summary(&snapshot, "included_reasons_summary", "included")
                .is_none()
        );
        assert!(
            working_state_reason_summary(&snapshot, "excluded_reasons_summary", "not_included")
                .is_none()
        );
    }
}
