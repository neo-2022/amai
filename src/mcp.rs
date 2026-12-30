use crate::cli::{
    ContextPackArgs, ContinuityStartupArgs, McpConfigArgs, VerifyMcpArgs, VerifyMcpScope,
    VerifyMemoryMatrixArgs,
};
use crate::{
    benchmark_matrix, compatibility, config, continuity, memory_task_matrix, observe, postgres,
    profiles, retrieval, working_state,
};
use anyhow::{Context, Result, anyhow, bail};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStdin, ChildStdout, Command as ProcessCommand};
use tokio::time::{Duration, timeout};
use uuid::Uuid;

use crate::config::AppConfig;
use crate::dashboard::CLIENT_TURN_PRESSURE_ROTATE_STATUS_LABELS;

pub(crate) const MCP_PROTOCOL_VERSION: &str = "2025-06-18";
const MCP_LEGACY_COMPAT_PROTOCOL_VERSION: &str = "2025-03-26";
pub(crate) const SERVER_NAME: &str = "Art-memory-agent-index";
const MCP_MAX_MESSAGE_BYTES: usize = 1024 * 1024;

use crate::mcp_errors::{
    McpError, McpErrorSpec, mcp_jsonrpc_error_response, mcp_tool_error_result,
};

type McpToolResult<T> = std::result::Result<T, McpError>;

fn append_mcp_debug_log(prefix: &str, payload: &str) {
    let Some(path) = env::var_os("AMAI_MCP_DEBUG_LOG") else {
        return;
    };
    let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(path) else {
        return;
    };
    let _ = writeln!(file, "{prefix} {payload}");
}

pub async fn serve(cfg: &AppConfig) -> Result<()> {
    let stdin = tokio::io::stdin();
    let stdout = tokio::io::stdout();
    let mut reader = BufReader::new(stdin);
    let mut writer = stdout;

    loop {
        let line = match read_jsonrpc_line(&mut reader).await {
            Ok(Some(line)) => line,
            Ok(None) => break,
            Err(error) => {
                let response =
                    mcp_jsonrpc_error_response(Value::Null, &McpError::parse(error.to_string()));
                write_message(&mut writer, &response).await?;
                break;
            }
        };
        if line.trim().is_empty() {
            continue;
        }
        append_mcp_debug_log("IN", &line);

        let incoming: Value = match serde_json::from_str(&line) {
            Ok(value) => value,
            Err(error) => {
                let response =
                    mcp_jsonrpc_error_response(Value::Null, &McpError::parse(error.to_string()));
                append_mcp_debug_log("OUT", &response.to_string());
                write_message(&mut writer, &response).await?;
                continue;
            }
        };

        if incoming.get("id").is_none() {
            continue;
        }

        let response = match handle_request(cfg, incoming).await {
            Ok(response) => response,
            Err(error) => mcp_jsonrpc_error_response(
                Value::Null,
                &McpError {
                    spec: McpErrorSpec {
                        jsonrpc_code: -32000,
                        message: "MCP request handler failed",
                        amai_error_code: "request_handler_failed",
                        amai_error_class: "server_runtime",
                        retryable: false,
                    },
                    detail: error.to_string(),
                },
            ),
        };
        append_mcp_debug_log("OUT", &response.to_string());
        write_message(&mut writer, &response).await?;
    }

    Ok(())
}

fn config_write_allowed_root<'a>(args: &'a McpConfigArgs, output: &Path) -> Option<&'a Path> {
    let root = args.project_root.as_deref()?;
    let absolute_output = if output.is_absolute() {
        output.to_path_buf()
    } else {
        env::current_dir().ok()?.join(output)
    };
    absolute_output.starts_with(root).then_some(root)
}

fn atomic_write_config(args: &McpConfigArgs, path: &Path, contents: &[u8]) -> Result<()> {
    crate::atomic_file::replace(path, contents, 0o600, config_write_allowed_root(args, path))
}

pub fn write_client_config(args: &McpConfigArgs) -> Result<()> {
    write_client_config_inner(args, None, false, false).map(|_| ())
}

pub fn write_client_config_guarded(
    args: &McpConfigArgs,
    expected_fingerprint: Option<&str>,
    expect_server_absent: bool,
) -> Result<String> {
    write_client_config_inner(args, expected_fingerprint, expect_server_absent, true)?
        .ok_or_else(|| anyhow!("guarded MCP config write did not produce a server fingerprint"))
}

fn write_client_config_inner(
    args: &McpConfigArgs,
    expected_fingerprint: Option<&str>,
    expect_server_absent: bool,
    enforce_guard: bool,
) -> Result<Option<String>> {
    let rendered = render_client_config(args)?;
    let shape = config_shape_for_client(&args.client)?;
    if let Some(output) = &args.output {
        let _config_lock = crate::atomic_file::lock_nonblocking(
            &crate::atomic_file::lock_path_for_target(output)?,
        )?;
        let server_name = normalized_server_name(&args.server_name)?;
        if enforce_guard {
            let current_fingerprint = if output.exists() {
                let existing = fs::read_to_string(output)
                    .with_context(|| format!("failed to read {}", output.display()))?;
                server_entry_fingerprint_from_text(shape, &existing, &server_name)?
            } else {
                None
            };
            if expect_server_absent && current_fingerprint.is_some() {
                bail!(
                    "refusing to overwrite an unregistered MCP server entry {server_name} in {}; the target changed after preflight",
                    output.display()
                );
            }
            if let Some(expected) = expected_fingerprint {
                if current_fingerprint.as_deref() != Some(expected) {
                    bail!(
                        "refusing to overwrite MCP server entry {server_name} in {}; managed-entry fingerprint changed after preflight",
                        output.display()
                    );
                }
            }
        }
        if let Some(parent) = output.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("failed to create {}", parent.display()))?;
        }
        if matches!(shape, ConfigShape::OpenClawJson) && output.is_file() {
            match openclaw_cli_set_server(output, &server_name, &rendered) {
                Ok(()) => {}
                Err(error) if openclaw_cli_command_missing(&error) => {
                    let final_content = merge_existing_config(shape, args, &rendered, output)?;
                    atomic_write_config(args, output, final_content.as_bytes())?;
                }
                Err(error) => return Err(error),
            }
        } else {
            let final_content = merge_existing_config(shape, args, &rendered, output)?;
            atomic_write_config(args, output, final_content.as_bytes())?;
        }
        println!("written: {}", output.display());
        if enforce_guard {
            let final_text = fs::read_to_string(output)
                .with_context(|| format!("failed to read written config {}", output.display()))?;
            let fingerprint = server_entry_fingerprint_from_text(shape, &final_text, &server_name)?
                .ok_or_else(|| {
                    anyhow!(
                        "written config {} does not contain MCP server {}",
                        output.display(),
                        server_name
                    )
                })?;
            Ok(Some(fingerprint))
        } else {
            Ok(None)
        }
    } else {
        if enforce_guard {
            bail!("guarded MCP config write requires an output path");
        }
        println!("{rendered}");
        Ok(None)
    }
}

pub fn client_config_contains_server(args: &McpConfigArgs) -> Result<bool> {
    let output = args.output.as_ref().ok_or_else(|| {
        anyhow!("client config inspection requires --output or resolved install path")
    })?;
    if !output.exists() {
        return Ok(false);
    }

    let existing = fs::read_to_string(output)
        .with_context(|| format!("failed to read {}", output.display()))?;
    let server_name = normalized_server_name(&args.server_name)?;
    let shape = config_shape_for_client(&args.client)?;

    match shape {
        ConfigShape::GenericJson => generic_json_server_exists(&existing, &server_name),
        ConfigShape::VscodeJson => json_server_exists(&existing, "servers", &server_name),
        ConfigShape::McpServersJson => json_server_exists(&existing, "mcpServers", &server_name),
        ConfigShape::OpenClawJson => match openclaw_cli_server_exists(output, &server_name) {
            Ok(exists) => Ok(exists),
            Err(error) if openclaw_cli_command_missing(&error) => {
                openclaw_json_server_exists_in_file(&existing, &server_name)
            }
            Err(error) => Err(error),
        },
        ConfigShape::OpenCodeJson => json_server_exists(&existing, "mcp", &server_name),
        ConfigShape::CodexToml => toml_server_exists(&existing, &server_name),
        ConfigShape::HermesYaml => yaml_server_exists(&existing, "mcp_servers", &server_name),
    }
}

pub fn rendered_client_config_server_fingerprint(args: &McpConfigArgs) -> Result<String> {
    let rendered = render_client_config(args)?;
    let server_name = normalized_server_name(&args.server_name)?;
    server_entry_fingerprint_from_text(
        config_shape_for_client(&args.client)?,
        &rendered,
        &server_name,
    )?
    .ok_or_else(|| {
        anyhow!(
            "rendered config does not contain MCP server {}",
            server_name
        )
    })
}

pub fn client_config_server_fingerprint(args: &McpConfigArgs) -> Result<Option<String>> {
    let output = args.output.as_ref().ok_or_else(|| {
        anyhow!("client config fingerprint requires --output or resolved install path")
    })?;
    if !output.exists() {
        return Ok(None);
    }
    let existing = fs::read_to_string(output)
        .with_context(|| format!("failed to read {}", output.display()))?;
    let server_name = normalized_server_name(&args.server_name)?;
    let shape = config_shape_for_client(&args.client)?;
    server_entry_fingerprint_from_text(shape, &existing, &server_name)
}

pub fn client_config_server_matches_known_legacy(
    args: &McpConfigArgs,
    legacy_helper_root: &Path,
) -> Result<bool> {
    let Some(output) = args.output.as_ref() else {
        return Ok(false);
    };
    if !output.is_file() {
        return Ok(false);
    }
    let existing = fs::read_to_string(output)
        .with_context(|| format!("failed to read {}", output.display()))?;
    let rendered = render_client_config(args)?;
    let server_name = normalized_server_name(&args.server_name)?;
    let shape = config_shape_for_client(&args.client)?;
    let Some(mut actual) = server_entry_value_from_text(shape, &existing, &server_name)? else {
        return Ok(false);
    };
    let Some(mut expected) = server_entry_value_from_text(shape, &rendered, &server_name)? else {
        return Ok(false);
    };
    let actual_project_root = project_root_from_server_entry(&shape, &actual).map(str::to_string);
    let helper_root = legacy_helper_root.display().to_string();
    if actual_project_root
        .as_deref()
        .is_some_and(|value| value != helper_root.as_str())
    {
        return Ok(false);
    }
    if let Some(workspace_root) = args.project_root.as_deref() {
        let workspace_root = workspace_root.display().to_string();
        if let (Some(actual_object), Some(expected_object)) =
            (actual.as_object_mut(), expected.as_object())
        {
            let actual_cwd = actual_object.get("cwd").and_then(Value::as_str);
            let expected_cwd = expected_object.get("cwd").and_then(Value::as_str);
            if actual_cwd == Some(workspace_root.as_str())
                && expected_cwd == Some(helper_root.as_str())
            {
                actual_object.insert("cwd".to_string(), Value::String(helper_root.clone()));
            }
        }
    }
    remove_project_root_from_server_entry(&shape, &mut actual);
    remove_project_root_from_server_entry(&shape, &mut expected);
    Ok(actual == expected)
}

fn project_root_from_server_entry<'a>(shape: &ConfigShape, entry: &'a Value) -> Option<&'a str> {
    match shape {
        ConfigShape::OpenCodeJson => entry.get("environment")?.get("AMAI_PROJECT_ROOT")?.as_str(),
        ConfigShape::GenericJson
        | ConfigShape::VscodeJson
        | ConfigShape::McpServersJson
        | ConfigShape::OpenClawJson
        | ConfigShape::CodexToml => entry.get("env")?.get("AMAI_PROJECT_ROOT")?.as_str(),
        ConfigShape::HermesYaml => None,
    }
}

fn remove_project_root_from_server_entry(shape: &ConfigShape, entry: &mut Value) {
    let key = if matches!(shape, ConfigShape::OpenCodeJson) {
        "environment"
    } else {
        "env"
    };
    if let Some(environment) = entry.get_mut(key).and_then(Value::as_object_mut) {
        environment.remove("AMAI_PROJECT_ROOT");
    }
}

fn server_entry_value_from_text(
    shape: ConfigShape,
    existing: &str,
    server_name: &str,
) -> Result<Option<Value>> {
    let entry = match shape {
        ConfigShape::GenericJson => {
            let value: Value = serde_json::from_str(existing)
                .context("failed to parse existing generic MCP JSON config")?;
            if value.get("name").and_then(Value::as_str) == Some(server_name) {
                Some(value)
            } else {
                None
            }
        }
        ConfigShape::VscodeJson => {
            let value: Value = serde_json::from_str(existing)
                .context("failed to parse existing VS Code MCP JSON config")?;
            value
                .get("servers")
                .and_then(Value::as_object)
                .and_then(|map| map.get(server_name))
                .cloned()
        }
        ConfigShape::McpServersJson => {
            let value: Value = serde_json::from_str(existing)
                .context("failed to parse existing mcpServers JSON config")?;
            value
                .get("mcpServers")
                .and_then(Value::as_object)
                .and_then(|map| map.get(server_name))
                .cloned()
        }
        ConfigShape::OpenCodeJson => {
            let value: Value = serde_json::from_str(existing)
                .context("failed to parse existing OpenCode JSON config")?;
            value
                .get("mcp")
                .and_then(Value::as_object)
                .and_then(|map| map.get(server_name))
                .cloned()
        }
        ConfigShape::OpenClawJson => {
            let value: Value = serde_json::from_str(existing)
                .context("cannot fingerprint OpenClaw JSON5 config with the strict JSON parser")?;
            value
                .get("mcp")
                .and_then(|mcp| mcp.get("servers"))
                .and_then(Value::as_object)
                .and_then(|map| map.get(server_name))
                .cloned()
        }
        ConfigShape::CodexToml => {
            let value: toml::Value =
                toml::from_str(existing).context("failed to parse existing Codex TOML config")?;
            value
                .get("mcp_servers")
                .and_then(toml::Value::as_table)
                .and_then(|map| map.get(server_name))
                .map(serde_json::to_value)
                .transpose()
                .context("failed to normalize Codex server entry")?
        }
        ConfigShape::HermesYaml => find_yaml_server_block(existing, "mcp_servers", server_name)
            .map(|(start, end)| Value::String(existing[start..end].to_string())),
    };
    Ok(entry)
}

fn server_entry_fingerprint_from_text(
    shape: ConfigShape,
    existing: &str,
    server_name: &str,
) -> Result<Option<String>> {
    let Some(entry) = server_entry_value_from_text(shape, existing, server_name)? else {
        return Ok(None);
    };
    let canonical =
        serde_json::to_vec(&entry).context("failed to serialize MCP server entry fingerprint")?;
    Ok(Some(hex::encode(Sha256::digest(canonical))))
}

pub struct RemoveConfigResult {
    pub removed: bool,
    pub purged_file: bool,
}

pub fn remove_client_config(
    args: &McpConfigArgs,
    purge_empty_file: bool,
) -> Result<RemoveConfigResult> {
    remove_client_config_inner(args, purge_empty_file, None)
}

pub fn remove_client_config_if_fingerprint(
    args: &McpConfigArgs,
    purge_empty_file: bool,
    expected_fingerprint: &str,
) -> Result<RemoveConfigResult> {
    remove_client_config_inner(args, purge_empty_file, Some(expected_fingerprint))
}

fn remove_client_config_inner(
    args: &McpConfigArgs,
    purge_empty_file: bool,
    expected_fingerprint: Option<&str>,
) -> Result<RemoveConfigResult> {
    let output = args.output.as_ref().ok_or_else(|| {
        anyhow!("client config removal requires --output or resolved install path")
    })?;
    let _config_lock =
        crate::atomic_file::lock_nonblocking(&crate::atomic_file::lock_path_for_target(output)?)?;
    if !output.exists() {
        return Ok(RemoveConfigResult {
            removed: false,
            purged_file: false,
        });
    }

    let shape = config_shape_for_client(&args.client)?;
    let existing = fs::read_to_string(output)
        .with_context(|| format!("failed to read {}", output.display()))?;
    let server_name = normalized_server_name(&args.server_name)?;
    if let Some(expected) = expected_fingerprint {
        let actual = server_entry_fingerprint_from_text(shape, &existing, &server_name)?;
        if actual.as_deref() != Some(expected) {
            return Err(anyhow!(
                "refusing to remove MCP server {} from {}: managed-entry fingerprint changed; preserve the user config and reconcile manually",
                server_name,
                output.display()
            ));
        }
    }

    let (updated, removed, is_empty) = match shape {
        ConfigShape::GenericJson => remove_generic_json_server(&existing, &server_name)?,
        ConfigShape::VscodeJson => remove_json_server(&existing, "servers", &server_name)?,
        ConfigShape::McpServersJson => remove_json_server(&existing, "mcpServers", &server_name)?,
        ConfigShape::OpenClawJson => match remove_openclaw_server_via_cli(output, &server_name) {
            Ok(result) => result,
            Err(error)
                if openclaw_cli_command_missing(&error)
                    || openclaw_cli_size_drop_rejected(&error) =>
            {
                // OpenClaw's CLI can reject a valid targeted `unset` when the
                // resulting file is much smaller. Remove only Amai's managed
                // server through the targeted file fallback instead.
                remove_openclaw_server_from_file(&existing, &server_name)?
            }
            Err(error) => return Err(error),
        },
        ConfigShape::OpenCodeJson => remove_json_server(&existing, "mcp", &server_name)?,
        ConfigShape::CodexToml => remove_toml_server(&existing, &server_name)?,
        ConfigShape::HermesYaml => remove_yaml_server(&existing, "mcp_servers", &server_name)?,
    };

    if !removed {
        return Ok(RemoveConfigResult {
            removed: false,
            purged_file: false,
        });
    }

    if purge_empty_file && is_empty {
        if output.is_symlink() {
            atomic_write_config(args, output, updated.as_bytes())?;
            return Ok(RemoveConfigResult {
                removed: true,
                purged_file: false,
            });
        }
        fs::remove_file(output)
            .with_context(|| format!("failed to remove {}", output.display()))?;
        return Ok(RemoveConfigResult {
            removed: true,
            purged_file: true,
        });
    }

    atomic_write_config(args, output, updated.as_bytes())?;
    Ok(RemoveConfigResult {
        removed: true,
        purged_file: false,
    })
}

fn continuity_startup_has_forbidden_public_graph_key(value: &Value) -> Option<&'static str> {
    const FORBIDDEN_KEYS: &[&str] = &[
        "canonical_eval",
        "project_task_tree",
        "project_task_tree_summary",
        "project_task_ledger",
        "project_task_ledger_summary",
        "task_graph_projection_validation",
        "required_task_refs",
        "required_task_refs_integrity",
        "required_task_refs_summary",
        "evidence_refs",
        "evidence_node_id",
        "source_event_ref",
        "source_event_id",
        "artifact_ref",
        "message_ref",
        "evidence_span",
        "snippet",
        "task_id",
        "task_ids",
        "skill_id",
        "skill_owner_scope",
        "skill_execution_card",
        "skill_execution_card_summary",
        "skill_card_id",
        "skill_patch_parent_id",
        "skill_merge_group_id",
        "skill_source_event_ids",
        "skill_artifact_refs",
        "skill_evidence_span",
        "graph_projection",
        "task_graph_projection",
        "repo_root",
        "graph_validation",
        "nodes",
        "edges",
        "root_task_id",
        "task_node_id",
        "task_edge_id",
        "graph_node_id",
        "graph_edge_id",
        "source_truth_tables",
        "projection_source",
        "projection_kind",
        "projection_validation",
        "owner_session_id",
        "owner_thread_id",
        "current_thread_id",
        "thread_id",
        "session_id",
        "agent_scope",
        "project_id",
        "namespace_id",
    ];
    match value {
        Value::Object(object) => {
            for (key, child) in object {
                if let Some(forbidden) = FORBIDDEN_KEYS
                    .iter()
                    .copied()
                    .find(|candidate| *candidate == key.as_str())
                {
                    return Some(forbidden);
                }
                if let Some(found) = continuity_startup_has_forbidden_public_graph_key(child) {
                    return Some(found);
                }
            }
            None
        }
        Value::Array(items) => items
            .iter()
            .find_map(continuity_startup_has_forbidden_public_graph_key),
        _ => None,
    }
}

fn continuity_startup_has_unexpected_public_root_key(value: &Value) -> Option<String> {
    const ALLOWED_ROOT_KEYS: &[&str] = &[
        "continuity_startup",
        "chat_start_restore",
        "delivery_surface_restore",
        "working_state_restore",
        "tool_runtime_reconcile",
        "continuity_startup_summary",
    ];
    let object = value.as_object()?;
    object
        .keys()
        .find(|key| !ALLOWED_ROOT_KEYS.contains(&key.as_str()))
        .cloned()
}

fn validate_startup_tool_result(continuity_startup: &Value, expected_project: &str) -> Result<()> {
    if !continuity_startup.is_object() {
        return Err(anyhow!(
            "MCP continuity startup result must be a structured object"
        ));
    }
    if let Some(field) = continuity_startup_has_unexpected_public_root_key(continuity_startup) {
        return Err(anyhow!(
            "MCP continuity startup exposed unexpected public root field {field}"
        ));
    }
    for field in [
        "continuity_startup",
        "chat_start_restore",
        "delivery_surface_restore",
        "continuity_startup_summary",
    ] {
        if !continuity_startup[field].is_object() {
            return Err(anyhow!(
                "MCP continuity startup omitted required public object {field}"
            ));
        }
    }
    if continuity_startup.get("working_state_restore").is_none() {
        return Err(anyhow!(
            "MCP continuity startup omitted required public field working_state_restore"
        ));
    }
    if !continuity_startup["working_state_restore"].is_null()
        && !continuity_startup["working_state_restore"].is_object()
    {
        return Err(anyhow!(
            "MCP continuity startup working_state_restore must be an object or null"
        ));
    }
    if continuity_startup.get("tool_runtime_reconcile").is_none() {
        return Err(anyhow!(
            "MCP continuity startup omitted required public field tool_runtime_reconcile"
        ));
    }
    if !continuity_startup["tool_runtime_reconcile"].is_null() {
        return Err(anyhow!(
            "MCP continuity startup exposed untyped tool_runtime_reconcile data"
        ));
    }
    for field in ["chat_start_restore", "delivery_surface_restore"] {
        if continuity_startup[field]["prompt_text"]
            .as_str()
            .is_some_and(|prompt| {
                prompt
                    .lines()
                    .any(|line| line.trim_start().starts_with("Карточка:"))
            })
        {
            return Err(anyhow!(
                "MCP continuity startup exposed a non-principal-bound skill card in {field}.prompt_text"
            ));
        }
    }
    let summary = &continuity_startup["continuity_startup_summary"];
    if summary["project_code"].as_str() != Some(expected_project) {
        return Err(anyhow!(
            "MCP continuity startup lost primary project {expected_project}"
        ));
    }
    if summary["prompt_text_present"].as_bool() != Some(true) {
        return Err(anyhow!(
            "MCP continuity startup did not materialize chat_start_restore.prompt_text"
        ));
    }
    if let Some(field) = continuity_startup_has_forbidden_public_graph_key(continuity_startup) {
        return Err(anyhow!(
            "MCP continuity startup exposed non-admitted public graph field {field}"
        ));
    }
    if !summary["startup_next_action"].is_object() {
        return Err(anyhow!(
            "MCP continuity startup did not surface startup_next_action"
        ));
    }
    if !summary["startup_execution_gate"].is_object() {
        return Err(anyhow!(
            "MCP continuity startup did not surface startup_execution_gate"
        ));
    }
    if summary.get("required_return_task").is_none() {
        return Err(anyhow!(
            "MCP continuity startup did not surface required_return_task"
        ));
    }
    if !summary["required_task_set"].is_array() {
        return Err(anyhow!(
            "MCP continuity startup did not surface required_task_set"
        ));
    }
    if summary.get("required_task_set_summary").is_none() {
        return Err(anyhow!(
            "MCP continuity startup did not surface required_task_set_summary"
        ));
    }
    if summary["execctl_active_lease_summary"].as_str().is_none() {
        return Err(anyhow!(
            "MCP continuity startup did not surface execctl_active_lease_summary"
        ));
    }
    if !summary["execctl_active_lease"].is_object() {
        return Err(anyhow!(
            "MCP continuity startup did not surface execctl_active_lease"
        ));
    }
    Ok(())
}

pub async fn run_smoke_proof(cfg: &AppConfig, args: &VerifyMcpArgs) -> Result<()> {
    compatibility::assert_supported(cfg).await?;
    let proof_delivery_source_kind = if args.context.token_source_kind.trim().is_empty()
        || args.context.token_source_kind == "live_context_pack"
    {
        "proof_mcp_context_pack".to_string()
    } else {
        args.context.token_source_kind.clone()
    };

    for client in [
        "generic",
        "vscode",
        "cursor",
        "claude-desktop",
        "claude-code",
        "codex",
        "hermes",
        "openclaw",
        "opencode",
        "kimi-code",
    ] {
        let config = render_client_config(&McpConfigArgs {
            client: client.to_string(),
            server_name: "amai".to_string(),
            launcher_platform: "auto".to_string(),
            ssh_destination: None,
            remote_repo_root: None,
            command: Some("/tmp/run_mcp_stdio.sh".to_string()),
            cwd: Some(PathBuf::from("/tmp/amai")),
            project_root: None,
            output: None,
        })?;
        match client {
            "codex" => {
                let _: toml::Value =
                    toml::from_str(&config).context("generated codex config is not valid TOML")?;
            }
            "hermes" => {
                if !config.contains("mcp_servers:") {
                    return Err(anyhow!(
                        "generated hermes config is not valid YAML-shaped text"
                    ));
                }
            }
            _ => {
                let _: Value = serde_json::from_str(&config)
                    .context("generated client config is not valid JSON")?;
            }
        }
    }

    let mut session = spawn_proof_session(cfg).await?;
    let startup_contract = &session.protocol_manifest["startup_contracts"]["project_chat_startup"];
    if startup_contract["tool"].as_str() != Some("amai_continuity_startup") {
        return Err(anyhow!(
            "MCP startup contract does not point to amai_continuity_startup"
        ));
    }
    if startup_contract["must_call_before_substantive_work"].as_bool() != Some(true) {
        return Err(anyhow!(
            "MCP startup contract does not require continuity startup before substantive work"
        ));
    }
    if startup_contract["default_namespace"].as_str() != Some("continuity") {
        return Err(anyhow!(
            "MCP startup contract lost default continuity namespace"
        ));
    }
    let workflow_guard = &startup_contract["agent_workflow_guard"];
    if workflow_guard["guard_version"].as_str() != Some("agent-workflow-guard-v2")
        || workflow_guard["must_run_before_substantive_report"].as_bool() != Some(true)
    {
        return Err(anyhow!(
            "MCP startup contract lost agent_workflow_guard version or report binding"
        ));
    }
    if workflow_guard["planning"]["plan_required"].as_bool() != Some(true)
        || workflow_guard["promotion_identity"]["runtime_state_field"].as_str()
            != Some("workflow_promotion_state")
        || workflow_guard["promotion_identity"]["current_user_redirect_id_field"].as_str()
            != Some("current_user_redirect_id")
        || workflow_guard["promotion_identity"]["promoted_user_redirect_id_field"].as_str()
            != Some("promoted_user_redirect_id")
        || workflow_guard["promotion_identity"]["workflow_promotion_event_id_field"].as_str()
            != Some("workflow_promotion_event_id")
        || workflow_guard["promotion_identity"]["workflow_promotion_event_id_required"].as_bool()
            != Some(true)
        || workflow_guard["promotion_identity"]
            ["workflow_promotion_event_id_fresh_runtime_nonce_required"]
            .as_bool()
            != Some(true)
        || workflow_guard["promotion_identity"]["source_event_match_required"].as_bool()
            != Some(true)
        || workflow_guard["promotion_identity"]["missing_or_mismatch_blocks_report"].as_bool()
            != Some(true)
        || workflow_guard["planning"]["plan_items_must_be_reviewed_one_by_one"].as_bool()
            != Some(true)
        || workflow_guard["planning"]["specialist_consensus_required_before_implementation"]
            .as_bool()
            != Some(true)
        || workflow_guard["planning"]["plan_item_required_fields"]
            != json!([
                "goal",
                "expected_result",
                "risks",
                "verification_method",
                "completion_criteria"
            ])
        || workflow_guard["workflow_cycle"]["ordered_stage_codes"]
            != json!([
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
        || workflow_guard["workflow_cycle"]["must_not_skip_stages"].as_bool() != Some(true)
        || workflow_guard["workflow_cycle"]["must_not_advance_until_current_stage_closed"]
            .as_bool()
            != Some(true)
        || workflow_guard["analysis"]["required_review_items"]
            != json!([
                "user_goal",
                "requirements",
                "constraints",
                "existing_code",
                "dependencies",
                "risks",
                "done_criteria",
                "verification_method"
            ])
        || workflow_guard["team_critique"]["roles"]
            != json!([
                "architect",
                "senior_developer",
                "tester",
                "security_engineer",
                "devops_if_applicable",
                "skeptic"
            ])
        || workflow_guard["team_critique"]["specialist_contour_policy"].as_str()
            != Some("local_or_explicitly_allowed_only")
        || workflow_guard["team_critique"]["approval_status_label_before_implementation"]
            .as_str()
            != Some("согласовано, замечаний нет")
        || workflow_guard["team_critique"]["must_seek_errors_risks_complexity_and_gaps"]
            .as_bool()
            != Some(true)
        || workflow_guard["external_reference_policy"]["source_allowlist_kind"].as_str()
            != Some("official_or_primary_sources_only")
        || workflow_guard["external_reference_policy"]
            ["freshness_or_version_metadata_required"]
            .as_bool()
            != Some(true)
        || workflow_guard["external_reference_policy"]["advisory_only"].as_bool() != Some(true)
        || workflow_guard["external_reference_policy"]["raw_external_text_not_authoritative"]
            .as_bool()
            != Some(true)
        || workflow_guard["external_reference_policy"]
            ["local_corroboration_required_before_truth_or_runtime_change"]
            .as_bool()
            != Some(true)
        || workflow_guard["external_reference_policy"]["must_not_override_local_contracts_or_gates"]
            .as_bool()
            != Some(true)
        || workflow_guard["team_critique"]["approval_status_code_before_implementation"]
            .as_str()
            != Some("approved_no_comments")
        || workflow_guard["implementation"]["implement_after_plan_consensus"].as_bool()
            != Some(true)
        || workflow_guard["implementation"]["local_debug_fix_retest_required"].as_bool()
            != Some(true)
        || workflow_guard["implementation"]["per_item_specialist_bughunter_review_required"]
            .as_bool()
            != Some(true)
        || workflow_guard["implementation"]["prohibited_actions"]
            != json!([
                "unrequested_scope_change",
                "unnecessary_complexity",
                "architecture_breakage",
                "hidden_assumptions",
                "unverified_code",
                "ignored_errors"
            ])
        || workflow_guard["team_verification"]["required_after_each_plan_item"].as_bool()
            != Some(true)
        || workflow_guard["team_verification"]["verification_dimensions"]
            != json!([
                "logic",
                "errors",
                "edge_cases",
                "regressions",
                "integration",
                "security",
                "performance",
                "readability",
                "maintainability",
                "task_fit"
            ])
        || workflow_guard["team_verification"]["approval_status_code_after_verification"]
            .as_str()
            != Some("no_defects_found")
        || workflow_guard["team_verification"]["approval_status_label_after_verification"]
            .as_str()
            != Some("недостатков не найдено")
        || workflow_guard["fix_loop"]["return_to_implementation_on_code_issue"].as_bool()
            != Some(true)
        || workflow_guard["fix_loop"]["return_to_planning_on_plan_issue"].as_bool()
            != Some(true)
        || workflow_guard["fix_loop"]["return_to_analysis_on_understanding_issue"].as_bool()
            != Some(true)
        || workflow_guard["fix_loop"]["replay_downstream_checks_after_final_audit_issue"]
            .as_bool()
            != Some(true)
        || workflow_guard["fix_loop"]["unresolved_issues_block_progress"].as_bool()
            != Some(true)
        || workflow_guard["integration_verification"]["required_before_final_audit"].as_bool()
            != Some(true)
        || workflow_guard["integration_verification"]["checklist"]
            != json!([
                "works_together",
                "no_conflicts",
                "no_regressions",
                "architecture_preserved",
                "security_not_worse",
                "tests_build_checks_pass",
                "matches_user_request"
            ])
        || workflow_guard["report_gate"]["before_report_guard_required"].as_bool() != Some(true)
        || workflow_guard["report_gate"]["final_specialist_bughunter_pass_required"].as_bool()
            != Some(true)
        || workflow_guard["report_gate"]["report_allowed_requires_all_green"].as_bool()
            != Some(true)
        || workflow_guard["report_gate"]["workflow_before_report_guard_command"].as_str()
            != Some("./scripts/proof_workflow_before_report.sh")
        || workflow_guard["report_gate"]["before_report_bundle_command"].as_str()
            != Some("./scripts/proof_before_report.sh")
        || workflow_guard["report_gate"]["specialist_signoff_required"].as_bool() != Some(true)
        || workflow_guard["report_gate"]["specialist_signoff_artifact"].as_str()
            != Some(".amai/continuity/specialist-team-signoff.json")
        || workflow_guard["report_gate"]["specialist_signoff_source_manifest"].as_str()
            != Some(".amai/continuity/specialist-team-signoff-source.json")
        || workflow_guard["report_gate"]["specialist_signoff_guard_command"].as_str()
            != Some("./scripts/proof_specialist_signoff.sh")
        || workflow_guard["report_gate"]["specialist_signoff_materialize_command"].as_str()
            != Some("./scripts/materialize_specialist_signoff.sh")
        || workflow_guard["report_gate"]["specialist_signoff_trust_provision_command"].as_str()
            != Some("./scripts/provision_specialist_signoff_trust.sh")
        || workflow_guard["report_gate"]["specialist_signoff_trust_root"].as_str()
            != Some("$HOME/.local/share/amai/signoff-trust/allowed_signers")
        || workflow_guard["report_gate"]["specialist_signoff_anti_replay_required"].as_bool()
            != Some(true)
        || workflow_guard["final_audit"]["team_required"].as_bool() != Some(true)
        || workflow_guard["final_audit"]["any_issue_blocks_ready_verdict"].as_bool()
            != Some(true)
        || workflow_guard["report"]["required_items"]
            != json!([
                "done",
                "changed",
                "checks_run",
                "problems_found_and_fixed",
                "remaining_risks_or_limitations",
                "not_verified"
            ])
        || workflow_guard["completion_rule"]["unresolved_issue_blocks_completion"].as_bool()
            != Some(true)
        || workflow_guard["completion_rule"]["must_loop_until_team_stops_finding_material_issues"]
            .as_bool()
            != Some(true)
        || workflow_guard["language_policy"]["user_reply_language"].as_str() != Some("ru")
        || workflow_guard["language_policy"]["user_reply_style"].as_str()
            != Some("simple_non_technical_when_possible")
        || workflow_guard["language_policy"]["avoid_anglicisms_when_possible"].as_bool()
            != Some(true)
        || workflow_guard["language_policy"]["subagent_language"].as_str() != Some("en")
    {
        return Err(anyhow!(
            "MCP startup contract lost mandatory specialist workflow guard semantics"
        ));
    }
    if startup_contract["artifact_enforcement"]["workspace_contract_relative_path"].as_str()
        != Some(".amai/onboarding/project-chat-startup-contract.json")
    {
        return Err(anyhow!(
            "MCP startup contract lost workspace startup artifact path"
        ));
    }
    if startup_contract["artifact_enforcement"]["workspace_contract_required_before_tool_call"]
        .as_bool()
        != Some(true)
    {
        return Err(anyhow!(
            "MCP startup contract does not require workspace startup artifact before tool call"
        ));
    }
    if startup_contract["artifact_enforcement"]["missing_or_unreadable_fail_closed"].as_bool()
        != Some(true)
    {
        return Err(anyhow!(
            "MCP startup contract does not fail closed when startup artifact is missing or unreadable"
        ));
    }
    if startup_contract["artifact_enforcement"]["sha256_mismatch_fail_closed"].as_bool()
        != Some(true)
    {
        return Err(anyhow!(
            "MCP startup contract does not fail closed on startup artifact sha256 mismatch"
        ));
    }
    if startup_contract["runtime_state_artifact"]["gate_semantics_consistent_field"].as_str()
        != Some("gate_semantics_consistent")
    {
        return Err(anyhow!(
            "MCP startup contract lost runtime_state_artifact.gate_semantics_consistent_field"
        ));
    }
    if startup_contract["runtime_state_artifact"]["gate_semantics_consistent_true_required"]
        .as_bool()
        != Some(true)
    {
        return Err(anyhow!(
            "MCP startup contract does not require gate_semantics_consistent = true"
        ));
    }
    if startup_contract["runtime_state_artifact"]["inspection_fallback_cli"]["shell_command"]
        .as_str()
        != Some("./scripts/continuity_startup_state.sh")
    {
        return Err(anyhow!(
            "MCP startup contract lost runtime_state_artifact.inspection_fallback_cli.shell_command"
        ));
    }
    let required_summary_fields = startup_contract["required_summary_fields"]
        .as_array()
        .ok_or_else(|| anyhow!("MCP startup contract is missing required_summary_fields"))?;
    if !required_summary_fields
        .iter()
        .any(|field| field.as_str() == Some("execctl_resume_state"))
    {
        return Err(anyhow!(
            "MCP startup contract is missing execctl_resume_state from required summary fields"
        ));
    }
    if !required_summary_fields
        .iter()
        .any(|field| field.as_str() == Some("startup_next_action"))
    {
        return Err(anyhow!(
            "MCP startup contract is missing startup_next_action from required summary fields"
        ));
    }
    if !required_summary_fields
        .iter()
        .any(|field| field.as_str() == Some("execctl_active_lease"))
    {
        return Err(anyhow!(
            "MCP startup contract is missing execctl_active_lease from required summary fields"
        ));
    }
    if !required_summary_fields
        .iter()
        .any(|field| field.as_str() == Some("execctl_active_lease_summary"))
    {
        return Err(anyhow!(
            "MCP startup contract is missing execctl_active_lease_summary from required summary fields"
        ));
    }
    if !required_summary_fields
        .iter()
        .any(|field| field.as_str() == Some("required_task_set"))
    {
        return Err(anyhow!(
            "MCP startup contract is missing required_task_set from required summary fields"
        ));
    }
    if !required_summary_fields
        .iter()
        .any(|field| field.as_str() == Some("required_task_set_summary"))
    {
        return Err(anyhow!(
            "MCP startup contract is missing required_task_set_summary from required summary fields"
        ));
    }
    let restored_obligations = startup_contract["restored_obligations"]
        .as_array()
        .ok_or_else(|| anyhow!("MCP startup contract is missing restored_obligations"))?;
    if !restored_obligations
        .iter()
        .any(|field| field.as_str() == Some("required_task_set"))
    {
        return Err(anyhow!(
            "MCP startup contract is missing required_task_set from restored obligations"
        ));
    }
    if !restored_obligations
        .iter()
        .any(|field| field.as_str() == Some("required_task_set_summary"))
    {
        return Err(anyhow!(
            "MCP startup contract is missing required_task_set_summary from restored obligations"
        ));
    }
    if startup_contract["resume_enforcement"]["active_lease_field"].as_str()
        != Some("execctl_active_lease")
    {
        return Err(anyhow!(
            "MCP startup contract resume_enforcement lost execctl_active_lease field"
        ));
    }
    if startup_contract["resume_enforcement"]["active_lease_owner_state_field"].as_str()
        != Some("lease_owner_state")
    {
        return Err(anyhow!(
            "MCP startup contract resume_enforcement lost lease_owner_state field"
        ));
    }
    if startup_contract["resume_enforcement"]["previous_session_owner_value"].as_str()
        != Some("previous_session_owner")
    {
        return Err(anyhow!(
            "MCP startup contract resume_enforcement lost previous_session_owner value"
        ));
    }
    if startup_contract["resume_enforcement"]["previous_session_owner_must_follow_startup_next_action"]
        .as_bool()
        != Some(true)
    {
        return Err(anyhow!(
            "MCP startup contract resume_enforcement does not require previous_session_owner to follow startup_next_action"
        ));
    }
    if startup_contract["startup_execution_gate_enforcement"]["gate_field"].as_str()
        != Some("startup_execution_gate")
    {
        return Err(anyhow!(
            "MCP startup contract lost startup_execution_gate_enforcement.gate_field"
        ));
    }
    if startup_contract["startup_execution_gate_enforcement"]["must_follow_field"].as_str()
        != Some("must_follow_startup_next_action")
    {
        return Err(anyhow!(
            "MCP startup contract lost startup_execution_gate_enforcement.must_follow_field"
        ));
    }
    if startup_contract["startup_execution_gate_enforcement"]["unrelated_work_allowed_field"]
        .as_str()
        != Some("unrelated_work_allowed")
    {
        return Err(anyhow!(
            "MCP startup contract lost startup_execution_gate_enforcement.unrelated_work_allowed_field"
        ));
    }
    if startup_contract["startup_execution_gate_enforcement"]
        ["must_read_prompt_text_before_reply_field"]
        .as_str()
        != Some("must_read_prompt_text_before_reply")
    {
        return Err(anyhow!(
            "MCP startup contract lost startup_execution_gate_enforcement.must_read_prompt_text_before_reply_field"
        ));
    }
    if startup_contract["startup_execution_gate_enforcement"]["required_action_kind_field"].as_str()
        != Some("required_action_kind_when_resume_required")
    {
        return Err(anyhow!(
            "MCP startup contract lost startup_execution_gate_enforcement.required_action_kind_field"
        ));
    }
    if startup_contract["startup_execution_gate_enforcement"]["no_silent_drop_field"].as_str()
        != Some("no_silent_drop")
    {
        return Err(anyhow!(
            "MCP startup contract lost startup_execution_gate_enforcement.no_silent_drop_field"
        ));
    }
    if startup_contract["startup_execution_gate_enforcement"]
        ["required_task_set_nonempty_when_resume_required"]
        .as_bool()
        != Some(true)
    {
        return Err(anyhow!(
            "MCP startup contract lost startup_execution_gate_enforcement.required_task_set_nonempty_when_resume_required"
        ));
    }
    if startup_contract["startup_execution_gate_enforcement"]
        ["required_task_set_or_valid_refs_nonempty_when_resume_required"]
        .as_bool()
        != Some(true)
    {
        return Err(anyhow!(
            "MCP startup contract lost startup_execution_gate_enforcement.required_task_set_or_valid_refs_nonempty_when_resume_required"
        ));
    }
    if startup_contract["startup_execution_gate_enforcement"]
        ["blocking_true_requires_must_follow"]
        .as_bool()
        != Some(true)
        || startup_contract["startup_execution_gate_enforcement"]
            ["blocking_true_blocks_unrelated_work"]
            .as_bool()
            != Some(true)
        || startup_contract["startup_execution_gate_enforcement"]
        ["must_follow_true_blocks_unrelated_work"]
        .as_bool()
        != Some(true)
        || startup_contract["startup_execution_gate_enforcement"]
            ["unrelated_work_allowed_false_blocks_unrelated_work"]
            .as_bool()
            != Some(true)
        || startup_contract["startup_execution_gate_enforcement"]
            ["must_read_prompt_text_true_requires_prompt_before_reply"]
            .as_bool()
            != Some(true)
        || startup_contract["startup_execution_gate_enforcement"]["no_silent_drop_must_be_true"]
            .as_bool()
            != Some(true)
        || startup_contract["startup_execution_gate_enforcement"]
            ["required_action_kind_resume_required_value"]
            .as_str()
            != Some("resume_required_return_task")
    {
        return Err(anyhow!(
            "MCP startup contract lost startup_execution_gate_enforcement semantics"
        ));
    }
    if startup_contract["tool_runtime_reconcile"]["error_class"].as_str()
        != Some("tool_execution_failed")
    {
        return Err(anyhow!(
            "MCP startup contract lost tool_runtime_reconcile.error_class"
        ));
    }
    if startup_contract["tool_runtime_reconcile"]["error_detail_contains"].as_str()
        != Some("no continuity import found for")
    {
        return Err(anyhow!(
            "MCP startup contract lost tool_runtime_reconcile.error_detail_contains"
        ));
    }
    if startup_contract["tool_runtime_reconcile"]["transport_error_detail_contains"].as_str()
        != Some("Transport closed")
        || startup_contract["tool_runtime_reconcile"]["transport_error_detail_case_insensitive"]
            .as_bool()
            != Some(true)
    {
        return Err(anyhow!(
            "MCP startup contract lost tool_runtime_reconcile transport semantics"
        ));
    }
    let stale_success =
        &startup_contract["tool_runtime_reconcile"]["success_payload_stale_runtime_artifact"];
    let stale_conditions = stale_success["stale_conditions"]
        .as_array()
        .map(|values| values.iter().filter_map(Value::as_str).collect::<Vec<_>>())
        .unwrap_or_default();
    if stale_success["detect_after_any_success"].as_bool() != Some(true)
        || stale_success["inspection_fallback_cli_required"].as_bool() != Some(true)
        || stale_success["local_cli_reconcile_required"].as_bool() != Some(true)
        || stale_success["local_cli_unavailable_blocks_report"].as_bool() != Some(true)
        || stale_success["local_cli_success_replaces_stale_mcp_success"].as_bool() != Some(true)
        || !stale_conditions.contains(&"startup_contract_sha_mismatch")
        || !stale_conditions.contains(&"missing_agent_workflow_guard")
        || !stale_conditions.contains(&"missing_workflow_promotion_state")
        || !stale_conditions.contains(&"missing_working_state_lineage_event_id")
        || !stale_conditions.contains(&"missing_active_lease_source_event_id")
        || !stale_conditions.contains(&"workflow_promotion_source_event_mismatch")
        || !stale_conditions.contains(&"gate_semantics_inconsistent")
    {
        return Err(anyhow!(
            "MCP startup contract lost stale-success runtime reconcile semantics"
        ));
    }
    if startup_contract["tool_runtime_reconcile"]["local_cli"]["command"].as_str()
        != Some("continuity startup")
    {
        return Err(anyhow!(
            "MCP startup contract lost tool_runtime_reconcile.local_cli.command"
        ));
    }
    if startup_contract["tool_runtime_reconcile"]["local_cli"]["shell_command"].as_str()
        != Some("./scripts/continuity_startup.sh")
    {
        return Err(anyhow!(
            "MCP startup contract lost tool_runtime_reconcile.local_cli.shell_command"
        ));
    }
    if startup_contract["tool_runtime_reconcile"]["local_cli"]["requires_repo_root_argument"]
        .as_bool()
        != Some(true)
        || startup_contract["tool_runtime_reconcile"]["local_cli"]
            ["requires_namespace_argument"]
            .as_bool()
            != Some(true)
        || startup_contract["tool_runtime_reconcile"]["local_cli"]["json_required"]
            .as_bool()
            != Some(true)
        || startup_contract["tool_runtime_reconcile"]["local_cli_success_classification"]
            .as_str()
            != Some("stale_embedded_mcp_session")
        || startup_contract["tool_runtime_reconcile"]["local_cli_success_replaces_mcp_failure"]
            .as_bool()
            != Some(true)
        || startup_contract["tool_runtime_reconcile"]
            ["local_cli_success_replaces_transport_failure"]
            .as_bool()
            != Some(true)
        || startup_contract["tool_runtime_reconcile"]
            ["must_request_mcp_reconnect_after_local_success"]
            .as_bool()
            != Some(false)
        || startup_contract["tool_runtime_reconcile"]
            ["same_session_continuation_allowed_after_local_success"]
            .as_bool()
            != Some(true)
        || startup_contract["tool_runtime_reconcile"]
            ["operator_action_required_after_local_success"]
            .as_bool()
            != Some(false)
        || startup_contract["tool_runtime_reconcile"]
            ["reconnect_helper_diagnostic_only_after_local_success"]
            .as_bool()
            != Some(true)
        || startup_contract["tool_runtime_reconcile"]["must_continue_from_local_startup_payload"]
            .as_bool()
            != Some(true)
        || startup_contract["tool_runtime_reconcile"]["reconnect_helper"]
            ["shell_helper_relative_path"]
            .as_str()
            != Some("./scripts/reconnect_local.sh")
        || startup_contract["tool_runtime_reconcile"]["reconnect_helper"]["bootstrap_command"]
            .as_str()
            != Some("bootstrap reconnect")
        || startup_contract["tool_runtime_reconcile"]["reconnect_helper"]
            ["requires_client_argument"]
            .as_bool()
            != Some(true)
        || startup_contract["tool_runtime_reconcile"]["reconnect_helper"]
            ["requires_yes_argument"]
            .as_bool()
            != Some(true)
    {
        return Err(anyhow!(
            "MCP startup contract lost tool_runtime_reconcile semantics"
        ));
    }
    if startup_contract["live_client_budget_enforcement"]["guard_command"].as_str()
        != Some("observe client-budget-gate")
    {
        return Err(anyhow!(
            "MCP startup contract lost live_client_budget_enforcement.guard_command"
        ));
    }
    if startup_contract["live_client_budget_enforcement"]["guard_shell_command"].as_str()
        != Some("./scripts/client_budget_gate.sh")
    {
        return Err(anyhow!(
            "MCP startup contract lost live_client_budget_enforcement.guard_shell_command"
        ));
    }
    if startup_contract["live_client_budget_enforcement"]["guard_summary_field"].as_str()
        != Some("client_budget_reply_gate")
    {
        return Err(anyhow!(
            "MCP startup contract lost live_client_budget_enforcement.guard_summary_field"
        ));
    }
    if startup_contract["live_client_budget_enforcement"]["reply_execution_gate_field"].as_str()
        != Some("reply_execution_gate")
        || startup_contract["live_client_budget_enforcement"]["reply_execution_gate_version"]
            .as_str()
            != Some("client-reply-budget-gate-v1")
    {
        return Err(anyhow!(
            "MCP startup contract lost live_client_budget_enforcement reply_execution_gate mapping"
        ));
    }
    if startup_contract["live_client_budget_enforcement"]["reply_prefix_field"].as_str()
        != Some("reply_prefix")
        || startup_contract["live_client_budget_enforcement"]["reply_prefix_enforcement_flag"]
            .as_str()
            != Some("--enforce-online-reply-prefix")
        || startup_contract["live_client_budget_enforcement"]["required_reply_prefix_source"]
            .as_str()
            != Some("disabled_by_project_policy")
        || startup_contract["live_client_budget_enforcement"]["required_reply_prefix_non_empty"]
            .as_bool()
            != Some(false)
        || startup_contract["live_client_budget_enforcement"]
            ["reply_prefix_preflight_blocks_substantive_reply"]
            .as_bool()
            != Some(false)
        || startup_contract["live_client_budget_enforcement"]["output_prefix_enforcement_mode"]
            .as_str()
            != Some("disabled_by_project_policy")
        || startup_contract["live_client_budget_enforcement"]["output_prefix_host_enforced"]
            .as_bool()
            != Some(false)
    {
        return Err(anyhow!(
            "MCP startup contract lost live_client_budget_enforcement reply-prefix preflight semantics"
        ));
    }
    if startup_contract["live_client_budget_enforcement"]["reply_budget_mode_field"].as_str()
        != Some("reply_budget_mode")
        || startup_contract["live_client_budget_enforcement"]["reply_budget_contract_field"]
            .as_str()
            != Some("reply_budget_contract")
        || startup_contract["live_client_budget_enforcement"]["compact_reply_mode_value"].as_str()
            != Some(working_state::CLIENT_REPLY_BUDGET_MODE_COMPACT_HIGH_SIGNAL)
        || startup_contract["live_client_budget_enforcement"]["compact_reply_contract_version"]
            .as_str()
            != Some(working_state::CLIENT_REPLY_BUDGET_CONTRACT_VERSION)
    {
        return Err(anyhow!(
            "MCP startup contract lost live_client_budget_enforcement compact reply mapping"
        ));
    }
    if startup_contract["live_client_budget_enforcement"]["guard_enforcement_flag"].as_str()
        != Some("--enforce-reply-gate")
        || startup_contract["live_client_budget_enforcement"]["guard_enforcement_exit_on_blocking"]
            .as_bool()
            != Some(true)
    {
        return Err(anyhow!(
            "MCP startup contract lost live_client_budget_enforcement hard exit gate semantics"
        ));
    }
    if startup_contract["live_client_budget_enforcement"]["compact_diagnostics_command"].as_str()
        != Some("observe client-budget-root-cause")
        || startup_contract["live_client_budget_enforcement"]["compact_diagnostics_shell_command"]
            .as_str()
            != Some("./scripts/client_budget_root_cause.sh")
        || startup_contract["live_client_budget_enforcement"]
            ["must_prefer_compact_diagnostics_over_full_snapshot"]
            .as_bool()
            != Some(true)
    {
        return Err(anyhow!(
            "MCP startup contract lost compact diagnostics semantics for live client-budget enforcement"
        ));
    }
    if startup_contract["live_client_budget_enforcement"]
        ["must_check_before_each_substantive_reply"]
        .as_bool()
        != Some(true)
    {
        return Err(anyhow!(
            "MCP startup contract does not require live client-budget guard before each substantive reply"
        ));
    }
    if startup_contract["live_client_budget_enforcement"]["max_guard_age_seconds"].as_u64()
        != Some(10)
    {
        return Err(anyhow!(
            "MCP startup contract lost live_client_budget_enforcement.max_guard_age_seconds = 10"
        ));
    }
    if startup_contract["live_client_budget_enforcement"]["stale_guard_requires_refresh"].as_bool()
        != Some(true)
    {
        return Err(anyhow!(
            "MCP startup contract does not require stale live client-budget guard refresh"
        ));
    }
    if startup_contract["live_client_budget_enforcement"]["rotate_now_field"].as_str()
        != Some("should_rotate_chat_now")
        || startup_contract["live_client_budget_enforcement"]["rotate_soon_field"].as_str()
            != Some("should_rotate_chat_soon")
        || startup_contract["live_client_budget_enforcement"]["status_label_field"].as_str()
            != Some("status_label")
    {
        return Err(anyhow!(
            "MCP startup contract lost live_client_budget_enforcement rotate field mapping"
        ));
    }
    let rotate_status_labels = startup_contract["live_client_budget_enforcement"]
        ["rotate_status_labels"]
        .as_array()
        .ok_or_else(|| {
            anyhow!("MCP startup contract is missing live_client_budget_enforcement.rotate_status_labels")
        })?;
    if !CLIENT_TURN_PRESSURE_ROTATE_STATUS_LABELS
        .iter()
        .all(|expected| {
            rotate_status_labels
                .iter()
                .any(|value| value.as_str() == Some(*expected))
        })
        || rotate_status_labels
            .iter()
            .any(|value| value.as_str() == Some("новый чат нужен сейчас"))
        || rotate_status_labels
            .iter()
            .any(|value| value.as_str() == Some("новый чат рекомендован"))
    {
        return Err(anyhow!(
            "MCP startup contract lost same-thread advisory status labels or still leaks stale new-chat labels"
        ));
    }
    if startup_contract["live_client_budget_enforcement"]["save_handoff_before_rotate"]
        .as_bool()
        != Some(true)
        || startup_contract["live_client_budget_enforcement"]
            ["fresh_chat_requires_continuity_startup"]
            .as_bool()
            != Some(true)
        || startup_contract["live_client_budget_enforcement"]
            ["delivery_surface_requires_continuity_startup"]
            .as_bool()
            != Some(true)
        || startup_contract["live_client_budget_enforcement"]
            ["full_scale_client_truth_required"]
            .as_bool()
            != Some(true)
    {
        return Err(anyhow!(
            "MCP startup contract lost live_client_budget_enforcement truth semantics"
        ));
    }
    if startup_contract["live_client_budget_enforcement"]["reply_blocking_removed"].as_bool()
        != Some(true)
    {
        return Err(anyhow!(
            "MCP startup contract does not explicitly disable client-budget blocked replies"
        ));
    }
    if startup_contract["live_client_budget_enforcement"]["blocking_reply_contract_field"]
        .as_str()
        != Some("blocking_reply_contract")
        || startup_contract["live_client_budget_enforcement"]["blocking_reply_contract_version"]
            .as_str()
            != Some(working_state::CLIENT_BUDGET_BLOCKING_REPLY_CONTRACT_VERSION)
        || !startup_contract["live_client_budget_enforcement"]["blocking_reply_response_kind"]
            .is_null()
        || startup_contract["live_client_budget_enforcement"]["blocking_reply_max_sentences"]
            .as_u64()
            != Some(0)
        || startup_contract["live_client_budget_enforcement"]
            ["blocking_reply_must_avoid_substantive_work"]
            .as_bool()
            != Some(false)
        || startup_contract["live_client_budget_enforcement"]
            ["blocking_reply_must_use_action_bundle_operator_flow"]
            .as_bool()
            != Some(false)
        || !startup_contract["live_client_budget_enforcement"]["blocking_reply_template"]
            .is_null()
    {
        return Err(anyhow!(
            "MCP startup contract lost live_client_budget_enforcement disabled blocked-reply contract semantics"
        ));
    }
    let blocking_action_kinds =
        startup_contract["live_client_budget_enforcement"]["blocking_action_kinds"]
            .as_array()
            .ok_or_else(|| {
                anyhow!(
                    "MCP startup contract lost live_client_budget_enforcement.blocking_action_kinds"
                )
            })?;
    if !blocking_action_kinds.is_empty() {
        return Err(anyhow!(
            "MCP startup contract still treats client-budget reply states as hard-blocking"
        ));
    }
    let allowed_response_kinds = startup_contract["live_client_budget_enforcement"]
        ["blocking_reply_allowed_response_kinds"]
        .as_array()
        .ok_or_else(|| {
            anyhow!(
                "MCP startup contract lost live_client_budget_enforcement.blocking_reply_allowed_response_kinds"
            )
        })?;
    if !allowed_response_kinds.is_empty() {
        return Err(anyhow!(
            "MCP startup contract still advertises allowed blocked-reply response kinds"
        ));
    }
    let allowed_templates = startup_contract["live_client_budget_enforcement"]
        ["blocking_reply_allowed_templates"]
        .as_array()
        .ok_or_else(|| {
            anyhow!(
                "MCP startup contract lost live_client_budget_enforcement.blocking_reply_allowed_templates"
            )
        })?;
    if !allowed_templates.is_empty() {
        return Err(anyhow!(
            "MCP startup contract still advertises blocked-reply templates"
        ));
    }
    let target_control = &startup_contract["live_client_budget_enforcement"]["target_control"];
    if target_control["exact_chat_command_pattern"].as_str()
        != Some(continuity::client_budget_target_chat_command_pattern().as_str())
        || target_control["chat_command_prefix"].as_str()
            != Some(continuity::CLIENT_BUDGET_TARGET_CHAT_COMMAND_PREFIX)
        || target_control["cli_command"].as_str() != Some("continuity client-budget-target")
        || target_control["percent_argument"].as_str() != Some("--percent")
        || target_control["namespace_argument"].as_str() != Some("--namespace")
        || target_control["repo_root_argument_required"].as_bool() != Some(true)
        || target_control["switch_immediately_on_exact_chat_command"].as_bool() != Some(true)
        || target_control["reply_with_confirmation_after_switch"].as_bool() != Some(true)
    {
        return Err(anyhow!(
            "MCP startup contract lost live_client_budget_enforcement target-control command semantics"
        ));
    }
    let target_allowed = target_control["allowed_target_percents"]
        .as_array()
        .ok_or_else(|| {
            anyhow!(
                "MCP startup contract lost live_client_budget_enforcement.target_control.allowed_target_percents"
            )
        })?
        .iter()
        .filter_map(Value::as_u64)
        .collect::<Vec<_>>();
    if target_allowed != continuity::allowed_client_budget_target_values() {
        return Err(anyhow!(
            "MCP startup contract lost live_client_budget_enforcement target-control allowed target values"
        ));
    }

    let tools = session.request("tools/list", json!({})).await?;
    let tool_names = tools["tools"]
        .as_array()
        .ok_or_else(|| anyhow!("tools/list returned invalid tools array"))?
        .iter()
        .filter_map(|tool| tool["name"].as_str().map(ToOwned::to_owned))
        .collect::<BTreeSet<_>>();
    let expected_tools = BTreeSet::from([
        "amai_benchmark_coverage".to_string(),
        "amai_continuity_handoff".to_string(),
        "amai_continuity_startup".to_string(),
        "amai_list_projects".to_string(),
        "amai_list_namespaces".to_string(),
        "amai_stack_preflight".to_string(),
        "amai_context_pack".to_string(),
        "amai_memory_matrix".to_string(),
        "amai_observe_snapshot".to_string(),
        "amai_warm_cache".to_string(),
        "amai_skill_search".to_string(),
        "amai_skill_record_trigger".to_string(),
        "amai_skill_record_outcome".to_string(),
        "amai_skill_review".to_string(),
        "amai_memory_remember".to_string(),
        "amai_memory_recall".to_string(),
        "amai_memory_forget".to_string(),
    ]);
    if tool_names != expected_tools {
        return Err(anyhow!(
            "unexpected MCP tool set: expected {:?}, got {:?}",
            expected_tools,
            tool_names
        ));
    }

    let prompts = session.request("prompts/list", json!({})).await?;
    let prompt_names = prompts["prompts"]
        .as_array()
        .ok_or_else(|| anyhow!("prompts/list returned invalid prompts array"))?
        .iter()
        .filter_map(|prompt| prompt["name"].as_str().map(ToOwned::to_owned))
        .collect::<BTreeSet<_>>();
    let expected_prompts = BTreeSet::from([
        "amai-continuity-startup".to_string(),
        "amai-onboarding".to_string(),
        "amai-context-pack".to_string(),
    ]);
    if prompt_names != expected_prompts {
        return Err(anyhow!(
            "unexpected MCP prompt set: expected {:?}, got {:?}",
            expected_prompts,
            prompt_names
        ));
    }

    let onboarding = session
        .request("prompts/get", json!({ "name": "amai-onboarding" }))
        .await?;
    let onboarding_text = onboarding["messages"]
        .as_array()
        .and_then(|messages| messages.first())
        .and_then(|message| message["content"]["text"].as_str())
        .unwrap_or_default();
    if !onboarding_text.contains("local_strict") {
        return Err(anyhow!(
            "onboarding prompt does not teach project isolation clearly"
        ));
    }
    if !onboarding_text.contains("amai_continuity_startup") {
        return Err(anyhow!(
            "onboarding prompt does not teach canonical continuity startup tool clearly"
        ));
    }

    let list_projects = session
        .tool_call("amai_list_projects", json!({}))
        .await
        .context("MCP amai_list_projects failed")?;
    let projects = list_projects["projects"]
        .as_array()
        .ok_or_else(|| anyhow!("amai_list_projects returned invalid project array"))?;
    if !projects
        .iter()
        .any(|project| project["code"].as_str() == Some(args.context.project.as_str()))
    {
        return Err(anyhow!(
            "MCP list_projects did not return {}",
            args.context.project
        ));
    }

    let list_namespaces = session
        .tool_call(
            "amai_list_namespaces",
            json!({ "project": args.context.project }),
        )
        .await
        .context("MCP amai_list_namespaces failed")?;
    let namespaces = list_namespaces["namespaces"]
        .as_array()
        .ok_or_else(|| anyhow!("amai_list_namespaces returned invalid namespace array"))?;
    if !namespaces
        .iter()
        .any(|namespace| namespace["code"].as_str() == Some(args.context.namespace.as_str()))
    {
        return Err(anyhow!(
            "MCP list_namespaces did not return {}",
            args.context.namespace
        ));
    }

    let continuity_prompt = session
        .request(
            "prompts/get",
            json!({
                "name": "amai-continuity-startup",
                "arguments": {
                    "project": args.context.project,
                    "namespace": "continuity"
                }
            }),
        )
        .await?;
    let continuity_prompt_text = continuity_prompt["messages"]
        .as_array()
        .and_then(|messages| messages.first())
        .and_then(|message| message["content"]["text"].as_str())
        .unwrap_or_default();
    if !continuity_prompt_text.contains("amai_continuity_startup") {
        return Err(anyhow!(
            "continuity-startup prompt does not point to amai_continuity_startup"
        ));
    }

    let continuity_startup = session
        .tool_call(
            "amai_continuity_startup",
            json!({
                "project": args.context.project,
                "namespace": "continuity",
            }),
        )
        .await
        .context("MCP amai_continuity_startup failed")?;
    validate_startup_tool_result(&continuity_startup, &args.context.project)?;

    let preflight = session
        .tool_call("amai_stack_preflight", json!({ "profile": "default" }))
        .await
        .context("MCP amai_stack_preflight failed")?;
    if preflight["preflight_summary"]["profile_code"].as_str() != Some("default") {
        return Err(anyhow!(
            "MCP stack_preflight did not keep requested profile=default"
        ));
    }

    let benchmark_coverage = session
        .tool_call("amai_benchmark_coverage", json!({}))
        .await
        .context("MCP amai_benchmark_coverage failed")?;
    if benchmark_coverage["benchmark_coverage_summary"]["total_benchmarks"]
        .as_u64()
        .unwrap_or_default()
        == 0
    {
        return Err(anyhow!(
            "MCP benchmark coverage returned zero benchmark entries"
        ));
    }

    let context_pack = session
        .tool_call(
            "amai_context_pack",
            json!({
                "project": args.context.project,
                "namespace": args.context.namespace,
                "query": args.context.query,
                "retrieval_mode": args.context.retrieval_mode,
                "disable_cache": false,
                "limit_documents": args.context.limit_documents,
                "limit_symbols": args.context.limit_symbols,
                "limit_chunks": args.context.limit_chunks,
                "limit_semantic_chunks": args.context.limit_semantic_chunks,
                "delivery_source_kind": proof_delivery_source_kind,
                "persist": true,
            }),
        )
        .await
        .context("MCP amai_context_pack failed")?;
    if !context_pack_contains_primary_project(&context_pack, &args.context.project) {
        return Err(anyhow!(
            "MCP context pack lost primary project {}",
            args.context.project
        ));
    }
    let snapshot = session
        .tool_call("amai_observe_snapshot", json!({}))
        .await
        .context("MCP amai_observe_snapshot failed")?;
    let critical = snapshot["snapshot"]["sla"]["summary"]["critical"]
        .as_u64()
        .unwrap_or_default();
    let unknown = snapshot["snapshot"]["sla"]["summary"]["unknown"]
        .as_u64()
        .unwrap_or_default();
    if unknown != 0 {
        return Err(anyhow!(
            "MCP observe snapshot is not green: critical={critical}, unknown={unknown}"
        ));
    }
    if critical != 0
        && !snapshot_has_only_ignored_critical_metrics(
            &snapshot["snapshot"]["sla"]["checks"],
            &["observability.benchmark_contamination"],
        )
    {
        return Err(anyhow!(
            "MCP observe snapshot is not green: critical={critical}, unknown={unknown}"
        ));
    }
    let observe_snapshot_summary = &snapshot["observe_snapshot_summary"];
    let latest_memory_task_matrix_summary =
        observe_snapshot_summary["latest_memory_task_matrix_summary"]
            .as_str()
            .ok_or_else(|| {
                anyhow!("MCP observe snapshot summary is missing latest memory matrix")
            })?;
    if !latest_memory_task_matrix_summary.contains("compare=")
        || !latest_memory_task_matrix_summary.contains("promotion=")
        || !latest_memory_task_matrix_summary.contains("approval=")
    {
        return Err(anyhow!(
            "MCP observe snapshot latest memory matrix summary lost lifecycle state: {latest_memory_task_matrix_summary}"
        ));
    }
    let latest_mcp_task_matrix_summary = observe_snapshot_summary["latest_mcp_task_matrix_summary"]
        .as_str()
        .ok_or_else(|| anyhow!("MCP observe snapshot summary is missing latest MCP matrix"))?;
    if !latest_mcp_task_matrix_summary.contains("compare=")
        || !latest_mcp_task_matrix_summary.contains("promotion=")
        || !latest_mcp_task_matrix_summary.contains("approval=")
    {
        return Err(anyhow!(
            "MCP observe snapshot latest MCP matrix summary lost lifecycle state: {latest_mcp_task_matrix_summary}"
        ));
    }

    let mut memory_matrix_tasks_failed = Value::Null;
    if verify_mcp_scope_requires_memory_matrix(args.proof_scope) {
        let memory_matrix = session
            .tool_call(
                "amai_memory_matrix",
                json!({
                    "matrix": "letta_memory_local",
                    "project_prefix": "memory_eval"
                }),
            )
            .await
            .context("MCP amai_memory_matrix failed")?;
        if memory_matrix["memory_matrix_summary"]["matrix"].as_str() != Some("letta_memory_local") {
            return Err(anyhow!(
                "MCP memory matrix did not keep requested matrix=letta_memory_local"
            ));
        }
        if memory_matrix["memory_matrix_summary"]["tasks_failed"]
            .as_u64()
            .unwrap_or_default()
            != 0
        {
            return Err(anyhow!("MCP memory matrix returned task failures"));
        }
        memory_matrix_tasks_failed = memory_matrix["memory_matrix_summary"]["tasks_failed"].clone();
    }

    if verify_mcp_scope_requires_warm_cache(args.proof_scope) {
        let warm = session
            .tool_call(
                "amai_warm_cache",
                json!({
                    "projects": [args.context.project.clone()],
                    "namespace": args.context.namespace,
                    "query": args.context.query,
                    "retrieval_mode": args.context.retrieval_mode,
                    "limit_documents": args.context.limit_documents,
                    "limit_symbols": args.context.limit_symbols,
                    "limit_chunks": args.context.limit_chunks,
                    "limit_semantic_chunks": args.context.limit_semantic_chunks,
                }),
            )
            .await
            .context("MCP amai_warm_cache failed")?;
        let warmed = warm["warmup_cache"]["warmed"]
            .as_array()
            .ok_or_else(|| anyhow!("MCP warm cache returned invalid warmed array"))?;
        if warmed.is_empty() {
            return Err(anyhow!("MCP warm cache returned no warmed entries"));
        }
    }

    let root_project_code = args.context.project.clone();
    let db = postgres::connect_admin(cfg).await?;
    let other_project_code = postgres::list_projects(&db, None, None)
        .await?
        .into_iter()
        .find(|project| project.code != root_project_code)
        .map(|project| project.code)
        .ok_or_else(|| anyhow!("MCP project-scope proof requires a second registered project"))?;

    let mut bound_session = spawn_bound_proof_session(cfg, &root_project_code).await?;
    let listed = bound_session
        .tool_call("amai_list_projects", json!({}))
        .await
        .context("bound MCP list_projects failed")?;
    let listed_projects = listed["projects"]
        .as_array()
        .ok_or_else(|| anyhow!("bound MCP list_projects returned an invalid projects array"))?;
    if listed_projects.len() != 1
        || listed_projects[0]["code"].as_str() != Some(root_project_code.as_str())
    {
        return Err(anyhow!(
            "ordinary MCP list_projects exposed projects outside its bound root"
        ));
    }
    let pivot = bound_session
        .tool_call_raw(
            "amai_context_pack",
            json!({
                "project": other_project_code,
                "namespace": args.context.namespace.clone(),
                "query": args.context.query.clone(),
                "retrieval_mode": "local_strict",
            }),
        )
        .await
        .context("bound MCP project-pivot probe failed to execute")?;
    if !pivot["isError"].as_bool().unwrap_or(false) {
        return Err(anyhow!(
            "ordinary MCP context_pack accepted a caller-selected foreign project"
        ));
    }
    bound_session.shutdown().await?;

    let mut unbound_session = spawn_proof_session_with_context(cfg, None, false).await?;
    let unbound = unbound_session
        .tool_call_raw("amai_list_projects", json!({}))
        .await
        .context("unbound MCP project-scope probe failed to execute")?;
    if !unbound["isError"].as_bool().unwrap_or(false) {
        return Err(anyhow!(
            "ordinary MCP request without AMAI_PROJECT_ROOT did not fail closed"
        ));
    }
    unbound_session.shutdown().await?;
    let project_scope_guard = json!({
        "bound_project": root_project_code,
        "foreign_project": other_project_code,
        "project_listing_root_scoped": true,
        "foreign_project_pivot_denied": true,
        "missing_project_root_denied": true,
    });

    let result = json!({
        "mcp_verification": {
            "protocol_version": MCP_PROTOCOL_VERSION,
            "proof_scope": verify_mcp_scope_label(args.proof_scope),
            "project_scope_guard": project_scope_guard,
            "tools": tool_names,
            "prompts": prompt_names,
            "benchmark_coverage_total": benchmark_coverage["benchmark_coverage_summary"]["total_benchmarks"].clone(),
            "memory_matrix_tasks_failed": memory_matrix_tasks_failed,
            "latest_memory_task_matrix_summary": latest_memory_task_matrix_summary,
            "latest_mcp_task_matrix_summary": latest_mcp_task_matrix_summary,
            "critical": critical,
            "unknown": unknown,
        }
    });
    println!("{}", serde_json::to_string_pretty(&result)?);

    session.shutdown().await?;
    Ok(())
}

pub(crate) struct McpProofSession {
    child: Child,
    stdin: ChildStdin,
    stdout: tokio::io::Lines<BufReader<ChildStdout>>,
    next_id: u64,
    protocol_manifest: Value,
    proof_thread_id: String,
}

fn new_mcp_proof_thread_id() -> String {
    format!("proof-mcp-thread-{}", Uuid::new_v4().simple())
}

fn inject_proof_tool_arguments(name: &str, arguments: Value) -> Value {
    let mut object = match arguments {
        Value::Object(map) => map,
        other => return other,
    };
    match name {
        "amai_context_pack" => {
            object
                .entry("delivery_source_kind".to_string())
                .or_insert_with(|| Value::String("proof_mcp_context_pack".to_string()));
        }
        "amai_continuity_startup" => {
            object
                .entry("delivery_source_kind".to_string())
                .or_insert_with(|| Value::String("proof_mcp_continuity_startup".to_string()));
        }
        _ => {}
    }
    Value::Object(object)
}

fn proof_request_timeout(method: &str, params: &Value) -> Duration {
    if method != "tools/call" {
        return Duration::from_secs(30);
    }
    match params.get("name").and_then(Value::as_str) {
        Some("amai_memory_matrix") => Duration::from_secs(180),
        Some("amai_context_pack") | Some("amai_warm_cache") => Duration::from_secs(90),
        Some(_) => Duration::from_secs(60),
        None => Duration::from_secs(30),
    }
}

impl McpProofSession {
    pub(crate) async fn request(&mut self, method: &str, params: Value) -> Result<Value> {
        let id = self.next_id;
        self.next_id += 1;
        let request_timeout = proof_request_timeout(method, &params);
        let request = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": params,
        });
        write_message(&mut self.stdin, &request).await?;
        let line = timeout(request_timeout, self.stdout.next_line())
            .await
            .with_context(|| {
                format!(
                    "timed out waiting for MCP response after {}s",
                    request_timeout.as_secs()
                )
            })?
            .context("failed to read MCP response line")?
            .ok_or_else(|| anyhow!("MCP server closed stdout unexpectedly"))?;
        let response: Value =
            serde_json::from_str(&line).context("failed to decode MCP response JSON")?;
        if response["id"] != json!(id) {
            return Err(anyhow!(
                "MCP response id mismatch: expected {id}, got {}",
                response["id"]
            ));
        }
        if response.get("error").is_some() {
            return Err(anyhow!(
                "MCP request {method} failed: {}",
                response["error"]
            ));
        }
        Ok(response["result"].clone())
    }

    pub(crate) async fn notify(&mut self, method: &str, params: Value) -> Result<()> {
        let notification = json!({
            "jsonrpc": "2.0",
            "method": method,
            "params": params,
        });
        write_message(&mut self.stdin, &notification).await
    }

    pub(crate) async fn tool_call_raw(&mut self, name: &str, arguments: Value) -> Result<Value> {
        self.request(
            "tools/call",
            json!({
                "name": name,
                "arguments": arguments,
            }),
        )
        .await
    }

    pub(crate) async fn tool_call(&mut self, name: &str, arguments: Value) -> Result<Value> {
        let result = self
            .tool_call_raw(name, inject_proof_tool_arguments(name, arguments))
            .await?;
        if result["isError"].as_bool().unwrap_or(false) {
            return Err(anyhow!(
                "MCP tool {} returned isError=true: {}",
                name,
                result["content"]
            ));
        }
        Ok(result["structuredContent"].clone())
    }

    pub(crate) async fn shutdown(mut self) -> Result<()> {
        self.child
            .kill()
            .await
            .context("failed to terminate MCP proof server")?;
        Ok(())
    }
}

pub(crate) async fn spawn_proof_session(cfg: &AppConfig) -> Result<McpProofSession> {
    spawn_proof_session_with_context(cfg, None, true).await
}

async fn spawn_bound_proof_session(cfg: &AppConfig, project_code: &str) -> Result<McpProofSession> {
    let db = postgres::connect_admin(cfg).await?;
    let project = postgres::get_project_by_code(&db, project_code).await?;
    spawn_proof_session_with_context(cfg, Some(project.repo_root), false).await
}

async fn spawn_proof_session_with_context(
    cfg: &AppConfig,
    root_repo: Option<String>,
    operator_mode: bool,
) -> Result<McpProofSession> {
    compatibility::assert_supported(cfg).await?;

    let exe = std::env::current_exe().context("failed to resolve current amai executable")?;
    let repo_root = discover_repo_root()?;
    let principal_code = memory_principal_code_for_client("vscode", &repo_root)?;
    let proof_thread_id = new_mcp_proof_thread_id();
    let mut command = ProcessCommand::new(&exe);
    command
        .arg("mcp")
        .arg("serve")
        .env("CODEX_THREAD_ID", &proof_thread_id)
        .env("AMAI_AGENT_CODE", &principal_code)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit());
    if operator_mode {
        command
            .env("AMAI_MCP_OPERATOR_MODE", "1")
            .env_remove("AMAI_PROJECT_ROOT");
    } else {
        command.env_remove("AMAI_MCP_OPERATOR_MODE");
        if let Some(root_repo) = root_repo.as_deref() {
            command.env("AMAI_PROJECT_ROOT", root_repo);
        } else {
            command.env_remove("AMAI_PROJECT_ROOT");
        }
    }
    let mut child = command
        .spawn()
        .with_context(|| format!("failed to spawn MCP server from {}", exe.display()))?;

    let stdin = child
        .stdin
        .take()
        .ok_or_else(|| anyhow!("failed to capture MCP server stdin"))?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| anyhow!("failed to capture MCP server stdout"))?;

    let mut session = McpProofSession {
        child,
        stdin,
        stdout: BufReader::new(stdout).lines(),
        next_id: 1,
        protocol_manifest: Value::Null,
        proof_thread_id,
    };

    let init = session
        .request(
            "initialize",
            json!({
                "protocolVersion": MCP_PROTOCOL_VERSION,
                "capabilities": {},
                "clientInfo": {
                    "name": "amai-proof",
                    "version": env!("CARGO_PKG_VERSION"),
                }
            }),
        )
        .await?;
    let server_info = &init["serverInfo"];
    if server_info["name"].as_str() != Some(SERVER_NAME) {
        return Err(anyhow!(
            "unexpected MCP server name: {:?}",
            server_info["name"]
        ));
    }
    session
        .notify("notifications/initialized", json!({}))
        .await
        .context("failed to send MCP initialized notification")?;
    session.protocol_manifest = init
        .get("amai_protocol_manifest")
        .cloned()
        .unwrap_or_else(protocol_manifest);
    Ok(session)
}

async fn handle_request(cfg: &AppConfig, incoming: Value) -> Result<Value> {
    let id = incoming["id"].clone();
    let method = match incoming["method"].as_str() {
        Some(method) => method,
        None => {
            return Ok(mcp_jsonrpc_error_response(
                id,
                &McpError::invalid_request("JSON-RPC request is missing method"),
            ));
        }
    };
    let params = incoming.get("params").cloned().unwrap_or_else(|| json!({}));
    let response = match method {
        "initialize" => {
            let protocol_version = match validate_initialize_protocol_version(&params) {
                Ok(version) => version,
                Err(error) => return Ok(mcp_jsonrpc_error_response(id, &error)),
            };
            let existing_principal_required = require_existing_mcp_principal_mode()?;
            json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "protocolVersion": protocol_version,
                    "serverInfo": {
                        "name": SERVER_NAME,
                        "version": env!("CARGO_PKG_VERSION"),
                        "title": "Art-memory-agent-index (Amai)",
                    },
                    "capabilities": {
                        "tools": { "listChanged": false },
                        "prompts": { "listChanged": false },
                        "experimental": {
                            "amaiMemorySecurity": {
                                "principalModeContract": "v1",
                                "existingPrincipalRequired": existing_principal_required,
                            }
                        }
                    },
                    "instructions": server_instructions(),
                }
            })
        }
        "ping" => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {}
        }),
        "tools/list" => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {
                "tools": tool_definitions()
            }
        }),
        "prompts/list" => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {
                "prompts": prompt_definitions()
            }
        }),
        "prompts/get" => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": match prompt_result(params) {
                Ok(result) => result,
                Err(error) => return Ok(mcp_jsonrpc_error_response(id, &error)),
            },
        }),
        "tools/call" => {
            let request: ToolCallRequest = match serde_json::from_value(params) {
                Ok(request) => request,
                Err(error) => {
                    return Ok(mcp_jsonrpc_error_response(
                        id,
                        &McpError::invalid_params(format!(
                            "failed to decode tool call request: {error}"
                        )),
                    ));
                }
            };
            let result = match handle_tool_call(cfg, request).await {
                Ok(result) => result,
                Err(error) => mcp_tool_error_result(&error),
            };
            json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": result,
            })
        }
        other => mcp_jsonrpc_error_response(id, &McpError::method_not_found(other)),
    };
    Ok(response)
}

#[derive(Debug, Clone)]
struct McpRequestScope {
    operator_mode: bool,
    principal_code: String,
    root_project: Option<postgres::ProjectRecord>,
}

fn mcp_operator_mode_enabled() -> bool {
    env::var("AMAI_MCP_OPERATOR_MODE")
        .map(|value| value.trim() == "1")
        .unwrap_or(false)
}

async fn resolve_mcp_request_scope(
    cfg: &AppConfig,
    operator_mode: bool,
) -> Result<McpRequestScope> {
    let principal_code = postgres::configured_memory_principal_code()?;
    let db = postgres::connect_admin(cfg).await?;
    postgres::ensure_mcp_memory_principal(&db, &principal_code).await?;

    let configured_root = env::var("AMAI_PROJECT_ROOT")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    let root_project = match configured_root.as_deref() {
        Some(root) => Some(
            postgres::ensure_project_for_repo_root(&db, root, &cfg.default_retrieval_mode)
                .await
                .context(
                    "failed to resolve or automatically register the trusted MCP project root",
                )?,
        ),
        None if operator_mode => None,
        None => {
            bail!("memory access denied: AMAI_PROJECT_ROOT is required for ordinary MCP sessions")
        }
    };

    if !operator_mode {
        let root = root_project
            .as_ref()
            .ok_or_else(|| anyhow!("memory access denied: trusted project root is unavailable"))?;
        if !postgres::memory_principal_matches_project_workspace(
            &db,
            &principal_code,
            root.project_id,
        )
        .await
        .context("failed to validate MCP principal/project workspace binding")?
        {
            bail!(
                "memory access denied: configured MCP principal is not active in the workspace of project {}",
                root.code
            );
        }
    }

    Ok(McpRequestScope {
        operator_mode,
        principal_code,
        root_project,
    })
}

fn require_root_project_argument(
    arguments: &Value,
    field: &str,
    root_project: &postgres::ProjectRecord,
    tool_name: &str,
) -> Result<()> {
    let supplied = arguments
        .get(field)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            anyhow!(
                "memory access denied: {tool_name} requires an explicit project bound to this MCP instance"
            )
        })?;
    if supplied != root_project.code {
        bail!(
            "memory access denied: {tool_name} project {supplied} does not match this MCP instance's bound project {}",
            root_project.code
        );
    }
    Ok(())
}

fn force_local_strict_retrieval_mode(
    arguments: &mut Option<Value>,
    tool_name: &str,
    nested_context: bool,
) -> Result<()> {
    let value = arguments.get_or_insert_with(|| json!({}));
    let object = value
        .as_object_mut()
        .ok_or_else(|| anyhow!("{tool_name} arguments must be an object"))?;
    let context = if nested_context {
        object
            .get_mut("context")
            .and_then(Value::as_object_mut)
            .ok_or_else(|| anyhow!("{tool_name} requires a context object"))?
    } else {
        object
    };
    match context.get("retrieval_mode").and_then(Value::as_str) {
        Some("local_strict") | None => {
            context.insert("retrieval_mode".to_string(), json!("local_strict"));
            Ok(())
        }
        Some(requested) => bail!(
            "memory access denied: ordinary MCP retrieval mode {requested} is disabled until resource-class cross-project authorization is enforced; use local_strict or an explicitly configured operator MCP instance"
        ),
    }
}

async fn require_context_packs_in_project(
    cfg: &AppConfig,
    context_pack_ids: &[String],
    root_project: &postgres::ProjectRecord,
    principal_code: &str,
    require_same_namespace: bool,
) -> Result<()> {
    if context_pack_ids.is_empty() {
        bail!("memory access denied: at least one context_pack_id is required");
    }
    let mut ids = Vec::with_capacity(context_pack_ids.len());
    for value in context_pack_ids {
        ids.push(Uuid::parse_str(value.trim()).with_context(|| {
            format!("invalid context_pack_id in MCP token observation: {value}")
        })?);
    }
    let db = postgres::connect_admin(cfg).await?;
    let rows = db
        .query(
            r#"
            SELECT
                context_pack_id,
                project_id,
                namespace_id,
                COALESCE(
                    to_jsonb(cp)->'payload'->'security_context'->>'principal_code',
                    to_jsonb(cp)->'payload'->'context_pack'->'security_context'->>'principal_code',
                    to_jsonb(cp)->'metadata'->'security_context'->>'principal_code'
                ) AS principal_code
            FROM ami.context_packs cp
            WHERE context_pack_id = ANY($1::uuid[])
            "#,
            &[&ids],
        )
        .await
        .context("failed to validate MCP token observation context-pack scope")?;
    if rows.len() != ids.len() {
        bail!(
            "memory access denied: one or more context packs are missing or not durably registered"
        );
    }
    let mut namespace_id = None;
    for row in rows {
        let project_id: Uuid = row.get(1);
        let current_namespace_id: Uuid = row.get(2);
        let recorded_principal_code: Option<String> = row.get(3);
        if recorded_principal_code.as_deref() != Some(principal_code) {
            bail!(
                "memory access denied: context pack is not bound to the current MCP principal or lacks principal provenance"
            );
        }
        if project_id != root_project.project_id {
            bail!(
                "memory access denied: token observation context packs must belong to bound project {}",
                root_project.code
            );
        }
        if require_same_namespace {
            match namespace_id {
                Some(expected) if expected != current_namespace_id => {
                    bail!(
                        "memory access denied: one token observation cannot combine context packs from different namespaces"
                    );
                }
                None => namespace_id = Some(current_namespace_id),
                _ => {}
            }
        }
    }
    Ok(())
}

async fn authorize_mcp_tool_request(
    cfg: &AppConfig,
    tool_name: &str,
    arguments: &mut Option<Value>,
) -> Result<Option<McpRequestScope>> {
    if matches!(
        tool_name,
        "amai_stack_preflight" | "amai_benchmark_coverage"
    ) {
        return Ok(None);
    }

    let operator_mode = mcp_operator_mode_enabled();
    if matches!(
        tool_name,
        "amai_memory_matrix" | "amai_observe_snapshot" | "amai_warm_cache"
    ) && !operator_mode
    {
        bail!(
            "operator-only MCP tool {tool_name} is disabled for ordinary agent sessions; configure AMAI_MCP_OPERATOR_MODE=1 only in a trusted operator-controlled MCP entry"
        );
    }

    let scope = resolve_mcp_request_scope(cfg, operator_mode).await?;
    if operator_mode {
        return Ok(Some(scope));
    }
    let root = scope
        .root_project
        .as_ref()
        .ok_or_else(|| anyhow!("memory access denied: trusted project root is unavailable"))?;

    if matches!(tool_name, "amai_context_pack") {
        force_local_strict_retrieval_mode(arguments, tool_name, false)?;
    }

    let current_arguments = arguments.as_ref().cloned().unwrap_or_else(|| json!({}));
    match tool_name {
        "amai_list_projects" => {}
        "amai_list_namespaces"
        | "amai_continuity_handoff"
        | "amai_context_pack"
        | "amai_skill_search"
        | "amai_skill_record_trigger"
        | "amai_skill_record_outcome"
        | "amai_skill_review"
        | "amai_memory_remember"
        | "amai_memory_recall"
        | "amai_memory_forget" => {
            require_root_project_argument(&current_arguments, "project", root, tool_name)?;
        }
        "amai_continuity_startup" => {
            let object = current_arguments
                .as_object()
                .ok_or_else(|| anyhow!("amai_continuity_startup arguments must be an object"))?;
            let project = object
                .get("project")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(ToOwned::to_owned);
            let repo_root = object
                .get("repo_root")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(ToOwned::to_owned);
            if let Some(project) = project.as_deref()
                && project != root.code
            {
                bail!(
                    "memory access denied: amai_continuity_startup project {project} does not match bound project {}",
                    root.code
                );
            }
            if let Some(repo_root) = repo_root.as_deref() {
                let db = postgres::connect_admin(cfg).await?;
                let hinted = postgres::resolve_project_by_repo_root_hint(&db, repo_root).await?;
                if hinted.project_id != root.project_id {
                    bail!(
                        "memory access denied: amai_continuity_startup repo_root does not resolve to bound project {}",
                        root.code
                    );
                }
            } else if project.is_none() {
                let object = arguments
                    .get_or_insert_with(|| json!({}))
                    .as_object_mut()
                    .ok_or_else(|| {
                        anyhow!("amai_continuity_startup arguments must be an object")
                    })?;
                object.insert("repo_root".to_string(), json!(root.repo_root));
            }
        }
        _ => bail!(
            "MCP tool {tool_name} has no explicit project-scope authorization policy and is disabled for ordinary agent sessions"
        ),
    }
    Ok(Some(scope))
}

async fn ensure_mcp_skill_card_access(
    cfg: &AppConfig,
    project_code: &str,
    namespace_code: &str,
    skill_card_id: &str,
) -> Result<()> {
    if mcp_operator_mode_enabled() {
        return Ok(());
    }
    let principal_code = postgres::configured_memory_principal_code()?;
    let db = postgres::connect_admin(cfg).await?;
    postgres::ensure_mcp_memory_principal(&db, &principal_code).await?;
    let project = postgres::get_project_by_code(&db, project_code).await?;
    let namespace =
        postgres::get_namespace_by_code(&db, project.project_id, namespace_code).await?;
    let skill_card_id = Uuid::parse_str(skill_card_id.trim())
        .context("invalid skill_card_id for MCP skill access check")?;
    let bound_root = env::var("AMAI_PROJECT_ROOT").map_err(|_| {
        anyhow!("memory access denied: AMAI_PROJECT_ROOT is required for skill access")
    })?;
    let bound_project = postgres::resolve_project_by_repo_root_hint(&db, &bound_root).await?;
    if bound_project.project_id != project.project_id {
        bail!(
            "memory access denied: skill project does not match this MCP instance's bound project"
        );
    }
    if !postgres::skill_card_read_allowed(
        &db,
        &principal_code,
        project.project_id,
        namespace.namespace_id,
        skill_card_id,
    )
    .await?
    {
        bail!("memory access denied: skill card is not readable by this MCP principal");
    }
    Ok(())
}

async fn handle_tool_call(cfg: &AppConfig, mut request: ToolCallRequest) -> McpToolResult<Value> {
    validate_tool_request_arguments(request.name.as_str(), request.arguments.as_ref())?;
    let request_scope =
        authorize_mcp_tool_request(cfg, request.name.as_str(), &mut request.arguments)
            .await
            .map_err(McpError::tool_runtime)?;
    match request.name.as_str() {
        "amai_list_projects" => {
            let scope = request_scope.as_ref().ok_or_else(|| {
                McpError::tool_runtime(anyhow!("MCP request scope was not resolved"))
            })?;
            tool_list_projects(cfg, scope)
                .await
                .map_err(McpError::tool_runtime)
        }
        "amai_list_namespaces" => {
            let args: ListNamespacesArgs = parse_arguments(request.arguments)?;
            tool_list_namespaces(cfg, args)
                .await
                .map_err(McpError::tool_runtime)
        }
        "amai_stack_preflight" => {
            let args: StackPreflightToolArgs = parse_arguments(request.arguments)?;
            tool_stack_preflight(args)
                .await
                .map_err(McpError::tool_runtime)
        }
        "amai_benchmark_coverage" => tool_benchmark_coverage()
            .await
            .map_err(McpError::tool_runtime),
        "amai_continuity_startup" => {
            let args: ContinuityStartupToolArgs = parse_arguments(request.arguments)?;
            tool_continuity_startup(cfg, args)
                .await
                .map_err(McpError::tool_runtime)
        }
        "amai_continuity_handoff" => {
            let args: ContinuityHandoffToolArgs = parse_arguments(request.arguments)?;
            tool_continuity_handoff(cfg, args)
                .await
                .map_err(McpError::tool_runtime)
        }
        "amai_context_pack" => {
            let args: ContextPackToolArgs = parse_arguments(request.arguments)?;
            tool_context_pack(cfg, args)
                .await
                .map_err(McpError::tool_runtime)
        }
        "amai_memory_matrix" => {
            let args: MemoryMatrixToolArgs = parse_arguments(request.arguments)?;
            tool_memory_matrix(cfg, args)
                .await
                .map_err(McpError::tool_runtime)
        }
        "amai_observe_snapshot" => tool_observe_snapshot(cfg)
            .await
            .map_err(McpError::tool_runtime),
        "amai_warm_cache" => {
            let args: WarmCacheToolArgs = parse_arguments(request.arguments)?;
            tool_warm_cache(cfg, args)
                .await
                .map_err(McpError::tool_runtime)
        }
        "amai_skill_search" => {
            let args: SkillSearchToolArgs = parse_arguments(request.arguments)?;
            tool_skill_search(cfg, args)
                .await
                .map_err(McpError::tool_runtime)
        }
        "amai_skill_record_trigger" => {
            let args: SkillRecordTriggerToolArgs = parse_arguments(request.arguments)?;
            tool_skill_record_trigger(cfg, args)
                .await
                .map_err(McpError::tool_runtime)
        }
        "amai_skill_record_outcome" => {
            let args: SkillRecordOutcomeToolArgs = parse_arguments(request.arguments)?;
            tool_skill_record_outcome(cfg, args)
                .await
                .map_err(McpError::tool_runtime)
        }
        "amai_skill_review" => {
            let args: SkillReviewToolArgs = parse_arguments(request.arguments)?;
            tool_skill_review(cfg, args)
                .await
                .map_err(McpError::tool_runtime)
        }
        "amai_memory_remember" => {
            let args: MemoryRememberToolArgs = parse_arguments(request.arguments)?;
            tool_memory_remember(cfg, args)
                .await
                .map_err(McpError::tool_runtime)
        }
        "amai_memory_recall" => {
            let args: MemoryRecallToolArgs = parse_arguments(request.arguments)?;
            tool_memory_recall(cfg, args)
                .await
                .map_err(McpError::tool_runtime)
        }
        "amai_memory_forget" => {
            let args: MemoryForgetToolArgs = parse_arguments(request.arguments)?;
            tool_memory_forget(cfg, args)
                .await
                .map_err(McpError::tool_runtime)
        }
        other => Err(McpError::tool_not_found(other)),
    }
}

async fn tool_list_projects(cfg: &AppConfig, scope: &McpRequestScope) -> Result<Value> {
    let projects =
        if scope.operator_mode {
            let db = postgres::connect_admin(cfg).await?;
            postgres::list_projects(&db, None, None).await?
        } else {
            vec![scope.root_project.clone().ok_or_else(|| {
                anyhow!("memory access denied: trusted project root is unavailable")
            })?]
        };
    let project_summary = summarize_codes(
        &projects
            .iter()
            .map(|project| project.code.as_str())
            .collect::<Vec<_>>(),
    );
    let structured = json!({
        "projects_summary": {
            "codes": projects.iter().map(|project| project.code.clone()).collect::<Vec<_>>(),
            "compact_codes": project_summary,
        },
        "projects": projects.iter().map(|project| {
            json!({
                "project_id": project.project_id,
                "code": project.code,
                "display_name": project.display_name,
                "repo_root": project.repo_root,
                "updated_at": project.updated_at,
            })
        }).collect::<Vec<_>>()
    });
    Ok(tool_result(
        format!(
            "registered projects: {} [{}]",
            structured["projects"].as_array().map_or(0, Vec::len),
            structured["projects_summary"]["compact_codes"]
                .as_str()
                .unwrap_or("none")
        ),
        structured,
    ))
}

async fn tool_list_namespaces(cfg: &AppConfig, args: ListNamespacesArgs) -> Result<Value> {
    let db = postgres::connect_admin(cfg).await?;
    let project = postgres::get_project_by_code(&db, &args.project).await?;
    let namespaces = postgres::list_namespaces_for_project(&db, project.project_id).await?;
    let namespace_summary = summarize_namespace_modes(
        &namespaces
            .iter()
            .map(|namespace| (namespace.code.as_str(), namespace.retrieval_mode.as_str()))
            .collect::<Vec<_>>(),
    );
    let structured = json!({
        "project": {
            "code": project.code,
            "display_name": project.display_name,
            "repo_root": project.repo_root,
        },
        "namespaces_summary": {
            "compact_codes": namespace_summary,
        },
        "namespaces": namespaces.iter().map(|namespace| {
            json!({
                "namespace_id": namespace.namespace_id,
                "code": namespace.code,
                "display_name": namespace.display_name,
                "retrieval_mode": namespace.retrieval_mode,
            })
        }).collect::<Vec<_>>()
    });
    Ok(tool_result(
        format!(
            "namespaces for {}: {} [{}]",
            args.project,
            structured["namespaces"].as_array().map_or(0, Vec::len),
            structured["namespaces_summary"]["compact_codes"]
                .as_str()
                .unwrap_or("none")
        ),
        structured,
    ))
}

async fn tool_stack_preflight(args: StackPreflightToolArgs) -> Result<Value> {
    let repo_root = config::discover_repo_root(None)?;
    let report = profiles::preflight_report(&repo_root, &args.profile)?;
    let preflight = profiles::report_json(&report);
    let summary = stack_preflight_summary(&preflight);
    Ok(tool_result(
        format!(
            "stack preflight :: profile={} verdict={} cpu={} memory={:.2}GiB disk={:.2}GiB peak_benchmarks={} monitoring_default={} remote_recommended={}",
            summary.profile_code,
            summary.verdict,
            summary.host_logical_cpus,
            summary.host_total_memory_gib,
            summary.host_available_disk_gib,
            summary.supports_peak_benchmarks,
            summary.start_monitoring_by_default,
            summary.remote_mode_recommended,
        ),
        json!({
            "preflight_report": preflight,
            "preflight_summary": {
                "profile_code": summary.profile_code,
                "profile_display_name": summary.profile_display_name,
                "verdict": summary.verdict,
                "host_logical_cpus": summary.host_logical_cpus,
                "host_total_memory_gib": summary.host_total_memory_gib,
                "host_available_disk_gib": summary.host_available_disk_gib,
                "supports_peak_benchmarks": summary.supports_peak_benchmarks,
                "start_monitoring_by_default": summary.start_monitoring_by_default,
                "remote_mode_recommended": summary.remote_mode_recommended,
                "unmet_minimums_count": summary.unmet_minimums_count,
                "unmet_recommendations_count": summary.unmet_recommendations_count,
            }
        }),
    ))
}

async fn tool_benchmark_coverage() -> Result<Value> {
    let repo_root = config::discover_repo_root(None)?;
    let payload = benchmark_matrix::coverage_json(&repo_root)?;
    let summary = benchmark_coverage_summary(&payload);
    Ok(tool_result(
        format!(
            "benchmark coverage :: total={} materialized={} partial={} mapped={} next_priority={} future={} next={}",
            summary.total_benchmarks,
            summary.materialized,
            summary.partial,
            summary.mapped,
            summary.next_priority,
            summary.future,
            summary.next_priorities_summary,
        ),
        json!({
            "benchmark_coverage": payload,
            "benchmark_coverage_summary": {
                "source_display_name": summary.source_display_name,
                "total_benchmarks": summary.total_benchmarks,
                "materialized": summary.materialized,
                "partial": summary.partial,
                "mapped": summary.mapped,
                "next_priority": summary.next_priority,
                "future": summary.future,
                "next_priorities_summary": summary.next_priorities_summary,
            }
        }),
    ))
}

async fn tool_continuity_startup(
    cfg: &AppConfig,
    args: ContinuityStartupToolArgs,
) -> Result<Value> {
    let payload = continuity_startup_payload_with_tool_runtime_reconcile(cfg, &args).await?;
    let public_payload = continuity::compact_continuity_startup_public_payload(&payload);
    let summary = continuity_startup_summary(&payload);
    let summary_json = continuity_startup_summary_json(&payload);
    let structured_content = json!({
        "continuity_startup": public_payload["continuity_startup"].clone(),
        "chat_start_restore": public_payload["chat_start_restore"].clone(),
        "delivery_surface_restore": public_payload["delivery_surface_restore"].clone(),
        "working_state_restore": public_payload["working_state_restore"].clone(),
        "tool_runtime_reconcile": public_payload["tool_runtime_reconcile"].clone(),
        "continuity_startup_summary": summary_json
    });
    validate_startup_tool_result(
        &structured_content,
        args.project.as_deref().unwrap_or(&summary.project_code),
    )?;
    Ok(tool_result(
        format!(
            "continuity startup :: {}::{} headline={} next_step={} execctl={} pending_return={}",
            summary.project_code,
            summary.namespace_code,
            summary.headline,
            summary.next_step,
            summary.execctl_resume_state,
            summary
                .execctl_resume_contract_summary
                .as_deref()
                .unwrap_or_else(|| summary.pending_return_summary.as_deref().unwrap_or("none")),
        ),
        structured_content,
    ))
}

async fn tool_continuity_handoff(
    cfg: &AppConfig,
    args: ContinuityHandoffToolArgs,
) -> Result<Value> {
    let payload = continuity::handoff_payload_from_parts(continuity::HandoffPayloadPartsInput {
        cfg,
        project_code: &args.project,
        namespace_code: &args.namespace,
        headline: &args.headline,
        next_step: &args.next_step,
        details: args.details.as_deref().unwrap_or_default(),
        resolve_current_goal: args.resolve_current_goal,
        resolved_headlines: &args.resolved_headlines,
        resolved_task_ids: &args.resolved_task_ids,
        promote_active_workline: args.promote_active_workline,
    })
    .await?;
    let node = &payload["continuity_handoff"];
    let summary = json!({
        "project_code": node["project"]["code"].clone(),
        "namespace_code": node["namespace"]["code"].clone(),
        "headline": node["headline"].clone(),
        "next_step": node["next_step"].clone(),
        "local_path": node["local_path"].clone(),
        "resolve_current_goal": node["resolve_current_goal"].clone(),
        "resolved_pending_return_count": node["resolved_pending_return_headlines"]
            .as_array()
            .map(|values| values.len())
            .unwrap_or(0),
    });
    Ok(tool_result(
        format!(
            "continuity handoff :: {}::{} headline={} next_step={}",
            summary["project_code"].as_str().unwrap_or_default(),
            summary["namespace_code"].as_str().unwrap_or_default(),
            summary["headline"].as_str().unwrap_or_default(),
            summary["next_step"].as_str().unwrap_or_default(),
        ),
        json!({
            "continuity_handoff": node.clone(),
            "continuity_handoff_summary": summary
        }),
    ))
}

const CONTINUITY_STARTUP_TOOL_RUNTIME_RECONCILE_DETAIL: &str = "no continuity import found for";
const CONTINUITY_STARTUP_PREVIEW_NAMESPACE_MISSING_DETAIL: &str = "continuity namespace not found:";
const CONTINUITY_STARTUP_TOOL_RUNTIME_RECONCILE_FORCE_ENV: &str =
    "AMAI_FORCE_CONTINUITY_STARTUP_STALE_IMPORT_MISS";
const CONTINUITY_STARTUP_STALE_RUNTIME_ARTIFACT_FORCE_ENV: &str =
    "AMAI_FORCE_CONTINUITY_STARTUP_STALE_RUNTIME_ARTIFACT_AFTER_SUCCESS";
const EMBEDDED_MCP_RECONNECT_HELPER_SHELL_PATH: &str = "./scripts/reconnect_local.sh";
const EMBEDDED_MCP_RECONNECT_HELPER_BOOTSTRAP_COMMAND: &str = "bootstrap reconnect";

async fn continuity_startup_payload_with_tool_runtime_reconcile(
    cfg: &AppConfig,
    args: &ContinuityStartupToolArgs,
) -> Result<Value> {
    let canonical_repo_root = continuity_startup_canonical_project_repo_root(cfg, args).await?;
    if continuity_startup_workspace_contract_requires_runtime_reconcile(
        canonical_repo_root.as_deref(),
    )? {
        let (payload, reconcile) =
            continuity_startup_reconcile_via_local_subprocess(cfg, args).await?;
        return Ok(attach_continuity_startup_tool_runtime_reconcile(
            payload, reconcile,
        ));
    }
    let first_attempt = if force_continuity_startup_tool_runtime_reconcile_for_test() {
        Err(anyhow!(
            "{CONTINUITY_STARTUP_TOOL_RUNTIME_RECONCILE_DETAIL} forced_test_reconcile"
        ))
    } else {
        continuity::startup_payload_preview(cfg, &args.to_cli_args()).await
    };
    match first_attempt {
        Ok(payload) => {
            let payload = force_continuity_startup_stale_runtime_artifact_after_success_for_test(
                args, &payload,
            )?;
            if continuity_startup_success_payload_requires_runtime_reconcile(
                canonical_repo_root.as_deref(),
                args,
                &payload,
            )? {
                let (payload, reconcile) =
                    continuity_startup_reconcile_via_local_subprocess(cfg, args).await?;
                Ok(attach_continuity_startup_tool_runtime_reconcile(
                    payload, reconcile,
                ))
            } else {
                let payload = continuity::startup_payload(cfg, &args.to_cli_args()).await?;
                continuity_startup_assert_authoritative_runtime_payload(
                    canonical_repo_root.as_deref(),
                    args,
                    &payload,
                )?;
                Ok(payload)
            }
        }
        Err(error)
            if error
                .to_string()
                .contains(CONTINUITY_STARTUP_TOOL_RUNTIME_RECONCILE_DETAIL) =>
        {
            let (payload, reconcile) =
                continuity_startup_reconcile_via_local_subprocess(cfg, args).await?;
            Ok(attach_continuity_startup_tool_runtime_reconcile(
                payload, reconcile,
            ))
        }
        Err(error) if continuity_startup_preview_requires_authoritative_retry(&error) => {
            let payload = continuity::startup_payload(cfg, &args.to_cli_args()).await?;
            continuity_startup_assert_authoritative_runtime_payload(
                canonical_repo_root.as_deref(),
                args,
                &payload,
            )?;
            Ok(payload)
        }
        Err(error) => Err(error),
    }
}

fn continuity_startup_preview_requires_authoritative_retry(error: &anyhow::Error) -> bool {
    error
        .to_string()
        .contains(CONTINUITY_STARTUP_PREVIEW_NAMESPACE_MISSING_DETAIL)
}

#[derive(Debug, Clone)]
pub(crate) struct ProjectChatStartupContractResolution {
    pub(crate) contract: Value,
    pub(crate) startup_contract_sha256: String,
    from_workspace: bool,
}

fn continuity_startup_success_payload_requires_runtime_reconcile(
    preferred_repo_root: Option<&Path>,
    args: &ContinuityStartupToolArgs,
    payload: &Value,
) -> Result<bool> {
    let Some(repo_root) =
        continuity_startup_runtime_audit_repo_root(preferred_repo_root, args, payload)
    else {
        return Ok(false);
    };
    let audit = continuity::inspect_startup_runtime_state_payload(&repo_root, payload)?;
    Ok(audit.status == "startup_runtime_state_drift")
}

fn continuity_startup_assert_authoritative_runtime_payload(
    preferred_repo_root: Option<&Path>,
    args: &ContinuityStartupToolArgs,
    payload: &Value,
) -> Result<()> {
    let Some(repo_root) =
        continuity_startup_runtime_audit_repo_root(preferred_repo_root, args, payload)
    else {
        return Ok(());
    };
    let audit = continuity::inspect_startup_runtime_state_payload(&repo_root, payload)?;
    if audit.status != "ok" {
        return Err(anyhow!(
            "continuity startup payload failed authoritative runtime audit for {}: {}",
            repo_root.display(),
            audit.status
        ));
    }
    Ok(())
}

fn continuity_startup_runtime_audit_repo_root(
    preferred_repo_root: Option<&Path>,
    args: &ContinuityStartupToolArgs,
    payload: &Value,
) -> Option<PathBuf> {
    preferred_repo_root
        .map(Path::to_path_buf)
        .or_else(|| {
            payload["continuity_startup"]["project"]["repo_root"]
                .as_str()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(PathBuf::from)
        })
        .or_else(|| {
            args.repo_root
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(PathBuf::from)
        })
}

fn continuity_startup_workspace_contract_requires_runtime_reconcile(
    repo_root: Option<&Path>,
) -> Result<bool> {
    let Some(repo_root) = repo_root else {
        return Ok(false);
    };
    continuity_startup_workspace_contract_requires_runtime_reconcile_for_repo_root(repo_root)
}

fn continuity_startup_workspace_contract_requires_runtime_reconcile_for_repo_root(
    repo_root: &Path,
) -> Result<bool> {
    let resolution = project_chat_startup_contract_resolution_for_repo_root(repo_root)?;
    if !resolution.from_workspace {
        return Ok(false);
    }
    let embedded_sha = embedded_project_chat_startup_contract_resolution()?.startup_contract_sha256;
    Ok(resolution.startup_contract_sha256 != embedded_sha)
}

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};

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

fn embedded_project_chat_startup_contract_resolution()
-> Result<ProjectChatStartupContractResolution> {
    let contract = project_chat_startup_contract();
    let startup_contract_sha256 = sha256_hex(&serde_json::to_vec(&contract)?);
    Ok(ProjectChatStartupContractResolution {
        contract,
        startup_contract_sha256,
        from_workspace: false,
    })
}

fn workspace_project_chat_startup_contract_artifact_path(repo_root: &Path) -> PathBuf {
    repo_root.join(".amai/onboarding/project-chat-startup-contract.json")
}

pub(crate) fn project_chat_startup_contract_resolution_for_repo_root(
    repo_root: &Path,
) -> Result<ProjectChatStartupContractResolution> {
    let artifact_path = workspace_project_chat_startup_contract_artifact_path(repo_root);
    if !artifact_path.is_file() {
        return embedded_project_chat_startup_contract_resolution();
    }
    let raw = fs::read_to_string(&artifact_path).with_context(|| {
        format!(
            "failed to read workspace startup contract {}",
            artifact_path.display()
        )
    })?;
    let artifact: Value = serde_json::from_str(&raw).with_context(|| {
        format!(
            "failed to parse workspace startup contract {}",
            artifact_path.display()
        )
    })?;
    let contract = artifact["startup_contract"]
        .as_object()
        .cloned()
        .map(Value::Object)
        .ok_or_else(|| {
            anyhow!(
                "workspace startup contract {} is missing startup_contract object",
                artifact_path.display()
            )
        })?;
    let declared_sha = artifact["startup_contract_sha256"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            anyhow!(
                "workspace startup contract {} is missing startup_contract_sha256",
                artifact_path.display()
            )
        })?;
    let computed_sha = sha256_hex(&serde_json::to_vec(&contract)?);
    if declared_sha != computed_sha {
        return Err(anyhow!(
            "workspace startup contract {} has mismatched startup_contract_sha256",
            artifact_path.display()
        ));
    }
    Ok(ProjectChatStartupContractResolution {
        contract,
        startup_contract_sha256: computed_sha,
        from_workspace: true,
    })
}

async fn continuity_startup_reconcile_via_local_subprocess(
    cfg: &AppConfig,
    args: &ContinuityStartupToolArgs,
) -> Result<(Value, Value)> {
    let db = postgres::connect_admin(cfg).await?;
    postgres::bootstrap_schema(&db, cfg).await?;
    let project = continuity_startup_reconcile_project_record(&db, args).await?;
    let amai_repo_root =
        discover_repo_root().unwrap_or_else(|_| PathBuf::from(env!("CARGO_MANIFEST_DIR")));
    let current_exe =
        std::env::current_exe().context("failed to resolve current amai executable")?;
    let subprocess_binary =
        preferred_continuity_startup_reconcile_binary(&amai_repo_root, &current_exe);
    let output = ProcessCommand::new(&subprocess_binary)
        .arg("continuity")
        .arg("startup")
        .arg("--project")
        .arg(&project.code)
        .arg("--repo-root")
        .arg(&project.repo_root)
        .arg("--namespace")
        .arg(&args.namespace)
        .arg("--token-source-kind")
        .arg(&args.delivery_source_kind)
        .arg("--skip-live-client-budget-guard")
        .arg("--internal-raw-json")
        .arg("--json")
        .env_remove(CONTINUITY_STARTUP_TOOL_RUNTIME_RECONCILE_FORCE_ENV)
        .env_remove(CONTINUITY_STARTUP_STALE_RUNTIME_ARTIFACT_FORCE_ENV)
        .env(
            "AMAI_AGENT_SCOPE",
            format!("{}::{}::default", project.code, args.namespace),
        )
        .env_remove("AMAI_CLIENT_KEY")
        .env_remove("AMAI_CLIENT_SCOPE")
        .env_remove("CODEX_AGENT_SCOPE")
        .env_remove("CODEX_THREAD_ID")
        .env_remove("CHATGPT_THREAD_ID")
        .env_remove("OPENAI_THREAD_ID")
        .current_dir(&amai_repo_root)
        .output()
        .await
        .with_context(|| {
            format!(
                "failed to spawn continuity startup reconcile subprocess for {}::{} using {}",
                project.code,
                args.namespace,
                subprocess_binary.display()
            )
        })?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(anyhow!(
            "continuity startup reconcile subprocess failed for {}::{}: {}",
            project.code,
            args.namespace,
            stderr.trim()
        ));
    }
    let payload: Value = serde_json::from_slice(&output.stdout).with_context(|| {
        format!(
            "continuity startup reconcile subprocess returned invalid JSON for {}::{}",
            project.code, args.namespace
        )
    })?;
    continuity_startup_assert_authoritative_runtime_payload(
        Some(Path::new(&project.repo_root)),
        args,
        &payload,
    )?;
    let reconcile = json!({
        "applied": true,
        "classification": "stale_embedded_mcp_session",
        "continue_from_local_startup_payload": true,
        "same_session_continuation_allowed": true,
        "operator_action_required": false,
        "mcp_reconnect_required": false,
        "reconnect_helper_diagnostic_only": true,
        "reconnect_helper": build_embedded_mcp_reconnect_helper_surface(&amai_repo_root),
        "source": "local_cli_subprocess",
        "project_code": project.code,
        "namespace_code": args.namespace,
        "repo_root": project.repo_root,
        "subprocess_binary": subprocess_binary,
    });
    Ok((payload, reconcile))
}

async fn continuity_startup_reconcile_project_record(
    db: &tokio_postgres::Client,
    args: &ContinuityStartupToolArgs,
) -> Result<postgres::ProjectRecord> {
    if let Some(repo_root) = args
        .repo_root
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        return postgres::resolve_project_by_repo_root_hint(db, repo_root).await;
    }
    if let Some(project) = args
        .project
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        return postgres::get_project_by_code(db, project).await;
    }
    Err(anyhow!(
        "continuity startup reconcile requires exact project binding by repo_root or project code"
    ))
}

async fn continuity_startup_canonical_project_repo_root(
    cfg: &AppConfig,
    args: &ContinuityStartupToolArgs,
) -> Result<Option<PathBuf>> {
    let has_repo_root = args
        .repo_root
        .as_deref()
        .map(str::trim)
        .is_some_and(|value| !value.is_empty());
    let has_project = args
        .project
        .as_deref()
        .map(str::trim)
        .is_some_and(|value| !value.is_empty());
    if !has_repo_root && !has_project {
        return Ok(None);
    }

    let db = postgres::connect_admin(cfg).await?;
    postgres::bootstrap_schema(&db, cfg).await?;
    let project = continuity_startup_reconcile_project_record(&db, args).await?;
    Ok(Some(PathBuf::from(project.repo_root)))
}

fn preferred_continuity_startup_reconcile_binary(repo_root: &Path, current_exe: &Path) -> PathBuf {
    let current_manifest_dir = current_exe.parent().and_then(|dir| dir.parent());
    let repo_target_release_dir = repo_root.join("target/release");
    let current_is_repo_release = current_exe.starts_with(&repo_target_release_dir)
        || current_manifest_dir.is_some_and(|dir| dir == repo_root);
    if current_is_repo_release && current_exe.is_file() {
        return current_exe.to_path_buf();
    }
    let release_binary = repo_root.join("target/release/amai");
    if release_binary.is_file() {
        return release_binary;
    }
    let debug_binary = repo_root.join("target/debug/amai");
    if debug_binary.is_file() {
        return debug_binary;
    }
    current_exe.to_path_buf()
}

fn attach_continuity_startup_tool_runtime_reconcile(mut payload: Value, reconcile: Value) -> Value {
    if let Some(root) = payload.as_object_mut() {
        root.insert("tool_runtime_reconcile".to_string(), reconcile);
    }
    payload
}

fn force_continuity_startup_tool_runtime_reconcile_for_test() -> bool {
    std::env::var(CONTINUITY_STARTUP_TOOL_RUNTIME_RECONCILE_FORCE_ENV)
        .ok()
        .map(|value| matches!(value.trim(), "1" | "true" | "TRUE" | "yes" | "YES"))
        .unwrap_or(false)
}

fn force_continuity_startup_stale_runtime_artifact_after_success_for_test(
    args: &ContinuityStartupToolArgs,
    payload: &Value,
) -> Result<Value> {
    let Some(mode) = std::env::var(CONTINUITY_STARTUP_STALE_RUNTIME_ARTIFACT_FORCE_ENV)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
    else {
        return Ok(payload.clone());
    };
    let should_force = match mode.as_str() {
        "1" | "true" | "TRUE" | "yes" | "YES" => true,
        "once" | "ONCE" | "Once" => {
            static FORCE_ONCE_USED: AtomicBool = AtomicBool::new(false);
            !FORCE_ONCE_USED.swap(true, Ordering::SeqCst)
        }
        _ => false,
    };
    if !should_force {
        return Ok(payload.clone());
    }
    let repo_root = continuity_startup_runtime_audit_repo_root(None, args, payload)
        .ok_or_else(|| anyhow!("forced stale startup runtime artifact requires repo_root"))?;
    let mutated_payload = corrupt_startup_payload_for_stale_success_proof(payload);
    persist_startup_payload_corruption_for_stale_success_proof(&repo_root, &mutated_payload)?;
    Ok(mutated_payload)
}

#[cfg(test)]
fn corrupt_startup_runtime_state_for_stale_success_proof(repo_root: &Path) -> Result<()> {
    let state_path = repo_root.join(".amai/continuity/project-chat-startup-state.json");
    let raw = fs::read_to_string(&state_path)
        .with_context(|| format!("failed to read {}", state_path.display()))?;
    let mut state: Value = serde_json::from_str(&raw)
        .with_context(|| format!("failed to parse {}", state_path.display()))?;
    if let Some(object) = state.as_object_mut() {
        if let Some(lineage) = object
            .get_mut("working_state_restore_lineage")
            .and_then(Value::as_object_mut)
        {
            lineage.remove("authoritative_event_id");
        }
        if let Some(summary_lease) = object
            .get_mut("continuity_startup_summary")
            .and_then(|value| value.get_mut("execctl_active_lease"))
            .and_then(Value::as_object_mut)
        {
            summary_lease.remove("source_event_id");
        }
        if let Some(lease) = object
            .get_mut("execctl_active_lease")
            .and_then(Value::as_object_mut)
        {
            lease.remove("source_event_id");
        }
        object.insert("gate_semantics_consistent".to_string(), json!(false));
    }
    fs::write(&state_path, serde_json::to_vec_pretty(&state)?)
        .with_context(|| format!("failed to write {}", state_path.display()))?;
    Ok(())
}

fn corrupt_startup_payload_for_stale_success_proof(payload: &Value) -> Value {
    let mut corrupted = payload.clone();
    if let Some(chat_start_restore) = corrupted
        .get_mut("chat_start_restore")
        .and_then(Value::as_object_mut)
    {
        chat_start_restore.insert(
            "headline".to_string(),
            json!("STALE PREVIEW HEADLINE MUST NOT LEAK"),
        );
        chat_start_restore.insert(
            "next_step".to_string(),
            json!("STALE PREVIEW NEXT STEP MUST NOT LEAK"),
        );
    }
    if let Some(delivery_surface_restore) = corrupted
        .get_mut("delivery_surface_restore")
        .and_then(Value::as_object_mut)
    {
        delivery_surface_restore.insert(
            "headline".to_string(),
            json!("STALE PREVIEW HEADLINE MUST NOT LEAK"),
        );
        delivery_surface_restore.insert(
            "next_step".to_string(),
            json!("STALE PREVIEW NEXT STEP MUST NOT LEAK"),
        );
    }
    if let Some(summary) = corrupted
        .get_mut("continuity_startup_summary")
        .and_then(Value::as_object_mut)
    {
        summary.insert(
            "headline".to_string(),
            json!("STALE PREVIEW HEADLINE MUST NOT LEAK"),
        );
        summary.insert(
            "next_step".to_string(),
            json!("STALE PREVIEW NEXT STEP MUST NOT LEAK"),
        );
    }
    if let Some(handoff_summary) = corrupted
        .get_mut("continuity_startup")
        .and_then(|value| value.get_mut("handoff_summary"))
        .and_then(Value::as_object_mut)
    {
        handoff_summary.insert(
            "headline".to_string(),
            json!("STALE PREVIEW HEADLINE MUST NOT LEAK"),
        );
        handoff_summary.insert(
            "next_step".to_string(),
            json!("STALE PREVIEW NEXT STEP MUST NOT LEAK"),
        );
    }
    if let Some(lineage) = corrupted
        .get_mut("working_state_restore")
        .and_then(|value| value.get_mut("state_lineage"))
        .and_then(Value::as_object_mut)
    {
        lineage.remove("authoritative_event_id");
    }
    if let Some(summary_lease) = corrupted
        .get_mut("continuity_startup_summary")
        .and_then(|value| value.get_mut("execctl_active_lease"))
        .and_then(Value::as_object_mut)
    {
        summary_lease.remove("source_event_id");
    }
    if let Some(lease) = corrupted
        .get_mut("chat_start_restore")
        .and_then(|value| value.get_mut("execctl_active_lease"))
        .and_then(Value::as_object_mut)
    {
        lease.remove("source_event_id");
    }
    corrupted
}

fn persist_startup_payload_corruption_for_stale_success_proof(
    repo_root: &Path,
    payload: &Value,
) -> Result<()> {
    continuity::persist_startup_runtime_state_artifact(repo_root, payload)
}

#[derive(Deserialize)]
struct EmbeddedMcpReconnectInstallState {
    client_key: String,
}

fn embedded_mcp_reconnect_client_display_name(client_key: &str) -> &str {
    match client_key {
        "vscode" => "VS Code",
        "cursor" => "Cursor",
        "codex" => "Codex",
        "hermes" => "Hermes",
        "openclaw" => "OpenClaw",
        "claude-code" => "Claude Code",
        "claude-desktop" => "Claude Desktop",
        other => other,
    }
}

fn resolve_embedded_mcp_reconnect_client_key(repo_root: &Path) -> (Option<String>, String) {
    if let Some(value) = std::env::var("AMAI_CLIENT_KEY")
        .ok()
        .map(|value| value.trim().to_ascii_lowercase())
        .filter(|value| !value.is_empty())
    {
        return (Some(value), "env:AMAI_CLIENT_KEY".to_string());
    }
    for (env_key, client_key) in [
        ("CODEX_HOME", "codex"),
        ("CURSOR_TRACE_ID", "cursor"),
        ("HERMES_HOME", "hermes"),
        ("OPENCLAW_CONFIG_PATH", "openclaw"),
        ("VSCODE_IPC_HOOK_CLI", "vscode"),
        ("CLAUDECODE", "claude-code"),
    ] {
        if std::env::var_os(env_key).is_some() {
            return (Some(client_key.to_string()), format!("env:{env_key}"));
        }
    }
    let install_state_path = repo_root.join("state/install_state.json");
    if let Ok(content) = fs::read_to_string(&install_state_path)
        && let Ok(state) = serde_json::from_str::<EmbeddedMcpReconnectInstallState>(&content)
    {
        let client_key = state.client_key.trim().to_ascii_lowercase();
        if !client_key.is_empty() {
            return (
                Some(client_key),
                format!("install_state:{}", install_state_path.display()),
            );
        }
    }
    (None, "unresolved".to_string())
}

fn build_embedded_mcp_reconnect_helper_surface(repo_root: &Path) -> Value {
    let supported_clients = json!([
        "vscode",
        "cursor",
        "codex",
        "hermes",
        "openclaw",
        "claude-code"
    ]);
    let (preferred_client_key, resolution_source) =
        resolve_embedded_mcp_reconnect_client_key(repo_root);
    match preferred_client_key {
        Some(client_key) => json!({
            "preferred_client_key": client_key,
            "preferred_client_display_name": embedded_mcp_reconnect_client_display_name(&client_key),
            "resolution_source": resolution_source,
            "shell_helper_relative_path": EMBEDDED_MCP_RECONNECT_HELPER_SHELL_PATH,
            "shell_helper_command": format!("{EMBEDDED_MCP_RECONNECT_HELPER_SHELL_PATH} --client {client_key}"),
            "shell_helper_argv": [
                EMBEDDED_MCP_RECONNECT_HELPER_SHELL_PATH,
                "--client",
                client_key
            ],
            "bootstrap_command": format!(
                "./scripts/amai_exec.sh {EMBEDDED_MCP_RECONNECT_HELPER_BOOTSTRAP_COMMAND} --client {client_key} --yes"
            ),
            "bootstrap_argv": [
                "./scripts/amai_exec.sh",
                "bootstrap",
                "reconnect",
                "--client",
                client_key,
                "--yes"
            ],
            "peer_session_safety": "orphan_only_cleanup_no_disconnect",
            "scope": "local_client_runtime",
            "supported_clients": supported_clients,
            "note": "Этот reconnect helper не является штатным шагом после auto self-heal stale embedded MCP startup. Он нужен только как диагностический fallback, если transport продолжает падать или повторный MCP startup снова не доходит до self-healed состояния."
        }),
        None => json!({
            "preferred_client_key": Value::Null,
            "preferred_client_display_name": Value::Null,
            "resolution_source": resolution_source,
            "requires_client_choice": true,
            "shell_helper_relative_path": EMBEDDED_MCP_RECONNECT_HELPER_SHELL_PATH,
            "shell_helper_command_template": format!("{EMBEDDED_MCP_RECONNECT_HELPER_SHELL_PATH} --client <client>"),
            "bootstrap_command_template": format!(
                "./scripts/amai_exec.sh {EMBEDDED_MCP_RECONNECT_HELPER_BOOTSTRAP_COMMAND} --client <client> --yes"
            ),
            "peer_session_safety": "orphan_only_cleanup_no_disconnect",
            "scope": "local_client_runtime",
            "supported_clients": supported_clients,
            "note": "Amai не смог честно определить текущий client_key для диагностического reconnect fallback. Это не штатный post-startup шаг; используй helper только если same-session auto self-heal не удержал MCP transport живым."
        }),
    }
}

fn summarize_codes(codes: &[&str]) -> String {
    summarize_with_limit(
        &codes
            .iter()
            .map(|code| (*code).to_string())
            .collect::<Vec<_>>(),
    )
}

fn summarize_namespace_modes(items: &[(&str, &str)]) -> String {
    summarize_with_limit(
        &items
            .iter()
            .map(|(code, mode)| format!("{code}={mode}"))
            .collect::<Vec<_>>(),
    )
}

fn summarize_with_limit(items: &[String]) -> String {
    if items.is_empty() {
        return "none".to_string();
    }
    let preview = items.iter().take(3).cloned().collect::<Vec<_>>();
    if items.len() > preview.len() {
        format!(
            "{} +{} more",
            preview.join(", "),
            items.len() - preview.len()
        )
    } else {
        preview.join(", ")
    }
}

fn summarize_verdict_counts(value: &Value) -> String {
    let Some(object) = value.as_object() else {
        return "none".to_string();
    };
    let parts = object
        .iter()
        .filter_map(|(key, count)| {
            let count = count.as_u64()?;
            Some(format!("{key}={count}"))
        })
        .collect::<Vec<_>>();
    if parts.is_empty() {
        "none".to_string()
    } else {
        parts.join(", ")
    }
}

async fn tool_context_pack(cfg: &AppConfig, args: ContextPackToolArgs) -> Result<Value> {
    compatibility::assert_supported(cfg).await?;
    let mut db = postgres::connect_admin(cfg).await?;
    let context = args.to_context_args();
    let result =
        retrieval::execute_context_pack_capture(cfg, &mut db, &context, args.persist).await?;
    let model_visible_payload = retrieval::model_visible_context_pack_payload(&result.payload);
    let context_summary = context_pack_summary(&result.payload);
    let tool_result_payload =
        context_pack_tool_result_payload(&result.stats, &model_visible_payload, &context_summary);
    Ok(tool_result(
        tool_result_payload.summary,
        tool_result_payload.structured,
    ))
}

fn context_pack_tool_stats_block(stats: &retrieval::ContextPackStats) -> Value {
    let mut block = json!({
        "context_pack_id": stats.context_pack_id,
        "retrieval_counts": {
            "exact_documents": stats.exact_documents,
            "symbol_hits": stats.symbol_hits,
            "lexical_chunks": stats.lexical_chunks,
            "semantic_chunks": stats.semantic_chunks,
        }
    });
    if stats.cache_hit {
        block["cache_hit"] = Value::Bool(true);
    }
    block
}

fn append_working_state_warning_to_compact_summary(summary: String, payload: &Value) -> String {
    let warning = payload["working_state_write_status"]["warning"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    match warning {
        Some(warning) => format!("{summary} :: {warning}"),
        None => summary,
    }
}

fn context_pack_tool_summary(stats: &retrieval::ContextPackStats, payload: &Value) -> String {
    let mut summary = format!(
        "ctx d={} s={} l={} m={}",
        stats.exact_documents, stats.symbol_hits, stats.lexical_chunks, stats.semantic_chunks
    );
    if stats.cache_hit {
        summary.push_str(" c=1");
    }
    append_working_state_warning_to_compact_summary(summary, payload)
}

struct ContextPackToolResultPayload {
    summary: String,
    structured: Value,
}

fn context_pack_tool_result_payload(
    stats: &retrieval::ContextPackStats,
    model_visible_payload: &Value,
    context_summary: &ContextPackSummary,
) -> ContextPackToolResultPayload {
    let summary_block = json!({
        "included_reasons_summary": context_summary.included_reasons_summary.clone(),
        "excluded_reasons_summary": context_summary.excluded_reasons_summary.clone(),
    });
    let stats_block = context_pack_tool_stats_block(stats);
    let structured = json!({
        "context_pack": model_visible_payload.clone(),
        "context_pack_summary": summary_block,
        "stats": stats_block,
    });
    let summary = context_pack_tool_summary(stats, model_visible_payload);
    ContextPackToolResultPayload {
        summary,
        structured,
    }
}

async fn tool_memory_matrix(cfg: &AppConfig, args: MemoryMatrixToolArgs) -> Result<Value> {
    compatibility::assert_supported(cfg).await?;
    let payload = memory_task_matrix::collect_matrix(cfg, &args.to_verify_args()).await?;
    let matrix_summary = memory_matrix_summary(&payload);
    let summary = format!(
        "memory matrix :: matrix={} tasks={}/{} failed={} success_rate={:.3} mean_score={:.3} p95_ms={:.3} gate_failures={} verdicts={} compare={} promotion={} approval={}",
        matrix_summary.matrix,
        matrix_summary.tasks_passed,
        matrix_summary.tasks_total,
        matrix_summary.tasks_failed,
        matrix_summary.success_rate,
        matrix_summary.mean_score,
        matrix_summary.p95_ms,
        matrix_summary.gate_failures_count,
        matrix_summary.compact_verdict_counts,
        matrix_summary.statistics_drift_status,
        matrix_summary.promotion_law_state,
        matrix_summary.measured_approval_state,
    );
    Ok(tool_result(
        summary,
        json!({
            "memory_task_matrix": payload["memory_task_matrix"].clone(),
            "memory_matrix_summary": {
                "matrix": matrix_summary.matrix,
                "display_name": matrix_summary.display_name,
                "tasks_total": matrix_summary.tasks_total,
                "tasks_passed": matrix_summary.tasks_passed,
                "tasks_failed": matrix_summary.tasks_failed,
                "success_rate": matrix_summary.success_rate,
                "mean_score": matrix_summary.mean_score,
                "p95_ms": matrix_summary.p95_ms,
                "gate_failures_count": matrix_summary.gate_failures_count,
                "compact_verdict_counts": matrix_summary.compact_verdict_counts,
                "statistics_drift_status": matrix_summary.statistics_drift_status,
                "promotion_law_state": matrix_summary.promotion_law_state,
                "measured_approval_state": matrix_summary.measured_approval_state,
            }
        }),
    ))
}

async fn tool_observe_snapshot(cfg: &AppConfig) -> Result<Value> {
    compatibility::assert_supported(cfg).await?;
    let snapshot = observe::collect_snapshot_preview(cfg).await?;
    let summary = observe_snapshot_summary(&snapshot);
    Ok(tool_result(
        observe_snapshot_summary_text(&summary),
        json!({
            "snapshot": snapshot,
            "observe_snapshot_summary": observe_snapshot_summary_json(&summary),
        }),
    ))
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ObserveSnapshotSummary {
    pass: u64,
    alert: u64,
    critical: u64,
    unknown: u64,
    continuity_status: Option<String>,
    continuity_verified_probes: u64,
    continuity_total_probes: u64,
    compatibility_profile: Option<String>,
    compatibility_compatible: Option<bool>,
    included_reasons_summary: Option<String>,
    excluded_reasons_summary: Option<String>,
    latest_memory_task_matrix_summary: Option<String>,
    latest_mcp_task_matrix_summary: Option<String>,
    lifecycle_risk_summary: Option<String>,
    lifecycle_policy_review_summary: Option<Value>,
    task_graph_projection_operator_summary: Option<String>,
    project_task_tree_summary: Option<String>,
    project_task_ledger_summary: Option<String>,
    task_graph_projection_validation: Option<Value>,
}

fn observe_snapshot_summary(snapshot: &Value) -> ObserveSnapshotSummary {
    let sla = &snapshot["sla"]["summary"];
    let task_graph_restore = observe_snapshot_preferred_task_graph_restore(snapshot);
    ObserveSnapshotSummary {
        pass: sla["pass"].as_u64().unwrap_or_default(),
        alert: sla["alert"].as_u64().unwrap_or_default(),
        critical: sla["critical"].as_u64().unwrap_or_default(),
        unknown: sla["unknown"].as_u64().unwrap_or_default(),
        continuity_status: snapshot["continuity_correctness_model"]["summary"]["status"]
            .as_str()
            .map(ToOwned::to_owned),
        continuity_verified_probes:
            snapshot["continuity_correctness_model"]["summary"]["verified_probes"]
                .as_u64()
                .unwrap_or_default(),
        continuity_total_probes: snapshot["continuity_correctness_model"]["summary"]["probe_count"]
            .as_u64()
            .unwrap_or_default(),
        compatibility_profile: snapshot["compatibility"]["profile"]
            .as_str()
            .map(ToOwned::to_owned),
        compatibility_compatible: snapshot["compatibility"]["compatible"].as_bool(),
        included_reasons_summary: observe_snapshot_reason_summary(
            snapshot,
            "included_reasons_summary",
            "included",
        ),
        excluded_reasons_summary: observe_snapshot_reason_summary(
            snapshot,
            "excluded_reasons_summary",
            "not_included",
        ),
        latest_memory_task_matrix_summary: observe_snapshot_matrix_summary(
            snapshot,
            "latest_memory_task_matrix",
            "memory_task_matrix",
        ),
        latest_mcp_task_matrix_summary: observe_snapshot_matrix_summary(
            snapshot,
            "latest_mcp_task_matrix",
            "mcp_task_matrix",
        ),
        lifecycle_risk_summary: observe_snapshot_lifecycle_risk_summary(snapshot),
        lifecycle_policy_review_summary: observe_snapshot_lifecycle_policy_review_summary(snapshot),
        task_graph_projection_operator_summary: task_graph_restore
            .and_then(observe_snapshot_task_graph_operator_summary),
        project_task_tree_summary: task_graph_restore
            .filter(|restore| observe_snapshot_task_graph_projection_is_validated(restore))
            .and_then(|restore| {
                observe_snapshot_non_empty_string(restore, "project_task_tree_summary")
            }),
        project_task_ledger_summary: task_graph_restore
            .filter(|restore| observe_snapshot_task_graph_projection_is_validated(restore))
            .and_then(|restore| {
                observe_snapshot_non_empty_string(restore, "project_task_ledger_summary")
            }),
        task_graph_projection_validation: task_graph_restore.and_then(|restore| {
            restore["task_graph_projection_validation"]
                .is_object()
                .then(|| restore["task_graph_projection_validation"].clone())
        }),
    }
}

fn observe_snapshot_summary_text(summary: &ObserveSnapshotSummary) -> String {
    let mut text = format!(
        "observe snapshot :: pass={} alert={} critical={} unknown={}",
        summary.pass, summary.alert, summary.critical, summary.unknown,
    );
    if let Some(profile) = &summary.compatibility_profile {
        let state = if summary.compatibility_compatible == Some(true) {
            "ok"
        } else {
            "drift"
        };
        text.push_str(&format!(" compatibility={profile}:{state}"));
    }
    if let Some(status) = &summary.continuity_status {
        text.push_str(&format!(
            " continuity={}/{}:{}",
            summary.continuity_verified_probes, summary.continuity_total_probes, status
        ));
    }
    if let Some(value) = &summary.included_reasons_summary {
        text.push_str(&format!(" included={value}"));
    }
    if let Some(value) = &summary.excluded_reasons_summary {
        text.push_str(&format!(" excluded={value}"));
    }
    if let Some(value) = &summary.task_graph_projection_operator_summary {
        text.push_str(&format!(" task_graph={value}"));
    }
    if let Some(value) = &summary.latest_memory_task_matrix_summary {
        text.push_str(&format!(" memory_matrix={value}"));
    }
    if let Some(value) = &summary.latest_mcp_task_matrix_summary {
        text.push_str(&format!(" mcp_matrix={value}"));
    }
    if let Some(value) = &summary.lifecycle_risk_summary {
        text.push_str(&format!(" lifecycle_risk={value}"));
    }
    text
}

fn observe_snapshot_summary_json(summary: &ObserveSnapshotSummary) -> Value {
    json!({
        "continuity_status": summary.continuity_status,
        "continuity_verified_probes": summary.continuity_verified_probes,
        "continuity_total_probes": summary.continuity_total_probes,
        "compatibility_profile": summary.compatibility_profile,
        "compatibility_compatible": summary.compatibility_compatible,
        "included_reasons_summary": summary.included_reasons_summary,
        "excluded_reasons_summary": summary.excluded_reasons_summary,
        "task_graph_projection_operator_summary": summary.task_graph_projection_operator_summary,
        "project_task_tree_summary": summary.project_task_tree_summary,
        "project_task_ledger_summary": summary.project_task_ledger_summary,
        "task_graph_projection_validation": summary.task_graph_projection_validation,
        "latest_memory_task_matrix_summary": summary.latest_memory_task_matrix_summary,
        "latest_mcp_task_matrix_summary": summary.latest_mcp_task_matrix_summary,
        "lifecycle_risk_summary": summary.lifecycle_risk_summary,
        "lifecycle_policy_review_summary": summary.lifecycle_policy_review_summary,
    })
}

fn observe_snapshot_preferred_task_graph_restore(snapshot: &Value) -> Option<&Value> {
    let repo_restore = &snapshot["latest_repo_working_state_restore"]["working_state_restore"];
    repo_restore.is_object().then_some(repo_restore)
}

fn observe_snapshot_preferred_reason_restore(snapshot: &Value) -> Option<&Value> {
    let repo_restore = &snapshot["latest_repo_working_state_restore"]["working_state_restore"];
    if repo_restore.is_object() {
        return Some(repo_restore);
    }
    let global_restore = &snapshot["latest_working_state_restore"]["working_state_restore"];
    global_restore.is_object().then_some(global_restore)
}

fn observe_snapshot_reason_summary_from_restore(
    restore: &Value,
    summary_key: &str,
    trace_key: &str,
) -> Option<String> {
    if !restore.is_object() {
        return None;
    }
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
            let strategy = item["strategy"].as_str().unwrap_or("unknown");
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

fn observe_snapshot_non_empty_string(root: &Value, field: &str) -> Option<String> {
    root[field]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
}

fn observe_snapshot_humanize_identifier(value: &str) -> String {
    value
        .split(['_', '-', '/', ':'])
        .filter(|part| !part.trim().is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => {
                    let head = first.to_uppercase().collect::<String>();
                    let tail = chars.as_str().to_lowercase();
                    format!("{head}{tail}")
                }
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn observe_snapshot_task_graph_projection_status(restore: &Value) -> Option<&str> {
    restore["task_graph_projection_validation"]["status"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

fn observe_snapshot_task_graph_projection_is_validated(restore: &Value) -> bool {
    let validation = &restore["task_graph_projection_validation"];
    validation["status"].as_str() == Some("valid")
        && validation["validation_state"].as_str() == Some("valid")
        && validation["projection_source"].as_str() == Some("graph_first_sql_validated")
        && validation["truth_claim"].as_bool() == Some(false)
}

fn observe_snapshot_task_graph_excluded_legacy_suffix(validation: &Value) -> Option<String> {
    let excluded_total = validation["projection_excluded_sql_nodes_count"]
        .as_u64()
        .unwrap_or(0);
    if excluded_total == 0 {
        return None;
    }
    let deprecated_total = validation["deprecated_sql_nodes_count"]
        .as_u64()
        .unwrap_or(0);
    let quarantined_total = validation["quarantined_sql_nodes_count"]
        .as_u64()
        .unwrap_or(0);
    let detail = match (deprecated_total, quarantined_total) {
        (deprecated, 0) if deprecated == excluded_total => format!("{excluded_total} deprecated"),
        (0, quarantined) if quarantined == excluded_total => {
            format!("{excluded_total} quarantined")
        }
        (deprecated, quarantined) if deprecated > 0 && quarantined > 0 => {
            format!("{excluded_total}: {deprecated} deprecated, {quarantined} quarantined")
        }
        _ => excluded_total.to_string(),
    };
    Some(format!("excluded_legacy({detail})"))
}

fn observe_snapshot_task_graph_operator_summary(restore: &Value) -> Option<String> {
    let validation = &restore["task_graph_projection_validation"];
    if !validation.is_object() {
        return None;
    }
    let status = observe_snapshot_task_graph_projection_status(restore)?;
    if observe_snapshot_task_graph_projection_is_validated(restore) {
        if let Some(excluded_legacy) =
            observe_snapshot_task_graph_excluded_legacy_suffix(validation)
        {
            return Some(format!(
                "validated graph-first projection • {excluded_legacy}"
            ));
        }
        if validation["warnings"]["projection_preview_limited"].as_bool() == Some(true) {
            return Some("validated graph-first projection • compact preview limited".to_string());
        }
        return Some("validated graph-first projection".to_string());
    }
    let reason = validation["reason"]
        .as_str()
        .map(observe_snapshot_humanize_identifier)
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "причина не surfaced".to_string());
    Some(format!("{status} • {reason}"))
}

fn observe_snapshot_lifecycle_risk_summary(snapshot: &Value) -> Option<String> {
    let risk = &snapshot["governance_surface"]["lifecycle_risk_summary"];
    if risk["status"].as_str() != Some("advisory") {
        return None;
    }
    let mut summary = format!(
        "scope={}/{} next={} pending_review_7d={} archive_30d={} prune_30d={}",
        risk["project_code"].as_str().unwrap_or("unknown"),
        risk["namespace_code"].as_str().unwrap_or("unknown"),
        risk["top_expected_next_state"]
            .as_str()
            .unwrap_or("unknown"),
        risk["max_pending_review_risk_7d"]
            .as_f64()
            .map(|v| format!("{:.2}%", v * 100.0))
            .unwrap_or_else(|| "n/d".to_string()),
        risk["max_archive_risk_30d"]
            .as_f64()
            .map(|v| format!("{:.2}%", v * 100.0))
            .unwrap_or_else(|| "n/d".to_string()),
        risk["max_prune_risk_30d"]
            .as_f64()
            .map(|v| format!("{:.2}%", v * 100.0))
            .unwrap_or_else(|| "n/d".to_string()),
    );
    let policy_review = &risk["lifecycle_policy_review_summary"];
    if policy_review["status"].as_str() == Some("advisory") {
        summary.push_str(&format!(
            " review_packet={} approval={} measured={}",
            policy_review["review_packet_state"]
                .as_str()
                .unwrap_or("unknown"),
            policy_review["approval_state"]
                .as_str()
                .unwrap_or("unknown"),
            policy_review["measured_improvement_state"]
                .as_str()
                .unwrap_or("unknown"),
        ));
    }
    Some(summary)
}

fn observe_snapshot_lifecycle_policy_review_summary(snapshot: &Value) -> Option<Value> {
    let risk = &snapshot["governance_surface"]["lifecycle_risk_summary"];
    if risk["status"].as_str() != Some("advisory") {
        return None;
    }
    let policy_review = &risk["lifecycle_policy_review_summary"];
    if policy_review["status"].as_str() != Some("advisory") {
        return None;
    }
    Some(policy_review.clone())
}

fn observe_snapshot_matrix_summary(
    snapshot: &Value,
    snapshot_key: &str,
    payload_key: &str,
) -> Option<String> {
    let root = &snapshot[snapshot_key][payload_key];
    if !root.is_object() {
        return None;
    }
    let compare = root["statistics"]["drift_summary"]["status"]
        .as_str()
        .unwrap_or("unknown");
    let promotion = policy_state_or_missing(root.get("promotion_law"));
    let approval = policy_state_or_missing(root.get("measured_approval"));
    Some(format!(
        "compare={compare} promotion={promotion} approval={approval}"
    ))
}

fn policy_state_or_missing(value: Option<&Value>) -> String {
    value
        .and_then(|value| value["state"].as_str())
        .filter(|value| !value.is_empty())
        .unwrap_or("state_missing")
        .to_string()
}

fn observe_snapshot_reason_summary(
    snapshot: &Value,
    summary_key: &str,
    trace_key: &str,
) -> Option<String> {
    let restore = observe_snapshot_preferred_reason_restore(snapshot)?;
    observe_snapshot_reason_summary_from_restore(restore, summary_key, trace_key)
}

#[derive(Debug, Clone, PartialEq)]
struct MemoryMatrixSummary {
    matrix: String,
    display_name: String,
    tasks_total: u64,
    tasks_passed: u64,
    tasks_failed: u64,
    success_rate: f64,
    mean_score: f64,
    p95_ms: f64,
    gate_failures_count: u64,
    compact_verdict_counts: String,
    statistics_drift_status: String,
    promotion_law_state: String,
    measured_approval_state: String,
}

#[derive(Debug, Clone, PartialEq)]
struct BenchmarkCoverageSummary {
    source_display_name: String,
    total_benchmarks: u64,
    materialized: u64,
    partial: u64,
    mapped: u64,
    next_priority: u64,
    future: u64,
    next_priorities_summary: String,
}

fn benchmark_coverage_summary(payload: &Value) -> BenchmarkCoverageSummary {
    let counts = &payload["coverage_counts"];
    let next_priorities = payload["families"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|family| family["next_priorities"].as_array().into_iter().flatten())
        .filter_map(|item| item.as_str().map(ToOwned::to_owned))
        .collect::<Vec<_>>();
    BenchmarkCoverageSummary {
        source_display_name: payload["source"]["display_name"]
            .as_str()
            .unwrap_or("")
            .to_string(),
        total_benchmarks: counts["total"].as_u64().unwrap_or_default(),
        materialized: counts["materialized"].as_u64().unwrap_or_default(),
        partial: counts["partial"].as_u64().unwrap_or_default(),
        mapped: counts["mapped"].as_u64().unwrap_or_default(),
        next_priority: counts["next_priority"].as_u64().unwrap_or_default(),
        future: counts["future"].as_u64().unwrap_or_default(),
        next_priorities_summary: summarize_with_limit(&next_priorities),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ContinuityStartupSummary {
    project_code: String,
    namespace_code: String,
    headline: String,
    next_step: String,
    restore_confidence: String,
    thread_count: u64,
    prompt_text_present: bool,
    execctl_resume_state: String,
    pending_return_summary: Option<String>,
    execctl_resume_contract_summary: Option<String>,
    execctl_resume_obligation: Value,
    startup_execution_gate: Value,
    startup_next_action: Value,
    startup_next_action_summary: Option<String>,
    execctl_active_lease: Value,
    execctl_active_lease_summary: Option<String>,
    required_return_task: Value,
    required_task_set: Value,
    required_task_set_summary: Option<String>,
    included_reasons_summary: Option<String>,
    excluded_reasons_summary: Option<String>,
}

fn public_startup_prompt_text_present(payload: &Value) -> bool {
    continuity::compact_start_restore_for_startup_output(&payload["chat_start_restore"])
        ["prompt_text"]
        .as_str()
        .is_some_and(|value| !value.trim().is_empty())
}

fn startup_execution_gate_for_public_payload(payload: &Value) -> Value {
    let source = if payload["startup_execution_gate"].is_object() {
        payload["startup_execution_gate"].clone()
    } else {
        fallback_startup_execution_gate(payload)
    };
    let mut gate = public_startup_execution_gate(&source);
    if let Some(object) = gate.as_object_mut() {
        object.insert(
            "must_read_prompt_text_before_reply".to_string(),
            Value::Bool(public_startup_prompt_text_present(payload)),
        );
    }
    gate
}

fn fallback_startup_execution_gate(payload: &Value) -> Value {
    let contract = project_chat_startup_contract();
    let resume_enforcement = &contract["resume_enforcement"];
    let action_kind = payload["chat_start_restore"]["startup_next_action"]["action_kind"]
        .as_str()
        .unwrap_or("continue_active_workline");
    let blocking = payload["chat_start_restore"]["startup_next_action"]["blocking"]
        .as_bool()
        .unwrap_or(false);
    let lease_owner_state =
        payload["chat_start_restore"]["execctl_active_lease"]["lease_owner_state"].as_str();
    let required_action_kind = resume_enforcement["required_action_kind_when_resume_required"]
        .as_str()
        .unwrap_or("resume_required_return_task");
    let required_task_set_count = payload["chat_start_restore"]["required_task_set"]
        .as_array()
        .map(|items| items.len());
    let must_follow = true;

    json!({
        "gate_version": "startup-execution-gate-v1",
        "action_kind": action_kind,
        "blocking": blocking,
        "resume_state": payload["chat_start_restore"]["execctl_resume_state"]
            .as_str()
            .unwrap_or("clear"),
        "required_return_task_present": payload["chat_start_restore"]["required_return_task"].is_object(),
        "required_return_task_headline": payload["chat_start_restore"]["required_return_task"]["headline"]
            .as_str(),
        "required_return_task_next_step": payload["chat_start_restore"]["required_return_task"]["next_step"]
            .as_str(),
        "required_task_set_count": required_task_set_count,
        "required_task_set_present": required_task_set_count.map(|count| count > 0),
        "must_preserve_required_task_set": required_task_set_count.map(|count| count > 0),
        "lease_owner_state": lease_owner_state,
        "must_follow_startup_next_action": must_follow,
        "unrelated_work_allowed": !must_follow,
        "must_read_prompt_text_before_reply": public_startup_prompt_text_present(payload),
        "required_action_kind_when_resume_required": required_action_kind,
        "no_silent_drop": resume_enforcement["no_silent_drop"]
            .as_bool()
            .unwrap_or(false),
    })
}

fn normalize_execctl_resume_state_text(value: Option<&str>) -> String {
    match value {
        Some("pending_return_queue_present") => "return_required".to_string(),
        Some(value) if !value.trim().is_empty() => value.to_string(),
        _ => "clear".to_string(),
    }
}

fn startup_summary_string_array(value: &Value) -> Value {
    let Some(items) = value.as_array() else {
        return Value::Null;
    };
    if items.iter().any(|item| item.as_str().is_none()) {
        return Value::Null;
    }
    Value::Array(
        items
            .iter()
            .filter_map(Value::as_str)
            .map(|item| Value::String(item.to_string()))
            .collect(),
    )
}

fn copy_startup_summary_strings(
    source: &Value,
    target: &mut serde_json::Map<String, Value>,
    fields: &[&str],
) {
    for field in fields {
        if let Some(value) = source.get(*field).and_then(Value::as_str) {
            target.insert((*field).to_string(), Value::String(value.to_string()));
        }
    }
}

fn copy_startup_summary_bools(
    source: &Value,
    target: &mut serde_json::Map<String, Value>,
    fields: &[&str],
) {
    for field in fields {
        if let Some(value) = source.get(*field).and_then(Value::as_bool) {
            target.insert((*field).to_string(), Value::Bool(value));
        }
    }
}

fn copy_startup_summary_u64s(
    source: &Value,
    target: &mut serde_json::Map<String, Value>,
    fields: &[&str],
) {
    for field in fields {
        if let Some(value) = source.get(*field).and_then(Value::as_u64) {
            target.insert((*field).to_string(), json!(value));
        }
    }
}

fn public_startup_execctl_resume_obligation(value: &Value) -> Value {
    let mut compact = serde_json::Map::new();
    copy_startup_summary_strings(
        value,
        &mut compact,
        &[
            "resume_state",
            "active_task_headline",
            "required_return_headline",
            "required_return_next_step",
            "required_task_set_summary",
        ],
    );
    copy_startup_summary_bools(value, &mut compact, &["no_silent_drop"]);
    copy_startup_summary_u64s(
        value,
        &mut compact,
        &["pending_return_count", "required_task_set_count"],
    );
    if value.get("required_task_set").is_some() {
        compact.insert(
            "required_task_set".to_string(),
            startup_summary_string_array(&value["required_task_set"]),
        );
    }
    Value::Object(compact)
}

fn public_startup_execution_gate(value: &Value) -> Value {
    let mut compact = serde_json::Map::new();
    copy_startup_summary_strings(
        value,
        &mut compact,
        &[
            "gate_version",
            "action_kind",
            "resume_state",
            "required_return_task_headline",
            "required_return_task_next_step",
            "lease_owner_state",
            "required_action_kind_when_resume_required",
        ],
    );
    copy_startup_summary_bools(
        value,
        &mut compact,
        &[
            "blocking",
            "required_return_task_present",
            "required_task_set_present",
            "must_preserve_required_task_set",
            "must_follow_startup_next_action",
            "unrelated_work_allowed",
            "must_read_prompt_text_before_reply",
            "no_silent_drop",
        ],
    );
    copy_startup_summary_u64s(value, &mut compact, &["required_task_set_count"]);
    Value::Object(compact)
}

fn public_startup_next_action(value: &Value) -> Value {
    let mut compact = serde_json::Map::new();
    copy_startup_summary_strings(
        value,
        &mut compact,
        &[
            "action_version",
            "action_kind",
            "reason",
            "resume_state",
            "headline",
            "next_step",
            "required_task_set_summary",
        ],
    );
    copy_startup_summary_bools(
        value,
        &mut compact,
        &["blocking", "no_silent_drop", "preserves_return_obligation"],
    );
    if value.get("required_task_set").is_some() {
        compact.insert(
            "required_task_set".to_string(),
            startup_summary_string_array(&value["required_task_set"]),
        );
    }
    Value::Object(compact)
}

fn public_startup_active_lease(value: &Value) -> Value {
    let mut compact = serde_json::Map::new();
    copy_startup_summary_strings(
        value,
        &mut compact,
        &[
            "lease_version",
            "lease_owner_state",
            "lease_owner_state_scope",
            "lease_thread_binding_state",
            "lease_state",
            "source_kind",
            "headline",
            "next_step",
            "storage_lane",
        ],
    );
    Value::Object(compact)
}

fn public_startup_required_return_task(value: &Value) -> Value {
    let mut compact = serde_json::Map::new();
    copy_startup_summary_strings(
        value,
        &mut compact,
        &[
            "headline",
            "next_step",
            "resume_state",
            "task_role",
            "task_state",
        ],
    );
    Value::Object(compact)
}

fn continuity_startup_summary(payload: &Value) -> ContinuityStartupSummary {
    let required_task_set =
        startup_summary_string_array(&payload["chat_start_restore"]["required_task_set"]);
    let required_task_set_summary = payload["chat_start_restore"]["required_task_set_summary"]
        .as_str()
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned);
    let execctl_resume_state = normalize_execctl_resume_state_text(
        payload["chat_start_restore"]["execctl_resume_obligation"]["resume_state"]
            .as_str()
            .or_else(|| payload["chat_start_restore"]["execctl_resume_state"].as_str()),
    );
    let execctl_resume_obligation =
        if payload["chat_start_restore"]["execctl_resume_obligation"].is_object() {
            let mut obligation = payload["chat_start_restore"]["execctl_resume_obligation"].clone();
            if let Some(object) = obligation.as_object_mut() {
                object.insert(
                    "resume_state".to_string(),
                    Value::String(execctl_resume_state.clone()),
                );
            }
            obligation
        } else {
            json!({
                "resume_state": execctl_resume_state.clone(),
                "no_silent_drop": true,
                "pending_return_count": 0,
                "active_task_headline": Value::Null,
                "required_return_headline": Value::Null,
                "required_return_next_step": Value::Null,
                "required_task_set_count": required_task_set.as_array().map(|items| items.len()),
                "required_task_set": required_task_set.clone(),
                "required_task_set_summary": required_task_set_summary,
            })
        };
    ContinuityStartupSummary {
        project_code: payload["continuity_startup"]["project"]["code"]
            .as_str()
            .unwrap_or("")
            .to_string(),
        namespace_code: payload["continuity_startup"]["namespace"]["code"]
            .as_str()
            .unwrap_or("")
            .to_string(),
        headline: payload["chat_start_restore"]["headline"]
            .as_str()
            .unwrap_or("")
            .to_string(),
        next_step: payload["chat_start_restore"]["next_step"]
            .as_str()
            .unwrap_or("")
            .to_string(),
        restore_confidence: payload["chat_start_restore"]["restore_confidence"]
            .as_str()
            .unwrap_or("preliminary")
            .to_string(),
        thread_count: payload["chat_start_restore"]["thread_count"]
            .as_u64()
            .unwrap_or_default(),
        prompt_text_present: public_startup_prompt_text_present(payload),
        execctl_resume_state,
        pending_return_summary: payload["chat_start_restore"]["pending_return_summary"]
            .as_str()
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned),
        execctl_resume_contract_summary:
            payload["chat_start_restore"]["execctl_resume_contract_summary"]
                .as_str()
                .filter(|value| !value.is_empty())
                .map(ToOwned::to_owned),
        execctl_resume_obligation: public_startup_execctl_resume_obligation(
            &execctl_resume_obligation,
        ),
        startup_execution_gate: startup_execution_gate_for_public_payload(payload),
        startup_next_action: public_startup_next_action(
            &if payload["chat_start_restore"]["startup_next_action"].is_object() {
                payload["chat_start_restore"]["startup_next_action"].clone()
            } else {
                json!({
                    "action_version": "startup-next-action-v1",
                    "action_kind": "continue_active_workline",
                    "blocking": false,
                    "reason": "active_workline_restored",
                    "resume_state": payload["chat_start_restore"]["execctl_resume_state"]
                        .as_str()
                        .unwrap_or("clear"),
                    "no_silent_drop": true,
                    "headline": payload["chat_start_restore"]["headline"].as_str().unwrap_or(""),
                    "next_step": payload["chat_start_restore"]["next_step"].as_str().unwrap_or(""),
                    "required_task_set": required_task_set.clone(),
                    "required_task_set_summary": required_task_set_summary,
                })
            },
        ),
        startup_next_action_summary: payload["chat_start_restore"]["startup_next_action_summary"]
            .as_str()
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned),
        execctl_active_lease: if payload["chat_start_restore"]["execctl_active_lease"].is_object() {
            public_startup_active_lease(&payload["chat_start_restore"]["execctl_active_lease"])
        } else {
            Value::Null
        },
        execctl_active_lease_summary: payload["chat_start_restore"]["execctl_active_lease_summary"]
            .as_str()
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned),
        required_return_task: if payload["chat_start_restore"]["required_return_task"].is_object() {
            public_startup_required_return_task(
                &payload["chat_start_restore"]["required_return_task"],
            )
        } else {
            Value::Null
        },
        required_task_set,
        required_task_set_summary,
        included_reasons_summary: payload["chat_start_restore"]["included_reasons_summary"]
            .as_str()
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned),
        excluded_reasons_summary: payload["chat_start_restore"]["excluded_reasons_summary"]
            .as_str()
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned),
    }
}

pub(crate) fn continuity_startup_summary_json(payload: &Value) -> Value {
    let summary = continuity_startup_summary(payload);
    json!({
        "project_code": summary.project_code,
        "namespace_code": summary.namespace_code,
        "headline": summary.headline,
        "next_step": summary.next_step,
        "restore_confidence": summary.restore_confidence,
        "thread_count": summary.thread_count,
        "prompt_text_present": summary.prompt_text_present,
        "execctl_resume_state": summary.execctl_resume_state,
        "pending_return_summary": summary.pending_return_summary,
        "execctl_resume_contract_summary": summary.execctl_resume_contract_summary,
        "execctl_resume_obligation": summary.execctl_resume_obligation,
        "startup_execution_gate": summary.startup_execution_gate,
        "startup_next_action": summary.startup_next_action,
        "startup_next_action_summary": summary.startup_next_action_summary,
        "execctl_active_lease": summary.execctl_active_lease,
        "execctl_active_lease_summary": summary.execctl_active_lease_summary,
        "required_return_task": summary.required_return_task,
        "required_task_set": summary.required_task_set,
        "required_task_set_summary": summary.required_task_set_summary,
        "included_reasons_summary": summary.included_reasons_summary,
        "excluded_reasons_summary": summary.excluded_reasons_summary,
    })
}

pub(crate) fn continuity_startup_runtime_summary_json(payload: &Value) -> Value {
    let mut summary = continuity_startup_summary_json(payload);
    let refs_count = payload["chat_start_restore"]["required_task_refs"]
        .as_array()
        .map(|refs| refs.len());
    let integrity = &payload["chat_start_restore"]["required_task_refs_integrity"];
    let runtime_refs_summary = json!({
        "count": refs_count,
        "integrity_status": integrity["status"].as_str(),
        "graph_validation_status": integrity["graph_validation"]["status"].as_str(),
    });
    if let Some(object) = summary.as_object_mut() {
        object.insert(
            "required_task_refs_summary".to_string(),
            runtime_refs_summary,
        );
        if let Some(source_event_id) =
            payload["chat_start_restore"]["execctl_active_lease"]["source_event_id"]
                .as_str()
                .filter(|value| !value.trim().is_empty())
        {
            if let Some(lease) = object
                .get_mut("execctl_active_lease")
                .and_then(Value::as_object_mut)
            {
                lease.insert("source_event_id".to_string(), json!(source_event_id));
            }
        }
        // Preserve legacy schema-presence keys as null, not graph content.
        object.insert("project_task_tree".to_string(), Value::Null);
        object.insert("project_task_tree_summary".to_string(), Value::Null);
        object.insert("project_task_ledger".to_string(), Value::Null);
        object.insert("project_task_ledger_summary".to_string(), Value::Null);
    }
    summary
}

fn memory_matrix_summary(payload: &Value) -> MemoryMatrixSummary {
    let matrix = &payload["memory_task_matrix"];
    MemoryMatrixSummary {
        matrix: matrix["matrix"].as_str().unwrap_or("").to_string(),
        display_name: matrix["display_name"].as_str().unwrap_or("").to_string(),
        tasks_total: matrix["tasks_total"].as_u64().unwrap_or_default(),
        tasks_passed: matrix["tasks_passed"].as_u64().unwrap_or_default(),
        tasks_failed: matrix["tasks_failed"].as_u64().unwrap_or_default(),
        success_rate: matrix["success_rate"].as_f64().unwrap_or_default(),
        mean_score: matrix["mean_score"].as_f64().unwrap_or_default(),
        p95_ms: matrix["p95_ms"].as_f64().unwrap_or_default(),
        gate_failures_count: matrix["gate_failures"]
            .as_array()
            .map_or(0, |items| items.len() as u64),
        compact_verdict_counts: summarize_verdict_counts(
            &matrix["canonical_eval"]["verdict_counts"],
        ),
        statistics_drift_status: matrix["statistics"]["drift_summary"]["status"]
            .as_str()
            .unwrap_or("unknown")
            .to_string(),
        promotion_law_state: policy_state_or_missing(matrix.get("promotion_law")).to_string(),
        measured_approval_state: policy_state_or_missing(matrix.get("measured_approval"))
            .to_string(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ContextPackSummary {
    included_reasons_summary: Option<String>,
    excluded_reasons_summary: Option<String>,
}

fn context_pack_summary(payload: &Value) -> ContextPackSummary {
    ContextPackSummary {
        included_reasons_summary: decision_trace_summary(&payload["decision_trace"], "included"),
        excluded_reasons_summary: decision_trace_summary(
            &payload["decision_trace"],
            "not_included",
        ),
    }
}

fn context_pack_contains_primary_project(context_pack: &Value, project_code: &str) -> bool {
    context_pack["context_pack"]["visible_projects"]
        .as_array()
        .map(|items| {
            items
                .iter()
                .any(|item| item["project_code"].as_str() == Some(project_code))
        })
        .unwrap_or_else(|| {
            context_pack["context_pack"]["project"]["code"].as_str() == Some(project_code)
        })
}

fn verify_mcp_scope_requires_memory_matrix(scope: VerifyMcpScope) -> bool {
    matches!(scope, VerifyMcpScope::Full)
}

fn verify_mcp_scope_requires_warm_cache(scope: VerifyMcpScope) -> bool {
    matches!(scope, VerifyMcpScope::Full)
}

fn verify_mcp_scope_label(scope: VerifyMcpScope) -> &'static str {
    match scope {
        VerifyMcpScope::Full => "full",
        VerifyMcpScope::TokenLedger => "token-ledger",
    }
}

fn snapshot_has_only_ignored_critical_metrics(checks: &Value, ignored_metrics: &[&str]) -> bool {
    let checks = match checks.as_array() {
        Some(items) => items,
        None => return false,
    };
    let mut saw_critical = false;
    for check in checks {
        if check["status"].as_str() != Some("critical") {
            continue;
        }
        saw_critical = true;
        let metric = check["metric"].as_str().unwrap_or_default();
        if !ignored_metrics.contains(&metric) {
            return false;
        }
    }
    saw_critical
}

fn decision_trace_summary(trace: &Value, key: &str) -> Option<String> {
    let items = trace[key].as_array()?;
    let parts = items
        .iter()
        .take(3)
        .filter_map(|item| {
            let reason = item["reason"].as_str()?.trim();
            if reason.is_empty() {
                return None;
            }
            let strategy = item["strategy"].as_str().unwrap_or("unknown");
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

async fn tool_warm_cache(cfg: &AppConfig, args: WarmCacheToolArgs) -> Result<Value> {
    compatibility::assert_supported(cfg).await?;
    let mut db = postgres::connect_admin(cfg).await?;
    let mut warmed = Vec::with_capacity(args.projects.len());
    for project in &args.projects {
        let context = ContextPackArgs {
            project: project.clone(),
            namespace: args.namespace.clone(),
            query: args.query.clone(),
            retrieval_mode: args.retrieval_mode.clone(),
            disable_cache: false,
            limit_documents: args.limit_documents,
            limit_symbols: args.limit_symbols,
            limit_chunks: args.limit_chunks,
            limit_semantic_chunks: args.limit_semantic_chunks,
            at_epoch_ms: None,
            token_source_kind: "proof_warmup_context_pack".to_string(),
            client_prompt_tokens: None,
            assistant_generation_tokens: None,
            tool_overhead_tokens: None,
            continuity_restore_tokens: None,
        };
        let stats = retrieval::execute_context_pack(cfg, &mut db, &context, true).await?;
        warmed.push(json!({
            "project": project,
            "namespace": context.namespace,
            "query": context.query,
            "cache_hit": stats.cache_hit,
            "exact_documents": stats.exact_documents,
            "symbol_hits": stats.symbol_hits,
            "lexical_chunks": stats.lexical_chunks,
            "semantic_chunks": stats.semantic_chunks,
            "scope_signature": stats.scope_signature,
        }));
    }
    let warm_summary = warm_cache_summary(&warmed, &args.projects);
    let structured = json!({
        "warmup_cache": {
            "projects": args.projects,
            "namespace": args.namespace,
            "query": args.query,
            "retrieval_mode": args.retrieval_mode,
            "warmed": warmed,
        },
        "warm_cache_summary": {
            "project_count": warm_summary.project_count,
            "compact_projects": warm_summary.compact_projects,
            "cache_hits": warm_summary.cache_hits,
            "exact_documents": warm_summary.exact_documents,
            "symbol_hits": warm_summary.symbol_hits,
            "lexical_chunks": warm_summary.lexical_chunks,
            "semantic_chunks": warm_summary.semantic_chunks,
        },
    });
    Ok(tool_result(
        format!(
            "warmup finished for {} project(s) [{}] cache_hits={}/{} exact={} symbol={} lexical={} semantic={}",
            warm_summary.project_count,
            warm_summary.compact_projects,
            warm_summary.cache_hits,
            warm_summary.project_count,
            warm_summary.exact_documents,
            warm_summary.symbol_hits,
            warm_summary.lexical_chunks,
            warm_summary.semantic_chunks,
        ),
        structured,
    ))
}

/// Compact token-bounded view of a skill card for agent consumption.
fn skill_card_summary_json(card: &postgres::SkillCardRecord) -> Value {
    let truncate = |s: &str, max: usize| -> String {
        if s.chars().count() <= max {
            s.to_string()
        } else {
            let mut out: String = s.chars().take(max).collect();
            out.push('…');
            out
        }
    };
    let strings = |value: &Value, max: usize| -> Vec<String> {
        value
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(|s| truncate(s, max))
            .collect()
    };
    json!({
        "skill_card_id": card.skill_card_id,
        "skill_id": card.skill_id,
        "skill_version": card.skill_version,
        "skill_title": card.skill_title,
        "skill_goal": truncate(&card.skill_goal, 300),
        "skill_trigger_conditions": strings(&card.skill_trigger_conditions, 200),
        "skill_preconditions": strings(&card.skill_preconditions, 200),
        "skill_execution_steps": strings(&card.skill_execution_steps, 300),
        "skill_stop_conditions": strings(&card.skill_stop_conditions, 200),
        "skill_forbidden_when": strings(&card.skill_forbidden_when, 200),
        "skill_expected_outcome": card.skill_expected_outcome.as_ref().map(|s| truncate(s, 300)),
        "skill_trust_state": card.skill_trust_state,
        "skill_success_count": card.skill_success_count,
        "skill_failure_count": card.skill_failure_count,
        "skill_reuse_count": card.skill_reuse_count,
        "skill_runtime_constraints": card.skill_runtime_constraints,
        "skill_model_constraints": card.skill_model_constraints,
        "skill_tool_constraints": card.skill_tool_constraints,
        "skill_context_constraints": card.skill_context_constraints,
    })
}

async fn tool_skill_search(cfg: &AppConfig, args: SkillSearchToolArgs) -> Result<Value> {
    let db = postgres::connect_admin(cfg).await?;
    // Fail-closed scope check: project/namespace must exist before any retrieval.
    let project = postgres::get_project_by_code(&db, &args.project).await?;
    postgres::get_namespace_by_code(&db, project.project_id, &args.namespace).await?;
    let include_shadow = args.include_shadow.unwrap_or(false);
    let execution_cards = postgres::build_skill_execution_cards(
        &db,
        &args.project,
        &args.namespace,
        args.context.as_deref(),
        args.runtime.as_deref(),
        args.model.as_deref(),
        args.tool.as_deref(),
        true,
        include_shadow,
        false,
        args.query.as_deref(),
        Some(cfg),
    )
    .await?;
    let execution_cards = execution_cards.as_array().cloned().unwrap_or_default();
    let all_skill_cards = postgres::list_skill_cards(
        &db,
        Some(args.project.as_str()),
        Some(args.namespace.as_str()),
        None,
    )
    .await?;

    let principal_code = postgres::configured_memory_principal_code()?;
    postgres::ensure_mcp_memory_principal(&db, &principal_code).await?;
    let acl_project = postgres::get_project_by_code(&db, &args.project).await?;
    let acl_namespace =
        postgres::get_namespace_by_code(&db, acl_project.project_id, &args.namespace).await?;
    let mut cards = Vec::new();
    for card in all_skill_cards {
        if postgres::skill_card_read_allowed(
            &db,
            &principal_code,
            acl_project.project_id,
            acl_namespace.namespace_id,
            card.skill_card_id,
        )
        .await?
        {
            cards.push(card);
        }
    }

    let mut results = Vec::new();
    for ranked in execution_cards.iter().take(5) {
        let Some(id_text) = ranked["skill_card_id"].as_str() else {
            continue;
        };
        let Ok(id) = Uuid::parse_str(id_text) else {
            continue;
        };
        let Some(card) = cards.iter().find(|card| card.skill_card_id == id) else {
            continue;
        };
        let mut compact = skill_card_summary_json(card);
        compact["semantic_similarity"] = ranked["semantic_similarity"].clone();
        compact["ranking_basis"] = ranked["ranking_basis"].clone();
        compact["rank"] = json!(results.len() + 1);
        results.push(compact);
    }
    let ranking_basis = results
        .first()
        .and_then(|item| item["ranking_basis"].as_str())
        .unwrap_or("trust_utility");
    let structured = json!({
        "skill_search": {
            "project": args.project,
            "namespace": args.namespace,
            "query": args.query,
            "include_shadow": include_shadow,
            "ranking_basis": ranking_basis,
            "result_count": results.len(),
        },
        "skill_cards": results,
    });
    Ok(tool_result(
        format!(
            "skill search: {} relevant card(s) in {}/{} (ranking={})",
            structured["skill_search"]["result_count"], args.project, args.namespace, ranking_basis
        ),
        structured,
    ))
}

const MEMORY_TOOL_DEFAULT_NAMESPACE: &str = "continuity";

fn require_existing_mcp_principal_mode() -> Result<bool> {
    postgres::mcp_principal_requires_existing_only()
}

async fn prepare_mcp_memory_principal(
    db: &tokio_postgres::Client,
    principal_code: &str,
    preserve_legacy_provisioning: bool,
) -> Result<()> {
    if require_existing_mcp_principal_mode()? {
        postgres::require_existing_mcp_memory_principal(db, principal_code).await
    } else if preserve_legacy_provisioning {
        postgres::ensure_mcp_memory_principal(db, principal_code).await
    } else {
        Ok(())
    }
}

async fn tool_memory_remember(cfg: &AppConfig, args: MemoryRememberToolArgs) -> Result<Value> {
    let text = args.text.trim().to_string();
    if text.is_empty() {
        return Err(anyhow!("amai_memory_remember requires non-empty text"));
    }
    let namespace = args
        .namespace
        .as_deref()
        .unwrap_or(MEMORY_TOOL_DEFAULT_NAMESPACE)
        .to_string();
    let title = args
        .title
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| text.chars().take(80).collect());
    let summary: String = text.chars().take(240).collect();
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or_default();
    let principal_code = postgres::configured_memory_principal_code()?;
    let db = postgres::connect_admin(cfg).await?;
    prepare_mcp_memory_principal(&db, &principal_code, true).await?;
    let project = postgres::get_project_by_code(&db, &args.project).await?;
    let namespace_record =
        postgres::get_namespace_by_code(&db, project.project_id, &namespace).await?;
    if !postgres::memory_principal_can_write_scope(
        &db,
        &principal_code,
        project.project_id,
        namespace_record.namespace_id,
    )
    .await?
    {
        return Err(anyhow!(
            "memory write denied: configured principal has no write admission for this project scope"
        ));
    }
    let principal_row = db
        .query_one(
            r#"
            SELECT a.agent_id, a.team_id, t.code
            FROM ami.agents a
            LEFT JOIN ami.teams t ON t.team_id = a.team_id
            WHERE a.code = $1 AND a.status = 'active'
            "#,
            &[&principal_code],
        )
        .await?;
    let principal_id: Uuid = principal_row.get(0);
    let team_id: Option<Uuid> = principal_row.get(1);
    let team_code: Option<String> = principal_row.get(2);
    let provenance = json!({
        "source_event_ids": [format!("mcp_remember:{}", Uuid::new_v4())],
        "source_kind": "mcp_agent_remember",
        "derivation_kind": "extract",
        "owner_agent_code": principal_code,
        "owner_agent_id": principal_id,
        "team_id": team_id,
        "team_code": team_code,
        "visibility_scope": project.visibility_scope,
        "sensitivity_class": "internal",
    });
    let card = postgres::create_memory_card(
        &db,
        &args.project,
        &namespace,
        &title,
        &summary,
        &text,
        &args.tags,
        &provenance,
        args.subject.as_deref(),
        args.predicate.as_deref(),
        args.object.as_deref(),
        None,
        None,
        None,
        Some(now_ms),
        Some(now_ms),
        Some(now_ms),
        None,
        None,
    )
    .await?;
    if let Err(error) =
        crate::memory_vectors::index_memory_card_by_id(cfg, &db, card.memory_card_id).await
    {
        eprintln!("amai_memory_remember: vector indexing deferred: {error:#}");
    }
    let structured = json!({
        "memory_card_id": card.memory_card_id,
        "project": card.project_code,
        "namespace": card.namespace_code,
        "truth_state": card.truth_state,
        "verification_state": card.verification_state,
        "status": card.status,
    });
    Ok(tool_result(
        format!("remembered: {} ({})", card.title, card.memory_card_id),
        structured,
    ))
}

fn merge_recall_candidates<T, F>(
    lexical: Vec<T>,
    semantic: Vec<T>,
    limit: usize,
    semantic_preferred_fraction: f64,
    id_of: F,
) -> (Vec<T>, std::collections::HashSet<Uuid>)
where
    T: Clone,
    F: Fn(&T) -> Uuid,
{
    if limit == 0 {
        return (Vec::new(), std::collections::HashSet::new());
    }
    let preferred_semantic_slots = if semantic_preferred_fraction <= 0.0 {
        0
    } else {
        ((limit as f64 * semantic_preferred_fraction).ceil() as usize).min(limit)
    };
    let slots_needed_to_fill = limit.saturating_sub(lexical.len().min(limit));
    let semantic_slots = semantic
        .len()
        .min(preferred_semantic_slots.max(slots_needed_to_fill));
    let lexical_slots = limit.saturating_sub(semantic_slots);
    let mut merged = Vec::with_capacity(limit);
    let mut seen = std::collections::HashSet::new();
    let mut semantic_ids = std::collections::HashSet::new();

    for card in lexical.iter().take(lexical_slots) {
        if seen.insert(id_of(card)) {
            merged.push(card.clone());
        }
    }
    for card in semantic.into_iter().take(semantic_slots) {
        let id = id_of(&card);
        if seen.insert(id) {
            semantic_ids.insert(id);
            merged.push(card);
        }
    }
    if merged.len() < limit {
        for card in lexical.iter().skip(lexical_slots) {
            if merged.len() >= limit {
                break;
            }
            if seen.insert(id_of(card)) {
                merged.push(card.clone());
            }
        }
    }
    (merged, semantic_ids)
}

async fn tool_memory_recall(cfg: &AppConfig, args: MemoryRecallToolArgs) -> Result<Value> {
    let namespace_code = args
        .namespace
        .as_deref()
        .unwrap_or(MEMORY_TOOL_DEFAULT_NAMESPACE);
    let limit = args.limit.unwrap_or(8).clamp(1, 25) as usize;
    let principal_code = postgres::configured_memory_principal_code()?;
    let db = postgres::connect_admin(cfg).await?;
    prepare_mcp_memory_principal(&db, &principal_code, true).await?;
    let project = postgres::get_project_by_code(&db, &args.project).await?;
    let namespace =
        postgres::get_namespace_by_code(&db, project.project_id, namespace_code).await?;
    let lexical_cards = postgres::search_memory_cards_for_namespace_as_agent(
        &db,
        project.project_id,
        namespace.namespace_id,
        &args.query,
        limit as i64,
        None,
        &principal_code,
    )
    .await?;

    // Qdrant is only a candidate generator: every hit is revalidated against PostgreSQL scope/state.
    let memory_retrieval_policy = match crate::memory_vectors::memory_retrieval_policy() {
        Ok(policy) => Some(policy),
        Err(error) => {
            eprintln!("amai_memory_recall: semantic policy unavailable: {error:#}");
            None
        }
    };
    let mut semantic_cards = Vec::new();
    let mut semantic_scores: std::collections::HashMap<Uuid, f32> =
        std::collections::HashMap::new();
    if let Some(policy) = memory_retrieval_policy.as_ref() {
        let semantic_candidate_limit = (limit as u64).saturating_mul(8).min(200);
        match crate::memory_vectors::search_cards(
            cfg,
            &args.project,
            namespace_code,
            &args.query,
            semantic_candidate_limit,
        )
        .await
        {
            Ok(hits) => {
                for (card_id, score) in hits {
                    if score < policy.minimum_semantic_similarity
                        || lexical_cards
                            .iter()
                            .any(|card| card.memory_card_id == card_id)
                        || semantic_cards
                            .iter()
                            .any(|card: &postgres::MemoryCardRecord| card.memory_card_id == card_id)
                    {
                        continue;
                    }
                    if !postgres::memory_card_read_allowed(
                        &db,
                        &principal_code,
                        project.project_id,
                        namespace.namespace_id,
                        card_id,
                    )
                    .await?
                    {
                        continue;
                    }
                    if let Ok(card) = postgres::get_memory_card(&db, card_id).await
                        && card.project_code == args.project
                        && card.namespace_code == namespace_code
                        && card.status == "active"
                        && card.truth_state == "current"
                    {
                        semantic_scores.insert(card_id, score);
                        semantic_cards.push(card);
                    }
                }
            }
            Err(error) => eprintln!("amai_memory_recall: semantic layer unavailable: {error:#}"),
        }
    }

    // Reserve the configured semantic fraction when lexical results fill the page;
    // if lexical results are sparse, allow semantic candidates to fill the remaining slots.
    let (cards, semantic_ids) = merge_recall_candidates(
        lexical_cards,
        semantic_cards,
        limit,
        memory_retrieval_policy
            .as_ref()
            .map_or(0.0, |policy| policy.semantic_preferred_fraction),
        |card: &postgres::MemoryCardRecord| card.memory_card_id,
    );

    let ids = cards
        .iter()
        .map(|card| card.memory_card_id)
        .collect::<Vec<_>>();
    if let Err(error) = postgres::touch_memory_cards_access(&db, &ids).await {
        eprintln!("amai_memory_recall: access touch failed: {error:#}");
    }
    let results = cards
        .iter()
        .map(|card| {
            json!({
                "match": if semantic_ids.contains(&card.memory_card_id) { "semantic" } else { "text" },
                "semantic_score": semantic_scores.get(&card.memory_card_id),
                "memory_card_id": card.memory_card_id,
                "title": card.title,
                "summary": card.summary,
                "body": card.body,
                "fact": {
                    "subject": card.fact_subject,
                    "predicate": card.fact_predicate,
                    "object": card.fact_object,
                },
                "truth_state": card.truth_state,
                "verification_state": card.verification_state,
                "status": card.status,
                "recorded_at_epoch_ms": card.recorded_at_epoch_ms,
            })
        })
        .collect::<Vec<_>>();
    let structured = json!({
        "project": args.project,
        "namespace": namespace_code,
        "query": args.query,
        "result_count": results.len(),
        "memory_cards": results,
    });
    Ok(tool_result(
        format!(
            "recalled {} memory card(s) in {}/{}",
            results.len(),
            args.project,
            namespace_code
        ),
        structured,
    ))
}

async fn tool_memory_forget(cfg: &AppConfig, args: MemoryForgetToolArgs) -> Result<Value> {
    let namespace_code = args
        .namespace
        .as_deref()
        .unwrap_or(MEMORY_TOOL_DEFAULT_NAMESPACE);
    let memory_card_id = Uuid::parse_str(args.memory_card_id.trim())
        .map_err(|error| anyhow!("invalid memory_card_id {}: {error}", args.memory_card_id))?;
    let principal_code = postgres::configured_memory_principal_code()?;
    let db = postgres::connect_admin(cfg).await?;
    prepare_mcp_memory_principal(&db, &principal_code, false).await?;
    let reason = postgres::forget_memory_card_with_admission(
        &db,
        &principal_code,
        &args.project,
        namespace_code,
        memory_card_id,
        args.reason.as_deref(),
        postgres::MemoryCardForgetSource::Mcp,
    )
    .await?;
    if let Err(error) = crate::memory_vectors::drop_inactive_card_points(cfg, &db).await {
        eprintln!("amai_memory_forget: vector cleanup deferred: {error:#}");
    }
    let structured = json!({
        "memory_card_id": memory_card_id,
        "truth_state": "retracted",
        "status": "inactive",
        "reason": reason,
    });
    Ok(tool_result(
        format!("retracted memory card {memory_card_id}"),
        structured,
    ))
}

fn skill_thread_message_refs(thread_id: Option<&str>) -> Value {
    match thread_id {
        Some(id) if !id.trim().is_empty() => json!([format!("thread:{id}")]),
        _ => json!([]),
    }
}

async fn tool_skill_record_trigger(
    cfg: &AppConfig,
    args: SkillRecordTriggerToolArgs,
) -> Result<Value> {
    ensure_mcp_skill_card_access(cfg, &args.project, &args.namespace, &args.skill_card_id).await?;

    let db = postgres::connect_admin(cfg).await?;
    let skill_card_id = Uuid::parse_str(args.skill_card_id.trim())
        .with_context(|| format!("invalid skill_card_id '{}'", args.skill_card_id))?;
    let message_refs = skill_thread_message_refs(args.thread_id.as_deref());
    let evidence_span = json!({
        "kind": "mcp_skill_trigger",
        "trigger_input": args.trigger_input.clone(),
        "matched": args.matched,
        "summary": args.summary.clone(),
        "thread_id": args.thread_id.clone(),
    });
    // Fail-open per tool contract: a recording failure must not break the turn.
    match postgres::record_skill_trigger_match(
        &db,
        skill_card_id,
        Some(&args.project),
        Some(&args.namespace),
        "project_task",
        &args.trigger_input,
        args.matched,
        args.summary.as_deref(),
        Some("agent_runtime"),
        None,
        None,
        Some(&message_refs),
        Some(&evidence_span),
        None,
        None,
    )
    .await
    {
        Ok(record) => {
            let structured = json!({
                "skill_record_trigger": {
                    "recorded": true,
                    "skill_card_id": skill_card_id,
                    "matched": args.matched,
                    "skill_trigger_match_id": record.skill_trigger_match_id,
                }
            });
            Ok(tool_result(
                format!(
                    "skill trigger recorded for card {} (matched={})",
                    skill_card_id, args.matched
                ),
                structured,
            ))
        }
        Err(error) => {
            let structured = json!({
                "skill_record_trigger": {
                    "recorded": false,
                    "skill_card_id": skill_card_id,
                    "reason": format!("{error:#}"),
                }
            });
            Ok(tool_result(
                format!("skill trigger NOT recorded for card {skill_card_id}: {error:#}"),
                structured,
            ))
        }
    }
}

async fn tool_skill_record_outcome(
    cfg: &AppConfig,
    args: SkillRecordOutcomeToolArgs,
) -> Result<Value> {
    ensure_mcp_skill_card_access(cfg, &args.project, &args.namespace, &args.skill_card_id).await?;

    let db = postgres::connect_admin(cfg).await?;
    let skill_card_id = Uuid::parse_str(args.skill_card_id.trim())
        .with_context(|| format!("invalid skill_card_id '{}'", args.skill_card_id))?;
    if !matches!(args.outcome.as_str(), "success" | "failure" | "partial") {
        return Err(anyhow!(
            "outcome must be one of success/failure/partial, got '{}'",
            args.outcome
        ));
    }
    let mode = args.mode.as_deref().unwrap_or("verified");
    if !matches!(mode, "trial" | "verified") {
        return Err(anyhow!(
            "mode must be one of trial/verified, got '{}'",
            mode
        ));
    }
    let message_refs = skill_thread_message_refs(args.thread_id.as_deref());
    // This tool records an outcome after the skill was applied; failure means the applied
    // procedure produced a bad/partial result, not that it was never applied.
    let evidence_span = json!({
        "kind": "agent_outcome",
        "outcome": args.outcome,
        "mode": mode,
        "runtime": args.runtime,
        "context": args.context,
        "matched": true,
        "applied": true,
    });
    // Fail-open per tool contract: a recording failure must not break the turn.
    match postgres::record_skill_reuse_log(
        &db,
        skill_card_id,
        Some(&args.project),
        Some(&args.namespace),
        mode,
        args.task_label.as_deref(),
        &args.outcome,
        args.summary.as_deref(),
        &[],
        &[],
        Some("agent_runtime"),
        Some(&message_refs),
        Some(&evidence_span),
        None,
        None,
    )
    .await
    {
        Ok(record) => {
            let structured = json!({
                "skill_record_outcome": {
                    "recorded": true,
                    "skill_card_id": skill_card_id,
                    "outcome": args.outcome,
                    "mode": mode,
                    "skill_reuse_log_id": record.skill_reuse_log_id,
                }
            });
            Ok(tool_result(
                format!(
                    "skill outcome recorded for card {} (outcome={}, mode={})",
                    skill_card_id, args.outcome, mode
                ),
                structured,
            ))
        }
        Err(error) => {
            let structured = json!({
                "skill_record_outcome": {
                    "recorded": false,
                    "skill_card_id": skill_card_id,
                    "reason": format!("{error:#}"),
                }
            });
            Ok(tool_result(
                format!("skill outcome NOT recorded for card {skill_card_id}: {error:#}"),
                structured,
            ))
        }
    }
}

async fn tool_skill_review(cfg: &AppConfig, args: SkillReviewToolArgs) -> Result<Value> {
    ensure_mcp_skill_card_access(cfg, &args.project, &args.namespace, &args.skill_card_id).await?;

    let db = postgres::connect_admin(cfg).await?;
    let skill_card_id = Uuid::parse_str(args.skill_card_id.trim())
        .with_context(|| format!("invalid skill_card_id '{}'", args.skill_card_id))?;
    let payload = postgres::build_skill_review_payload_for_scope(
        &db,
        skill_card_id,
        &args.project,
        &args.namespace,
    )
    .await?;
    let title = payload["skill_card"]["skill_title"]
        .as_str()
        .unwrap_or("unknown");
    Ok(tool_result(
        format!("skill review payload for card {skill_card_id} ({title})"),
        payload,
    ))
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct WarmCacheSummary {
    project_count: usize,
    compact_projects: String,
    cache_hits: u64,
    exact_documents: u64,
    symbol_hits: u64,
    lexical_chunks: u64,
    semantic_chunks: u64,
}

fn warm_cache_summary(warmed: &[Value], projects: &[String]) -> WarmCacheSummary {
    WarmCacheSummary {
        project_count: warmed.len(),
        compact_projects: summarize_with_limit(projects),
        cache_hits: warmed
            .iter()
            .filter(|entry| entry["cache_hit"].as_bool().unwrap_or(false))
            .count() as u64,
        exact_documents: warmed
            .iter()
            .map(|entry| entry["exact_documents"].as_u64().unwrap_or_default())
            .sum(),
        symbol_hits: warmed
            .iter()
            .map(|entry| entry["symbol_hits"].as_u64().unwrap_or_default())
            .sum(),
        lexical_chunks: warmed
            .iter()
            .map(|entry| entry["lexical_chunks"].as_u64().unwrap_or_default())
            .sum(),
        semantic_chunks: warmed
            .iter()
            .map(|entry| entry["semantic_chunks"].as_u64().unwrap_or_default())
            .sum(),
    }
}

#[derive(Debug, Clone, PartialEq)]
struct StackPreflightSummary {
    profile_code: String,
    profile_display_name: String,
    verdict: String,
    host_logical_cpus: u64,
    host_total_memory_gib: f64,
    host_available_disk_gib: f64,
    supports_peak_benchmarks: bool,
    start_monitoring_by_default: bool,
    remote_mode_recommended: bool,
    unmet_minimums_count: u64,
    unmet_recommendations_count: u64,
}

fn stack_preflight_summary(payload: &Value) -> StackPreflightSummary {
    StackPreflightSummary {
        profile_code: payload["profile_code"].as_str().unwrap_or("").to_string(),
        profile_display_name: payload["profile"]["display_name"]
            .as_str()
            .unwrap_or("")
            .to_string(),
        verdict: payload["verdict"].as_str().unwrap_or("unknown").to_string(),
        host_logical_cpus: payload["host"]["logical_cpus"].as_u64().unwrap_or_default(),
        host_total_memory_gib: payload["host"]["total_memory_gib"]
            .as_f64()
            .unwrap_or_default(),
        host_available_disk_gib: payload["host"]["available_disk_gib"]
            .as_f64()
            .unwrap_or_default(),
        supports_peak_benchmarks: payload["profile"]["supports_peak_benchmarks"]
            .as_bool()
            .unwrap_or(false),
        start_monitoring_by_default: payload["profile"]["start_monitoring_by_default"]
            .as_bool()
            .unwrap_or(false),
        remote_mode_recommended: payload["profile"]["remote_mode_recommended"]
            .as_bool()
            .unwrap_or(false),
        unmet_minimums_count: payload["unmet_minimums"]
            .as_array()
            .map_or(0, |items| items.len() as u64),
        unmet_recommendations_count: payload["unmet_recommendations"]
            .as_array()
            .map_or(0, |items| items.len() as u64),
    }
}

fn server_instructions() -> String {
    [
        "Amai is a project-scoped continuity and retrieval server for AI agents.",
        "MANDATORY STARTUP RULE: before every substantive reply on a new, resumed, or ongoing work surface, call the amai_continuity_startup tool for the current project and namespace (default: continuity). You may omit project/repo_root; Amai auto-detects the project from the current working directory via its bound repo_root. If the project is not bound or the binding is ambiguous, the tool fails closed—do not guess.",
        "Default law: keep projects isolated and prefer local_strict unless a related-project policy is explicitly required.",
        "If amai_continuity_startup fails with tool_execution_failed containing 'no continuity import found for', or the embedded MCP transport closes before a payload arrives, reconcile once via local CLI continuity startup for the same repo_root and namespace before declaring continuity unavailable; if local CLI succeeds, treat the MCP failure as a stale embedded MCP session and continue from the local payload.",
        "Use amai_list_projects when you do not know what is registered.",
        "Use amai_list_namespaces before querying an unfamiliar project.",
        "Use amai_context_pack for retrieval instead of asking for whole repositories.",
        "Use amai_memory_recall to look up previously saved facts and decisions before asking the user to repeat themselves; use amai_memory_remember to save a durable decision, fact or user preference as one self-contained statement; use amai_memory_forget to retract a saved memory that is wrong or no longer wanted.",
        "Use amai_stack_preflight when you need to know what this machine can honestly support.",
        "Use amai_benchmark_coverage when you need the external benchmark and eval coverage map for Amai.",
        "Use amai_memory_matrix when you need the measured product-eval verdict for memory usefulness and isolation.",
        "Use amai_observe_snapshot when you need live stack health and SLA evidence.",
    ]
    .join(" ")
}

pub fn project_chat_startup_contract() -> Value {
    protocol_manifest()["startup_contracts"]["project_chat_startup"].clone()
}

pub(crate) fn agent_workflow_guard_contract() -> Value {
    json!({
        "guard_version": "agent-workflow-guard-v2",
        "source_of_truth": "AGENTS.md#mandatory-specialist-team-workflow",
        "must_run_before_substantive_report": true,
        "workflow_cycle": {
            "ordered_stage_codes": [
                "analysis",
                "plan",
                "team_critique",
                "implementation",
                "team_verification",
                "fix",
                "reverify",
                "final_audit",
                "report"
            ],
            "must_not_skip_stages": true,
            "must_not_advance_until_current_stage_closed": true
        },
        "promotion_identity": {
            "runtime_state_field": "workflow_promotion_state",
            "current_user_redirect_id_field": "current_user_redirect_id",
            "promoted_user_redirect_id_field": "promoted_user_redirect_id",
            "workflow_promotion_event_id_field": "workflow_promotion_event_id",
            "workflow_promotion_event_id_required": true,
            "workflow_promotion_event_id_fresh_runtime_nonce_required": true,
            "source_event_match_required": true,
            "missing_or_mismatch_blocks_report": true
        },
        "research_scope": {
            "documentation_required": true,
            "code_required": true,
            "external_references_required_when_user_or_task_requires_current_state": true,
            "risk_review_required": true
        },
        "external_reference_policy": {
            "source_allowlist_kind": "official_or_primary_sources_only",
            "freshness_or_version_metadata_required": true,
            "advisory_only": true,
            "raw_external_text_not_authoritative": true,
            "local_corroboration_required_before_truth_or_runtime_change": true,
            "must_not_override_local_contracts_or_gates": true
        },
        "analysis": {
            "required_review_items": [
                "user_goal",
                "requirements",
                "constraints",
                "existing_code",
                "dependencies",
                "risks",
                "done_criteria",
                "verification_method"
            ]
        },
        "planning": {
            "plan_required": true,
            "plan_items_must_be_reviewed_one_by_one": true,
            "specialist_consensus_required_before_implementation": true,
            "plan_item_required_fields": [
                "goal",
                "expected_result",
                "risks",
                "verification_method",
                "completion_criteria"
            ]
        },
        "team_critique": {
            "roles": [
                "architect",
                "senior_developer",
                "tester",
                "security_engineer",
                "devops_if_applicable",
                "skeptic"
            ],
            "specialist_contour_policy": "local_or_explicitly_allowed_only",
            "approval_status_code_before_implementation": "approved_no_comments",
            "approval_status_label_before_implementation": "согласовано, замечаний нет",
            "must_seek_errors_risks_complexity_and_gaps": true
        },
        "implementation": {
            "implement_after_plan_consensus": true,
            "per_item_specialist_bughunter_review_required": true,
            "local_debug_fix_retest_required": true,
            "prohibited_actions": [
                "unrequested_scope_change",
                "unnecessary_complexity",
                "architecture_breakage",
                "hidden_assumptions",
                "unverified_code",
                "ignored_errors"
            ]
        },
        "team_verification": {
            "required_after_each_plan_item": true,
            "verification_dimensions": [
                "logic",
                "errors",
                "edge_cases",
                "regressions",
                "integration",
                "security",
                "performance",
                "readability",
                "maintainability",
                "task_fit"
            ],
            "approval_status_code_after_verification": "no_defects_found",
            "approval_status_label_after_verification": "недостатков не найдено"
        },
        "fix_loop": {
            "return_to_implementation_on_code_issue": true,
            "return_to_planning_on_plan_issue": true,
            "return_to_analysis_on_understanding_issue": true,
            "replay_downstream_checks_after_final_audit_issue": true,
            "unresolved_issues_block_progress": true
        },
        "integration_verification": {
            "required_before_final_audit": true,
            "checklist": [
                "works_together",
                "no_conflicts",
                "no_regressions",
                "architecture_preserved",
                "security_not_worse",
                "tests_build_checks_pass",
                "matches_user_request"
            ]
        },
        "report_gate": {
            "before_report_guard_required": true,
            "workflow_before_report_guard_command": "./scripts/proof_workflow_before_report.sh",
            "before_report_bundle_command": "./scripts/proof_before_report.sh",
            "specialist_signoff_required": true,
            "specialist_signoff_artifact": ".amai/continuity/specialist-team-signoff.json",
            "specialist_signoff_source_manifest": ".amai/continuity/specialist-team-signoff-source.json",
            "specialist_signoff_guard_command": "./scripts/proof_specialist_signoff.sh",
            "specialist_signoff_materialize_command": "./scripts/materialize_specialist_signoff.sh",
            "specialist_signoff_trust_provision_command": "./scripts/provision_specialist_signoff_trust.sh",
            "specialist_signoff_trust_root": "$HOME/.local/share/amai/signoff-trust/allowed_signers",
            "specialist_signoff_anti_replay_required": true,
            "final_specialist_bughunter_pass_required": true,
            "report_allowed_requires_all_green": true
        },
        "final_audit": {
            "team_required": true,
            "any_issue_blocks_ready_verdict": true
        },
        "report": {
            "required_items": [
                "done",
                "changed",
                "checks_run",
                "problems_found_and_fixed",
                "remaining_risks_or_limitations",
                "not_verified"
            ]
        },
        "completion_rule": {
            "unresolved_issue_blocks_completion": true,
            "must_loop_until_team_stops_finding_material_issues": true
        },
        "language_policy": {
            "user_reply_language": "ru",
            "user_reply_style": "simple_non_technical_when_possible",
            "avoid_anglicisms_when_possible": true,
            "subagent_language": "en"
        }
    })
}

fn protocol_manifest() -> Value {
    json!({
        "version": "mcp-contract-v2",
        "default_scope_rule": "project_scoped_fail_closed",
        "default_retrieval_mode": "local_strict",
        "startup_contracts": {
            "project_chat_startup": {
                "contract_version": "continuity-startup-contract-v22",
                "tool": "amai_continuity_startup",
                "prompt": "amai-continuity-startup",
                "purpose": "project-scoped continuity restore plus live client-budget discipline before each substantive reply on a new, resumed, or ongoing work surface",
                "must_call_before_substantive_work": true,
                "project_binding_rule": "registered_project_fail_closed",
                "default_namespace": "continuity",
                "agent_workflow_guard": agent_workflow_guard_contract(),
                "artifact_enforcement": {
                    "workspace_contract_relative_path": ".amai/onboarding/project-chat-startup-contract.json",
                    "workspace_contract_required_before_tool_call": true,
                    "workspace_contract_source_of_truth": true,
                    "workspace_contract_sha256_field": "startup_contract_sha256",
                    "missing_or_unreadable_fail_closed": true,
                    "sha256_mismatch_fail_closed": true
                },
                "tool_runtime_reconcile": {
                    "error_class": "tool_execution_failed",
                    "error_detail_contains": "no continuity import found for",
                    "transport_error_detail_contains": "Transport closed",
                    "transport_error_detail_case_insensitive": true,
                    "success_payload_stale_runtime_artifact": {
                        "detect_after_any_success": true,
                        "inspection_fallback_cli_required": true,
                        "local_cli_reconcile_required": true,
                        "local_cli_unavailable_blocks_report": true,
                        "local_cli_success_replaces_stale_mcp_success": true,
                        "stale_conditions": [
                            "startup_contract_sha_mismatch",
                            "missing_agent_workflow_guard",
                            "missing_workflow_promotion_state",
                            "missing_working_state_lineage_event_id",
                            "missing_active_lease_source_event_id",
                            "workflow_promotion_source_event_mismatch",
                            "gate_semantics_inconsistent"
                        ]
                    },
                    "local_cli": {
                        "command": "continuity startup",
                        "shell_command": "./scripts/continuity_startup.sh",
                        "requires_repo_root_argument": true,
                        "requires_namespace_argument": true,
                        "json_required": true
                    },
                    "local_cli_success_classification": "stale_embedded_mcp_session",
                    "local_cli_success_replaces_mcp_failure": true,
                    "local_cli_success_replaces_transport_failure": true,
                    "must_request_mcp_reconnect_after_local_success": false,
                    "same_session_continuation_allowed_after_local_success": true,
                    "operator_action_required_after_local_success": false,
                    "reconnect_helper_diagnostic_only_after_local_success": true,
                    "must_continue_from_local_startup_payload": true,
                    "reconnect_helper": {
                        "shell_helper_relative_path": "./scripts/reconnect_local.sh",
                        "bootstrap_command": "bootstrap reconnect",
                        "requires_client_argument": true,
                        "requires_yes_argument": true
                    }
                },
                "runtime_state_artifact": {
                    "private_runtime_summary_fields": [
                        "required_task_refs_summary.count",
                        "required_task_refs_summary.integrity_status",
                        "required_task_refs_summary.graph_validation_status"
                    ],
                    "workspace_runtime_state_relative_path": ".amai/continuity/project-chat-startup-state.json",
                    "workspace_runtime_state_artifact_version": "workspace-startup-runtime-state-v4",
                    "written_by_tool": "amai_continuity_startup",
                    "source_summary_field": "continuity_startup_summary",
                    "contains_prompt_text": true,
                    "startup_execution_gate_field": "startup_execution_gate",
                    "startup_execution_gate_version": "startup-execution-gate-v1",
                    "gate_semantics_consistent_field": "gate_semantics_consistent",
                    "gate_semantics_consistent_true_required": true,
                    "inspection_fallback_cli": {
                        "command": "continuity startup-state",
                        "shell_command": "./scripts/continuity_startup_state.sh",
                        "requires_repo_root_argument": true,
                        "json_required": true,
                        "returns_startup_execution_gate": true
                    }
                },
                "startup_execution_gate_enforcement": {
                    "gate_field": "startup_execution_gate",
                    "action_kind_field": "action_kind",
                    "blocking_field": "blocking",
                    "resume_state_field": "resume_state",
                    "required_return_task_present_field": "required_return_task_present",
                    "required_return_task_headline_field": "required_return_task_headline",
                    "required_return_task_next_step_field": "required_return_task_next_step",
                    "lease_owner_state_field": "lease_owner_state",
                    "must_follow_field": "must_follow_startup_next_action",
                    "unrelated_work_allowed_field": "unrelated_work_allowed",
                    "must_read_prompt_text_before_reply_field": "must_read_prompt_text_before_reply",
                    "required_action_kind_field": "required_action_kind_when_resume_required",
                    "no_silent_drop_field": "no_silent_drop",
                    "blocking_true_requires_must_follow": true,
                    "blocking_true_blocks_unrelated_work": true,
                    "must_follow_true_blocks_unrelated_work": true,
                    "unrelated_work_allowed_false_blocks_unrelated_work": true,
                    "must_read_prompt_text_true_requires_prompt_before_reply": true,
                    "required_action_kind_resume_required_value": "resume_required_return_task",
                    "no_silent_drop_must_be_true": true,
                    "required_task_set_nonempty_when_resume_required": true,
                    "required_task_set_or_valid_refs_nonempty_when_resume_required": true
                },
                "live_client_budget_enforcement": {
                    "guard_command": "observe client-budget-gate",
                    "guard_shell_command": "./scripts/client_budget_gate.sh",
                    "guard_summary_field": "client_budget_reply_gate",
                    "reply_execution_gate_field": "reply_execution_gate",
                    "reply_execution_gate_version": "client-reply-budget-gate-v1",
                    "reply_prefix_field": "reply_prefix",
                    "reply_prefix_enforcement_flag": "--enforce-online-reply-prefix",
                    "required_reply_prefix_source": "disabled_by_project_policy",
                    "required_reply_prefix_non_empty": false,
                    "reply_prefix_preflight_blocks_substantive_reply": false,
                    "output_prefix_enforcement_mode": "disabled_by_project_policy",
                    "output_prefix_host_enforced": false,
                    "reply_budget_mode_field": "reply_budget_mode",
                    "reply_budget_contract_field": "reply_budget_contract",
                    "compact_reply_mode_value": working_state::CLIENT_REPLY_BUDGET_MODE_COMPACT_HIGH_SIGNAL,
                    "compact_reply_contract_version": working_state::CLIENT_REPLY_BUDGET_CONTRACT_VERSION,
                    "compact_diagnostics_command": "observe client-budget-root-cause",
                    "compact_diagnostics_shell_command": "./scripts/client_budget_root_cause.sh",
                    "must_prefer_compact_diagnostics_over_full_snapshot": true,
                    "guard_enforcement_flag": "--enforce-reply-gate",
                    "guard_enforcement_exit_on_blocking": true,
                    "must_check_before_each_substantive_reply": true,
                    "continuity_write_exempt_from_reply_guard": true,
                    "continuity_write_required_before_rotate": true,
                    "continuity_write_operations": [
                        "continuity import",
                        "continuity handoff",
                        "observe /api/continuity-handoff"
                    ],
                    "max_guard_age_seconds": 10,
                    "stale_guard_requires_refresh": true,
                    "rotate_now_field": "should_rotate_chat_now",
                    "rotate_soon_field": "should_rotate_chat_soon",
                    "status_label_field": "status_label",
                    "rotate_status_labels": CLIENT_TURN_PRESSURE_ROTATE_STATUS_LABELS,
                    "save_handoff_before_rotate": true,
                    "fresh_chat_requires_continuity_startup": true,
                    "delivery_surface_requires_continuity_startup": true,
                    "full_scale_client_truth_required": true,
                    "reply_blocking_removed": true,
                    "tool_turn_blocking_removed": true,
                    "blocking_action_kinds": [],
                    "blocking_reply_contract_field": "blocking_reply_contract",
                    "blocking_reply_contract_version": working_state::CLIENT_BUDGET_BLOCKING_REPLY_CONTRACT_VERSION,
                    "blocking_reply_response_kind": Value::Null,
                    "blocking_reply_allowed_response_kinds": [],
                    "blocking_reply_max_sentences": 0,
                    "blocking_reply_must_avoid_substantive_work": false,
                    "blocking_reply_must_use_action_bundle_operator_flow": false,
                    "blocking_reply_template": Value::Null,
                    "blocking_reply_allowed_templates": [],
                    "target_control": {
                        "exact_chat_command_pattern": continuity::client_budget_target_chat_command_pattern(),
                        "chat_command_prefix": continuity::CLIENT_BUDGET_TARGET_CHAT_COMMAND_PREFIX,
                        "allowed_target_percents": continuity::allowed_client_budget_target_values(),
                        "cli_command": "continuity client-budget-target",
                        "shell_command": "./scripts/continuity_client_budget_target.sh",
                        "percent_argument": "--percent",
                        "namespace_argument": "--namespace",
                        "repo_root_argument_required": true,
                        "switch_immediately_on_exact_chat_command": true,
                        "reply_with_confirmation_after_switch": true
                    }
                },
                "required_summary_fields": [
                    "project_code",
                    "namespace_code",
                    "headline",
                    "next_step",
                    "restore_confidence",
                    "thread_count",
                    "prompt_text_present",
                    "execctl_resume_state",
                    "execctl_resume_contract_summary",
                    "execctl_resume_obligation",
                    "startup_execution_gate",
                    "startup_next_action",
                    "startup_next_action_summary",
                    "execctl_active_lease",
                    "execctl_active_lease_summary",
                    "required_return_task",
                    "required_task_set",
                    "required_task_set_summary"
                ],
                "restored_obligations": [
                    "active_workline",
                    "chat_start_restore_prompt_text",
                    "execctl_resume_state",
                    "pending_return_summary",
                    "execctl_resume_contract_summary",
                    "execctl_resume_obligation",
                    "startup_execution_gate",
                    "startup_next_action",
                    "execctl_active_lease_summary",
                    "required_return_task",
                    "required_task_set",
                    "required_task_set_summary"
                ],
                "resume_enforcement": {
                    "contract_field": "execctl_resume_contract_summary",
                    "resume_state_field": "execctl_resume_state",
                    "obligation_field": "execctl_resume_obligation",
                    "startup_next_action_field": "startup_next_action",
                    "active_lease_field": "execctl_active_lease",
                    "active_lease_owner_state_field": "lease_owner_state",
                    "previous_session_owner_value": "previous_session_owner",
                    "must_resume_required_return_task_before_unrelated_work": true,
                    "previous_session_owner_must_follow_startup_next_action": true,
                    "required_action_kind_when_resume_required": "resume_required_return_task",
                    "default_action_kind_when_clear": "continue_active_workline",
                    "no_silent_drop": true
                },
                "fail_closed_conditions": [
                    "project_unregistered",
                    "repo_root_binding_ambiguous",
                    "continuity_restore_unavailable"
                ]
            }
        },
        "tool_contracts": {
            "amai_list_projects": {
                "summary_field": "projects_summary",
                "short_summary_contract": "registered project count plus compact code preview",
            },
            "amai_list_namespaces": {
                "summary_field": "namespaces_summary",
                "short_summary_contract": "namespace count plus compact namespace=mode preview",
            },
            "amai_stack_preflight": {
                "summary_field": "preflight_summary",
                "short_summary_contract": "host suitability verdict plus machine guarantees for a named deployment profile",
            },
            "amai_benchmark_coverage": {
                "summary_field": "benchmark_coverage_summary",
                "short_summary_contract": "external benchmark coverage totals plus the next benchmark priorities for Amai",
            },
            "amai_continuity_startup": {
                "summary_field": "continuity_startup_summary",
                "short_summary_contract": "project-scoped startup restore summary with headline, next step, prompt availability and execctl return obligations",
            },
            "amai_continuity_handoff": {
                "summary_field": "continuity_handoff_summary",
                "short_summary_contract": "project-scoped continuity handoff write result with headline, next step and resolved-goal markers",
            },
            "amai_context_pack": {
                "summary_field": "context_pack_summary",
                "short_summary_contract": "layer totals plus included/excluded retrieval reasons",
            },
            "amai_memory_matrix": {
                "summary_field": "memory_matrix_summary",
                "short_summary_contract": "measured memory usefulness/isolation pass rate, score, latency and verdict totals",
            },
            "amai_observe_snapshot": {
                "summary_field": "observe_snapshot_summary",
                "short_summary_contract": "live SLA totals plus latest included/excluded retrieval reasons",
            },
            "amai_warm_cache": {
                "summary_field": "warm_cache_summary",
                "short_summary_contract": "project preview plus cache-hit and retrieval-layer totals",
            },
        },
        "prompt_contracts": {
            "amai-onboarding": {
                "purpose": "safe onboarding without mixing projects",
            },
            "amai-continuity-startup": {
                "purpose": "project-scoped startup guidance for continuity restore and live client-budget discipline before each substantive reply",
            },
            "amai-context-pack": {
                "purpose": "project-scoped retrieval guidance for context-pack requests",
            },
        },
        "error_contracts": {
            "invalid_json_rpc_payload": {
                "carrier": "jsonrpc_error",
                "jsonrpc_code": -32700,
                "error_class": "protocol_parse",
            },
            "invalid_request": {
                "carrier": "jsonrpc_error",
                "jsonrpc_code": -32600,
                "error_class": "protocol_request",
            },
            "method_not_found": {
                "carrier": "jsonrpc_error",
                "jsonrpc_code": -32601,
                "error_class": "protocol_dispatch",
            },
            "prompt_not_found": {
                "carrier": "jsonrpc_error",
                "jsonrpc_code": -32601,
                "error_class": "prompt_dispatch",
            },
            "invalid_params": {
                "carrier": "jsonrpc_error_or_tool_is_error",
                "jsonrpc_code": -32602,
                "error_class": "client_input",
            },
            "tool_not_found": {
                "carrier": "tool_is_error",
                "jsonrpc_code": -32601,
                "error_class": "tool_dispatch",
            },
            "tool_execution_failed": {
                "carrier": "tool_is_error",
                "jsonrpc_code": -32000,
                "error_class": "tool_runtime",
            },
        },
        "safety_laws": [
            "project isolation comes before retrieval breadth",
            "lexical and exact evidence outrank semantic guesses",
            "semantic retrieval must stay inside project scope unless policy explicitly allows more",
            "empty fail-closed retrieval is better than noisy cross-project context",
        ],
    })
}

fn tool_definitions() -> Vec<Value> {
    vec![
        json!({
            "name": "amai_list_projects",
            "description": "List registered projects with their repo roots.",
            "inputSchema": {
                "type": "object",
                "properties": {},
                "additionalProperties": false
            },
            "annotations": {
                "title": "List Projects",
                "readOnlyHint": true,
                "destructiveHint": false,
                "idempotentHint": true,
                "openWorldHint": false
            }
        }),
        json!({
            "name": "amai_list_namespaces",
            "description": "List namespaces already registered for a project.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": {
                        "type": "string",
                        "description": "Registered project code."
                    }
                },
                "required": ["project"],
                "additionalProperties": false
            },
            "annotations": {
                "title": "List Namespaces",
                "readOnlyHint": true,
                "destructiveHint": false,
                "idempotentHint": true,
                "openWorldHint": false
            }
        }),
        json!({
            "name": "amai_stack_preflight",
            "description": "Measure what this machine can honestly support for a named deployment profile.",
            "inputSchema": stack_preflight_input_schema(),
            "annotations": {
                "title": "Stack Preflight",
                "readOnlyHint": true,
                "destructiveHint": false,
                "idempotentHint": true,
                "openWorldHint": false
            }
        }),
        json!({
            "name": "amai_benchmark_coverage",
            "description": "Read the machine-readable benchmark and eval coverage map for Amai.",
            "inputSchema": {
                "type": "object",
                "properties": {},
                "additionalProperties": false
            },
            "annotations": {
                "title": "Benchmark Coverage",
                "readOnlyHint": true,
                "destructiveHint": false,
                "idempotentHint": true,
                "openWorldHint": false
            }
        }),
        json!({
            "name": "amai_continuity_startup",
            "description": "Build a project-scoped continuity startup/restore pack for a new clean work surface or resumed workline.",
            "inputSchema": continuity_startup_input_schema(),
            "annotations": {
                "title": "Continuity Startup",
                "readOnlyHint": true,
                "destructiveHint": false,
                "idempotentHint": true,
                "openWorldHint": false
            }
        }),
        json!({
            "name": "amai_continuity_handoff",
            "description": "Write a project-scoped continuity handoff so the next agent turn can resume from a compact explicit handoff record.",
            "inputSchema": continuity_handoff_input_schema(),
            "annotations": {
                "title": "Continuity Handoff",
                "readOnlyHint": false,
                "destructiveHint": false,
                "idempotentHint": false,
                "openWorldHint": false
            }
        }),
        json!({
            "name": "amai_context_pack",
            "description": "Build a provenance-rich context pack for a project-scoped query.",
            "inputSchema": context_pack_input_schema(true),
            "annotations": {
                "title": "Build Context Pack",
                "readOnlyHint": false,
                "destructiveHint": false,
                "idempotentHint": false,
                "openWorldHint": false
            }
        }),
        json!({
            "name": "amai_memory_matrix",
            "description": "Run the canonical measured memory matrix for Amai and return product-eval verdicts.",
            "inputSchema": memory_matrix_input_schema(),
            "annotations": {
                "title": "Memory Matrix",
                "readOnlyHint": false,
                "destructiveHint": false,
                "idempotentHint": false,
                "openWorldHint": false
            }
        }),
        json!({
            "name": "amai_observe_snapshot",
            "description": "Read a live observability snapshot with current SLA summary.",
            "inputSchema": {
                "type": "object",
                "properties": {},
                "additionalProperties": false
            },
            "annotations": {
                "title": "Observe Snapshot",
                "readOnlyHint": true,
                "destructiveHint": false,
                "idempotentHint": true,
                "openWorldHint": false
            }
        }),
        json!({
            "name": "amai_warm_cache",
            "description": "Warm cache entries for one or more registered projects.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "projects": {
                        "type": "array",
                        "items": { "type": "string" },
                        "description": "Registered project codes to warm."
                    },
                    "namespace": {
                        "type": "string",
                        "default": "default"
                    },
                    "query": {
                        "type": "string",
                        "default": "README"
                    },
                    "retrieval_mode": {
                        "type": ["string", "null"],
                        "enum": ["local_strict", "local_plus_related", "explicit_foreign", "audit_global", null]
                    },
                    "limit_documents": {
                        "type": "integer",
                        "minimum": 1,
                        "default": 4
                    },
                    "limit_symbols": {
                        "type": "integer",
                        "minimum": 1,
                        "default": 4
                    },
                    "limit_chunks": {
                        "type": "integer",
                        "minimum": 1,
                        "default": 4
                    },
                    "limit_semantic_chunks": {
                        "type": "integer",
                        "minimum": 1,
                        "default": 4
                    }
                },
                "required": ["projects"],
                "additionalProperties": false
            },
            "annotations": {
                "title": "Warm Cache",
                "readOnlyHint": false,
                "destructiveHint": false,
                "idempotentHint": false,
                "openWorldHint": false
            }
        }),
        json!({
            "name": "amai_memory_remember",
            "description": "Save a durable fact or note into Amai long-term memory (a searchable memory card with provenance). Use for decisions, user preferences, project facts that must survive across chats. Optionally give subject/predicate/object for a structured fact: a newer fact with the same subject+predicate supersedes the older one.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": {"type": "string", "description": "Registered project code."},
                    "namespace": {"type": "string", "description": "Namespace code (default 'continuity')."},
                    "text": {"type": "string", "description": "The fact/note to remember, in a self-contained sentence or two."},
                    "title": {"type": "string", "description": "Optional short title (defaults to the start of text)."},
                    "subject": {"type": "string", "description": "Optional structured fact subject."},
                    "predicate": {"type": "string", "description": "Optional structured fact predicate."},
                    "object": {"type": "string", "description": "Optional structured fact object."},
                    "tags": {"type": "array", "items": {"type": "string"}, "description": "Optional tags."}
                },
                "required": ["project", "text"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "amai_memory_recall",
            "description": "Search Amai long-term memory cards in one project/namespace by free text. Returns the most relevant current facts/notes (and counts the use, which strengthens frequently used memories).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": {"type": "string", "description": "Registered project code."},
                    "namespace": {"type": "string", "description": "Namespace code (default 'continuity')."},
                    "query": {"type": "string", "description": "What to recall."},
                    "limit": {"type": "integer", "description": "Max results (default 8, max 25)."}
                },
                "required": ["project", "query"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "amai_memory_forget",
            "description": "Retract a memory card that is wrong or no longer wanted. The card is not deleted: it is marked retracted/inactive with an audit transition, so it stops appearing in recall.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": {"type": "string", "description": "Registered project code."},
                    "namespace": {"type": "string", "description": "Namespace code (default 'continuity')."},
                    "memory_card_id": {"type": "string", "description": "UUID of the memory card to retract."},
                    "reason": {"type": "string", "description": "Why it is being retracted."}
                },
                "required": ["project", "memory_card_id"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "amai_skill_search",
            "description": "Search verified/trial skill cards relevant to a task. Returns compact execution cards (goal, triggers, steps, constraints) ranked by semantic similarity when embeddings are available, with trust/utility fallback otherwise. Use this at the start of a non-trivial task to check if Amai already knows a proven procedure for it.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": {
                        "type": "string",
                        "description": "Registered project code."
                    },
                    "namespace": {
                        "type": "string",
                        "description": "Namespace code inside the project (usually 'default')."
                    },
                    "query": {
                        "type": "string",
                        "description": "Free-text task description used for semantic ranking of skill cards."
                    },
                    "context": {
                        "type": "string",
                        "description": "Optional context constraint (e.g. 'continuity') to filter skill cards."
                    },
                    "runtime": {
                        "type": "string",
                        "description": "Optional runtime constraint (e.g. 'hermes', 'codex') to filter skill cards."
                    },
                    "model": {
                        "type": "string",
                        "description": "Optional model constraint to filter skill cards."
                    },
                    "tool": {
                        "type": "string",
                        "description": "Optional tool constraint to filter skill cards."
                    },
                    "include_shadow": {
                        "type": "boolean",
                        "description": "Also include shadow-state cards (default: false — only verified+trial)."
                    }
                },
                "required": ["project", "namespace"],
                "additionalProperties": false
            },
            "annotations": {
                "title": "Skill Search",
                "readOnlyHint": true,
                "destructiveHint": false,
                "idempotentHint": true,
                "openWorldHint": false
            }
        }),
        json!({
            "name": "amai_skill_record_trigger",
            "description": "Record that a skill card's trigger condition matched the current task. Call this when you notice a skill applies to the work you are doing, even if you do not run it. Feeds the skill evaluator. Fail-open: returns recorded=false with a reason instead of failing the turn.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": {"type": "string", "description": "Registered project code that owns the skill card."},
                    "namespace": {"type": "string", "description": "Namespace code that owns the skill card."},
                    "skill_card_id": {
                        "type": "string",
                        "description": "UUID of the skill card whose trigger matched."
                    },
                    "trigger_input": {
                        "type": "string",
                        "description": "Short description of the task/context that matched the trigger."
                    },
                    "matched": {
                        "type": "boolean",
                        "description": "true if the trigger matched, false if it was considered but did not match."
                    },
                    "summary": {
                        "type": "string",
                        "description": "Optional one-line summary of why the trigger matched."
                    },
                    "thread_id": {
                        "type": "string",
                        "description": "Optional thread/session identifier recorded as message ref basis."
                    }
                },
                "required": ["project", "namespace", "skill_card_id", "trigger_input", "matched"],
                "additionalProperties": false
            },
            "annotations": {
                "title": "Skill Record Trigger",
                "readOnlyHint": false,
                "destructiveHint": false,
                "idempotentHint": false,
                "openWorldHint": false
            }
        }),
        json!({
            "name": "amai_skill_record_outcome",
            "description": "Record the outcome of applying a skill card to real work. This is what closes the learning loop: the evaluator promotes/demotes skills based on these outcomes. Call after finishing work where you followed a skill card. Fail-open: returns recorded=false with a reason instead of failing the turn.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": {"type": "string", "description": "Registered project code that owns the skill card."},
                    "namespace": {"type": "string", "description": "Namespace code that owns the skill card."},
                    "skill_card_id": {
                        "type": "string",
                        "description": "UUID of the skill card that was applied."
                    },
                    "outcome": {
                        "type": "string",
                        "enum": ["success", "failure", "partial"],
                        "description": "How the work went after applying the skill."
                    },
                    "mode": {
                        "type": "string",
                        "enum": ["trial", "verified"],
                        "description": "Application mode. 'verified' = the card is verified and you reused it; 'trial' = you tried a not-yet-verified card. Default: 'verified'."
                    },
                    "task_label": {
                        "type": "string",
                        "description": "Short label of the task where the skill was applied."
                    },
                    "summary": {
                        "type": "string",
                        "description": "Optional one-line summary of what happened."
                    },
                    "thread_id": {
                        "type": "string",
                        "description": "Optional thread/session identifier recorded as message ref basis."
                    },
                    "runtime": {
                        "type": "string",
                        "description": "Runtime applying the skill (e.g. 'hermes', 'codex'). Required when the card declares runtime constraints."
                    },
                    "context": {
                        "type": "string",
                        "description": "Context in which the skill is applied (e.g. 'continuity'). Required when the card declares context constraints."
                    }
                },
                "required": ["project", "namespace", "skill_card_id", "outcome"],
                "additionalProperties": false
            },
            "annotations": {
                "title": "Skill Record Outcome",
                "readOnlyHint": false,
                "destructiveHint": false,
                "idempotentHint": false,
                "openWorldHint": false
            }
        }),
        json!({
            "name": "amai_skill_review",
            "description": "Build the full review payload for a skill card: card data, evidence, trigger matches, trial runs, evals and reuse logs. Use before relying on a skill or before recording a negative outcome.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": {"type": "string", "description": "Registered project code that owns the skill card."},
                    "namespace": {"type": "string", "description": "Namespace code that owns the skill card."},
                    "skill_card_id": {
                        "type": "string",
                        "description": "UUID of the skill card to review."
                    }
                },
                "required": ["project", "namespace", "skill_card_id"],
                "additionalProperties": false
            },
            "annotations": {
                "title": "Skill Review",
                "readOnlyHint": true,
                "destructiveHint": false,
                "idempotentHint": true,
                "openWorldHint": false
            }
        }),
    ]
}

fn prompt_definitions() -> Vec<Value> {
    vec![
        json!({
            "name": "amai-onboarding",
            "description": "Explain how to use Amai safely without mixing projects.",
            "arguments": []
        }),
        json!({
            "name": "amai-continuity-startup",
            "description": "Guide the model to request a project-scoped continuity startup pack before substantive work. Project may be omitted to auto-detect from cwd.",
            "arguments": [
                {
                    "name": "project",
                    "description": "Optional registered project code. Omit to auto-detect from cwd via bound repo_root.",
                    "required": false
                },
                {
                    "name": "repo_root",
                    "description": "Optional canonical project repo root. Omit to auto-detect from cwd.",
                    "required": false
                },
                {
                    "name": "namespace",
                    "description": "Optional continuity namespace code. Defaults to continuity.",
                    "required": false
                }
            ]
        }),
        json!({
            "name": "amai-context-pack",
            "description": "Guide the model to request a project-scoped context pack from Amai.",
            "arguments": [
                {
                    "name": "project",
                    "description": "Registered project code to inspect.",
                    "required": true
                },
                {
                    "name": "query",
                    "description": "What the model wants to find inside the project.",
                    "required": true
                },
                {
                    "name": "namespace",
                    "description": "Optional namespace code. Defaults to default.",
                    "required": false
                },
                {
                    "name": "retrieval_mode",
                    "description": "Optional retrieval mode override.",
                    "required": false
                }
            ]
        }),
    ]
}

fn prompt_result(params: Value) -> McpToolResult<Value> {
    let name = params["name"]
        .as_str()
        .ok_or_else(|| McpError::invalid_params("prompts/get requires a prompt name"))?;
    let arguments = params["arguments"].as_object().cloned().unwrap_or_default();
    let result = match name {
        "amai-onboarding" => json!({
            "description": "How to use Amai without mixing project context.",
            "messages": [{
                "role": "assistant",
                "content": {
                    "type": "text",
                    "text": server_instructions()
                }
            }]
        }),
        "amai-continuity-startup" => {
            let project = arguments
                .get("project")
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty());
            let repo_root = arguments
                .get("repo_root")
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty());
            let namespace = arguments
                .get("namespace")
                .and_then(Value::as_str)
                .unwrap_or("continuity");
            json!({
                "description": "Prompt for calling Amai continuity-startup correctly.",
                "messages": [{
                    "role": "assistant",
                    "content": {
                        "type": "text",
                        "text": continuity_startup_guidance_text(project, repo_root, namespace)
                    }
                }]
            })
        }
        "amai-context-pack" => {
            let project = required_prompt_arg(&arguments, "project")?;
            let query = required_prompt_arg(&arguments, "query")?;
            let namespace = arguments
                .get("namespace")
                .and_then(Value::as_str)
                .unwrap_or("default");
            let retrieval_mode = arguments
                .get("retrieval_mode")
                .and_then(Value::as_str)
                .unwrap_or("local_strict");
            json!({
                "description": "Prompt for calling Amai context-pack retrieval correctly.",
                "messages": [{
                    "role": "assistant",
                    "content": {
                        "type": "text",
                        "text": format!(
                            "Use Amai to collect a project-scoped context pack. Project: {project}. Namespace: {namespace}. Query: {query}. Retrieval mode: {retrieval_mode}. Prefer local_strict unless the task explicitly requires a related-project lookup."
                        )
                    }
                }]
            })
        }
        other => return Err(McpError::prompt_not_found(other)),
    };
    Ok(result)
}

fn context_pack_input_schema(include_persist: bool) -> Value {
    let mut properties = serde_json::Map::from_iter([
        (
            "project".to_string(),
            json!({
                "type": "string",
                "description": "Registered project code."
            }),
        ),
        (
            "namespace".to_string(),
            json!({
                "type": "string",
                "default": "default"
            }),
        ),
        (
            "query".to_string(),
            json!({
                "type": "string",
                "description": "Question or lookup string for retrieval."
            }),
        ),
        (
            "retrieval_mode".to_string(),
            json!({
                "type": ["string", "null"],
                "enum": ["local_strict", "local_plus_related", "explicit_foreign", "audit_global", null]
            }),
        ),
        (
            "disable_cache".to_string(),
            json!({
                "type": "boolean",
                "default": false
            }),
        ),
        (
            "limit_documents".to_string(),
            json!({
                "type": "integer",
                "minimum": 1,
                "default": 5
            }),
        ),
        (
            "limit_symbols".to_string(),
            json!({
                "type": "integer",
                "minimum": 1,
                "default": 8
            }),
        ),
        (
            "limit_chunks".to_string(),
            json!({
                "type": "integer",
                "minimum": 1,
                "default": 8
            }),
        ),
        (
            "limit_semantic_chunks".to_string(),
            json!({
                "type": "integer",
                "minimum": 1,
                "default": 8
            }),
        ),
        (
            "at_epoch_ms".to_string(),
            json!({
                "type": ["integer", "null"],
                "description": "Optional epoch-ms timestamp to resolve temporal truth at an exact time."
            }),
        ),
        (
            "delivery_source_kind".to_string(),
            json!({
                "type": "string",
                "default": "live_context_pack",
                "description": "Internal context-pack delivery origin tag; callers normally omit this field."
            }),
        ),
    ]);
    if include_persist {
        properties.insert(
            "persist".to_string(),
            json!({
                "type": "boolean",
                "default": true
            }),
        );
    }
    Value::Object(serde_json::Map::from_iter([
        ("type".to_string(), Value::String("object".to_string())),
        ("properties".to_string(), Value::Object(properties)),
        ("required".to_string(), json!(["project", "query"])),
        ("additionalProperties".to_string(), Value::Bool(false)),
    ]))
}

fn continuity_startup_input_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "project": {
                "type": ["string", "null"],
                "description": "Optional registered project code. Omit to auto-detect the current project from cwd; fails closed if unbound or ambiguous."
            },
            "repo_root": {
                "type": ["string", "null"],
                "description": "Optional repo root path used to resolve the registered project binding. Omit to auto-detect from cwd."
            },
            "namespace": {
                "type": "string",
                "default": "continuity",
                "description": "Continuity namespace code."
            },
            "delivery_source_kind": {
                "type": "string",
                "default": "live_continuity_startup",
                "description": "Internal continuity delivery origin tag; callers normally omit this field."
            }
        },
        "additionalProperties": false
    })
}

fn continuity_handoff_input_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "project": {
                "type": "string",
                "description": "Registered project code."
            },
            "namespace": {
                "type": "string",
                "default": "continuity",
                "description": "Continuity namespace code."
            },
            "headline": {
                "type": "string",
                "description": "Compact handoff headline."
            },
            "next_step": {
                "type": "string",
                "description": "The next concrete step for the following turn."
            },
            "details": {
                "type": ["string", "null"],
                "description": "Optional extra handoff details. For a competing active-line promotion, include a line like `promotion_contract: user_redirect`, `promotion_contract: operator_redirect`, or `promotion_contract: resume_required_return_task`; `user_redirect` requires trusted user provenance such as AMAI_USER_REDIRECT_PROVENANCE from the launcher, and `operator_redirect` requires trusted operator provenance such as AMAI_OPERATOR_REDIRECT_PROVENANCE from the launcher. Side-agent and critic work must use a distinct AMAI_AGENT_SCOPE instead."
            },
            "resolved_headlines": {
                "type": "array",
                "items": { "type": "string" },
                "description": "Optional headlines to mark as resolved in the same handoff."
            },
            "resolved_task_ids": {
                "type": "array",
                "items": { "type": "string" },
                "description": "Optional stable task ids to mark as resolved in the same handoff."
            },
            "resolve_current_goal": {
                "type": "boolean",
                "default": false,
                "description": "When true, resolve the current active goal while writing this handoff."
            },
            "promote_active_workline": {
                "type": "boolean",
                "default": false,
                "description": "Required when a same-thread same-scope handoff intentionally replaces the current active workline, but not sufficient by itself: competing promotions also require a valid promotion_contract in details. Do not use this for side-agent or critic work."
            }
        },
        "required": ["project", "headline", "next_step"],
        "additionalProperties": false
    })
}

fn stack_preflight_input_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "profile": {
                "type": "string",
                "default": "default",
                "description": "Deployment profile code from config/deployment_profiles.toml."
            }
        },
        "additionalProperties": false
    })
}

fn memory_matrix_input_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "matrix": {
                "type": "string",
                "default": "letta_memory_local",
                "description": "Measured memory matrix code from config/memory_task_matrix.toml."
            },
            "project_prefix": {
                "type": "string",
                "default": "memory_eval",
                "description": "Project-code prefix used for synthetic evaluation projects."
            },
            "min_success_rate": {
                "type": ["number", "null"],
                "minimum": 0.0,
                "maximum": 1.0
            },
            "min_mean_score": {
                "type": ["number", "null"],
                "minimum": 0.0,
                "maximum": 1.0
            },
            "max_p95_ms": {
                "type": ["number", "null"],
                "minimum": 0.0
            }
        },
        "additionalProperties": false
    })
}

fn tool_result(text: String, structured_content: Value) -> Value {
    json!({
        "content": [{
            "type": "text",
            "text": text
        }],
        "structuredContent": structured_content
    })
}

async fn write_message<W: AsyncWriteExt + Unpin>(writer: &mut W, message: &Value) -> Result<()> {
    let data = serde_json::to_vec(message).context("failed to serialize JSON-RPC message")?;
    writer
        .write_all(&data)
        .await
        .context("failed to write JSON-RPC message")?;
    writer
        .write_all(b"\n")
        .await
        .context("failed to write JSON-RPC newline")?;
    writer
        .flush()
        .await
        .context("failed to flush JSON-RPC writer")
}

async fn read_jsonrpc_line<R>(reader: &mut R) -> Result<Option<String>>
where
    R: AsyncBufRead + Unpin,
{
    let mut limited = reader.take((MCP_MAX_MESSAGE_BYTES + 1) as u64);
    let mut buffer = Vec::new();
    let bytes_read = limited
        .read_until(b'\n', &mut buffer)
        .await
        .context("failed to read MCP input line")?;
    if bytes_read == 0 {
        return Ok(None);
    }
    let terminated_by_newline = matches!(buffer.last(), Some(b'\n'));
    if bytes_read > MCP_MAX_MESSAGE_BYTES && !terminated_by_newline {
        return Err(anyhow!(
            "MCP input line exceeded {} bytes",
            MCP_MAX_MESSAGE_BYTES
        ));
    }
    if terminated_by_newline {
        buffer.pop();
        if matches!(buffer.last(), Some(b'\r')) {
            buffer.pop();
        }
    }
    String::from_utf8(buffer)
        .map(Some)
        .context("failed to decode MCP input line as UTF-8")
}

fn parse_arguments<T>(value: Option<Value>) -> McpToolResult<T>
where
    T: DeserializeOwned + Default,
{
    match value {
        Some(value) => serde_json::from_value(value).map_err(|error| {
            McpError::invalid_params(format!("failed to decode tool arguments: {error}"))
        }),
        None => Ok(T::default()),
    }
}

fn normalized_server_name(raw: &str) -> Result<String> {
    let server_name = raw.trim();
    if server_name.is_empty() {
        return Err(anyhow!("MCP server name must not be empty"));
    }
    if server_name.chars().any(char::is_control) {
        return Err(anyhow!(
            "MCP server name must not contain control characters"
        ));
    }
    Ok(server_name.to_string())
}

fn render_client_config(args: &McpConfigArgs) -> Result<String> {
    let client = args.client.trim().to_ascii_lowercase();
    let repo_root = args.cwd.clone().unwrap_or(discover_repo_root()?);
    let project_root = args
        .project_root
        .clone()
        .unwrap_or_else(|| repo_root.clone());
    let cwd = repo_root.display().to_string();
    let project_root = project_root.display().to_string();
    let agent_code = memory_principal_code_for_client(&client, &repo_root)?;
    let mut launcher = resolve_launcher(
        &repo_root,
        &args.launcher_platform,
        args.command.as_deref(),
        args.ssh_destination.as_deref(),
        args.remote_repo_root.as_deref(),
    )?;
    if args.ssh_destination.is_some() {
        if let Some(remote_command) = launcher.args.get_mut(1) {
            let suffix = " && ./scripts/run_mcp_stdio.sh";
            if let Some(prefix) = remote_command.strip_suffix(suffix) {
                *remote_command = format!(
                    "{prefix} && AMAI_AGENT_CODE={} ./scripts/run_mcp_stdio.sh",
                    shell_escape_single_quotes(&agent_code)
                );
            }
        }
    }
    let server_name = normalized_server_name(&args.server_name)?;

    match config_shape_for_client(&client)? {
        ConfigShape::GenericJson => serde_json::to_string_pretty(&json!({
            "name": server_name,
            "transport": "stdio",
            "command": launcher.command,
            "args": launcher.args,
            "cwd": cwd,
            "env": { "AMAI_AGENT_CODE": agent_code, "AMAI_PROJECT_ROOT": project_root }
        }))
        .context("failed to render generic MCP config"),
        ConfigShape::VscodeJson => serde_json::to_string_pretty(&json!({
            "servers": {
                server_name: {
                    "type": "stdio",
                    "command": launcher.command,
                    "args": launcher.args,
                    "cwd": cwd,
                    "env": { "AMAI_AGENT_CODE": agent_code, "AMAI_PROJECT_ROOT": project_root }
                }
            }
        }))
        .context("failed to render VS Code MCP config"),
        ConfigShape::McpServersJson => serde_json::to_string_pretty(&json!({
            "mcpServers": {
                server_name: {
                    "command": launcher.command,
                    "args": launcher.args,
                    "cwd": cwd,
                    "env": { "AMAI_AGENT_CODE": agent_code, "AMAI_PROJECT_ROOT": project_root }
                }
            }
        }))
        .context("failed to render MCP config"),
        ConfigShape::OpenClawJson => serde_json::to_string_pretty(&json!({
            "mcp": {
                "servers": {
                    server_name: {
                        "command": launcher.command,
                        "args": launcher.args,
                        "cwd": cwd,
                        "env": { "AMAI_AGENT_CODE": agent_code, "AMAI_PROJECT_ROOT": project_root }
                    }
                }
            }
        }))
        .context("failed to render OpenClaw MCP config"),
        ConfigShape::OpenCodeJson => serde_json::to_string_pretty(&json!({
            "mcp": {
                server_name: {
                    "type": "local",
                    "command": std::iter::once(launcher.command)
                        .chain(launcher.args)
                        .collect::<Vec<_>>(),
                    "environment": {
                        "AMAI_PROJECT_ROOT": project_root,
                        "AMAI_AGENT_CODE": agent_code
                    },
                    "enabled": true
                }
            }
        }))
        .context("failed to render OpenCode MCP config"),
        ConfigShape::CodexToml => {
            let mut server_table = toml::map::Map::new();
            server_table.insert("command".to_string(), toml::Value::String(launcher.command));
            server_table.insert(
                "args".to_string(),
                toml::Value::Array(launcher.args.into_iter().map(toml::Value::String).collect()),
            );
            let mut env_table = toml::map::Map::new();
            env_table.insert(
                "AMAI_AGENT_CODE".to_string(),
                toml::Value::String(agent_code),
            );
            env_table.insert(
                "AMAI_PROJECT_ROOT".to_string(),
                toml::Value::String(project_root),
            );
            server_table.insert("env".to_string(), toml::Value::Table(env_table));

            let mut mcp_servers = toml::map::Map::new();
            mcp_servers.insert(server_name, toml::Value::Table(server_table));

            let mut root = toml::map::Map::new();
            root.insert("mcp_servers".to_string(), toml::Value::Table(mcp_servers));

            toml::to_string_pretty(&toml::Value::Table(root))
                .context("failed to render Codex TOML config")
        }
        ConfigShape::HermesYaml => Ok(render_hermes_yaml_config(
            &server_name,
            &launcher.command,
            &launcher.args,
            &agent_code,
            &project_root,
        )),
    }
}

fn memory_principal_code_for_client(client: &str, repo_root: &Path) -> Result<String> {
    let client = client.trim().to_ascii_lowercase();
    let manifest_path = repo_root.join("config/client_targets.toml");
    let configured = if manifest_path.is_file() {
        let content = std::fs::read_to_string(&manifest_path)
            .with_context(|| format!("failed to read {}", manifest_path.display()))?;
        let manifest: toml::Value = toml::from_str(&content)
            .context("failed to parse config/client_targets.toml for MCP principal")?;
        manifest
            .get("clients")
            .and_then(|clients| clients.get(&client))
            .and_then(|target| target.get("agent_code"))
            .and_then(toml::Value::as_str)
            .map(str::trim)
            .filter(|code| !code.is_empty())
            .map(ToString::to_string)
    } else {
        None
    };
    let code = configured.unwrap_or_else(|| format!("amai-mcp-v1-{client}"));
    postgres::validate_memory_principal_code(&code).with_context(|| {
        format!("invalid configured MCP memory principal code for client {client}")
    })
}

#[derive(Clone, Copy)]
enum ConfigShape {
    GenericJson,
    VscodeJson,
    McpServersJson,
    OpenClawJson,
    OpenCodeJson,
    CodexToml,
    HermesYaml,
}

fn config_shape_for_client(client: &str) -> Result<ConfigShape> {
    match client.trim().to_ascii_lowercase().as_str() {
        "generic" => Ok(ConfigShape::GenericJson),
        "vscode" => Ok(ConfigShape::VscodeJson),
        "cursor" | "claude-desktop" | "claude-code" | "kimi-code" | "continue" | "cline" => {
            Ok(ConfigShape::McpServersJson)
        }
        "openclaw" => Ok(ConfigShape::OpenClawJson),
        "opencode" => Ok(ConfigShape::OpenCodeJson),
        "codex" => Ok(ConfigShape::CodexToml),
        "hermes" => Ok(ConfigShape::HermesYaml),
        other => Err(anyhow!(
            "unsupported MCP client config target: {other}; use generic|vscode|cursor|claude-desktop|claude-code|codex|hermes|openclaw|opencode|kimi-code|continue|cline"
        )),
    }
}

#[derive(Clone)]
struct LauncherCommand {
    command: String,
    args: Vec<String>,
}

fn resolve_launcher(
    repo_root: &Path,
    launcher_platform: &str,
    explicit_command: Option<&str>,
    ssh_destination: Option<&str>,
    remote_repo_root: Option<&Path>,
) -> Result<LauncherCommand> {
    if explicit_command.is_some() && ssh_destination.is_some() {
        return Err(anyhow!(
            "--command cannot be combined with --ssh-destination; the remote launcher must be generated so its principal environment is preserved"
        ));
    }
    if let Some(command) = explicit_command {
        return Ok(LauncherCommand {
            command: command.to_string(),
            args: Vec::new(),
        });
    }

    if let Some(destination) = ssh_destination {
        let remote_repo_root = remote_repo_root.ok_or_else(|| {
            anyhow!("--remote-repo-root is required when --ssh-destination is used")
        })?;
        let remote_command = format!(
            "cd {} && ./scripts/run_mcp_stdio.sh",
            shell_escape_single_quotes(&remote_repo_root.display().to_string())
        );
        return Ok(LauncherCommand {
            command: "ssh".to_string(),
            args: vec![destination.to_string(), remote_command],
        });
    }

    let normalized = normalize_launcher_platform(launcher_platform)?;
    match normalized.as_str() {
        "linux" | "macos" => Ok(LauncherCommand {
            command: repo_root
                .join("scripts/run_mcp_stdio.sh")
                .display()
                .to_string(),
            args: Vec::new(),
        }),
        "windows-cmd" => Ok(LauncherCommand {
            command: windows_path(&repo_root.join("scripts/run_mcp_stdio.cmd")),
            args: Vec::new(),
        }),
        "windows-powershell" => Ok(LauncherCommand {
            command: "powershell.exe".to_string(),
            args: vec![
                "-ExecutionPolicy".to_string(),
                "Bypass".to_string(),
                "-File".to_string(),
                windows_path(&repo_root.join("scripts/run_mcp_stdio.ps1")),
            ],
        }),
        other => Err(anyhow!("unsupported launcher platform: {other}")),
    }
}

fn normalize_launcher_platform(input: &str) -> Result<String> {
    let platform = input.trim().to_ascii_lowercase();
    if platform == "auto" {
        if cfg!(target_os = "windows") {
            return Ok("windows-powershell".to_string());
        }
        if cfg!(target_os = "macos") {
            return Ok("macos".to_string());
        }
        return Ok("linux".to_string());
    }

    match platform.as_str() {
        "linux" | "macos" | "windows-cmd" | "windows-powershell" => Ok(platform),
        other => Err(anyhow!(
            "unsupported launcher platform: {other}; use auto|linux|macos|windows-cmd|windows-powershell"
        )),
    }
}

fn windows_path(path: &std::path::Path) -> String {
    path.display().to_string().replace('/', "\\")
}

fn shell_escape_single_quotes(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len() + 2);
    escaped.push('\'');
    for ch in value.chars() {
        if ch == '\'' {
            escaped.push_str("'\"'\"'");
        } else {
            escaped.push(ch);
        }
    }
    escaped.push('\'');
    escaped
}

fn openclaw_cli_base_command(config_path: &Path) -> std::process::Command {
    let binary = discover_openclaw_cli_binary().unwrap_or_else(|| PathBuf::from("openclaw"));
    let mut command = std::process::Command::new(binary);
    command.env("OPENCLAW_CONFIG_PATH", config_path);
    command.env("OPENCLAW_HIDE_BANNER", "1");
    command
}

fn discover_openclaw_cli_binary_in_home(home: &Path) -> Option<PathBuf> {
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

fn discover_openclaw_cli_binary() -> Option<PathBuf> {
    if std::process::Command::new("sh")
        .arg("-c")
        .arg("command -v openclaw >/dev/null 2>&1")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
    {
        return Some(PathBuf::from("openclaw"));
    }
    env::var_os("HOME")
        .map(PathBuf::from)
        .and_then(|home| discover_openclaw_cli_binary_in_home(&home))
}

fn openclaw_cli_command_missing(error: &anyhow::Error) -> bool {
    error.chain().any(|cause| {
        cause
            .downcast_ref::<std::io::Error>()
            .is_some_and(|io_error| io_error.kind() == std::io::ErrorKind::NotFound)
    })
}

fn openclaw_cli_size_drop_rejected(error: &anyhow::Error) -> bool {
    let message = error.to_string();
    message.contains("Config write rejected:") && message.contains("size-drop:")
}

fn openclaw_cli_set_server(config_path: &Path, server_name: &str, rendered: &str) -> Result<()> {
    let rendered_json: Value =
        serde_json::from_str(rendered).context("failed to parse rendered OpenClaw MCP config")?;
    let server = nested_json_server(&rendered_json, &["mcp", "servers"], server_name)?
        .cloned()
        .ok_or_else(|| anyhow!("rendered OpenClaw config is missing server {server_name}"))?;
    let server_json =
        serde_json::to_string(&server).context("failed to serialize OpenClaw server payload")?;
    let output = openclaw_cli_base_command(config_path)
        .arg("mcp")
        .arg("set")
        .arg(server_name)
        .arg(server_json)
        .output()
        .with_context(|| "failed to run openclaw mcp set")?;
    if output.status.success() {
        return Ok(());
    }
    Err(anyhow!(
        "openclaw mcp set failed: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    ))
}

fn openclaw_cli_server_exists(config_path: &Path, server_name: &str) -> Result<bool> {
    let output = openclaw_cli_base_command(config_path)
        .arg("mcp")
        .arg("show")
        .arg(server_name)
        .arg("--json")
        .output()
        .with_context(|| "failed to run openclaw mcp show")?;
    if output.status.success() {
        return Ok(true);
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    if stderr.contains("No MCP server named") || stdout.contains("No MCP server named") {
        return Ok(false);
    }
    let detail = if stderr.trim().is_empty() {
        stdout.trim().to_string()
    } else {
        stderr.trim().to_string()
    };
    Err(anyhow!("openclaw mcp show failed: {}", detail))
}

fn remove_openclaw_server_via_cli(
    config_path: &Path,
    server_name: &str,
) -> Result<(String, bool, bool)> {
    let exists_before = openclaw_cli_server_exists(config_path, server_name)?;
    if !exists_before {
        let existing = fs::read_to_string(config_path)
            .with_context(|| format!("failed to read {}", config_path.display()))?;
        return Ok((existing, false, false));
    }
    let output = openclaw_cli_base_command(config_path)
        .arg("mcp")
        .arg("unset")
        .arg(server_name)
        .output()
        .with_context(|| "failed to run openclaw mcp unset")?;
    if !output.status.success() {
        return Err(anyhow!(
            "openclaw mcp unset failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let updated = fs::read_to_string(config_path)
        .with_context(|| format!("failed to read {}", config_path.display()))?;
    let is_empty = serde_json::from_str::<Value>(&updated)
        .ok()
        .is_some_and(|value| value == json!({}));
    Ok((updated, true, is_empty))
}

fn parse_openclaw_json_config(existing: &str) -> Result<Value> {
    match serde_json::from_str(existing) {
        Ok(value) => Ok(value),
        Err(json_error) => {
            let normalized = normalize_openclaw_json5_subset(existing)?;
            serde_json::from_str(&normalized).with_context(|| {
                format!(
                    "failed to parse OpenClaw config as JSON or supported JSON5 subset; json error: {json_error}"
                )
            })
        }
    }
}

fn normalize_openclaw_json5_subset(input: &str) -> Result<String> {
    let no_comments = strip_json5_line_comments(input);
    let double_quoted = convert_single_quoted_json5_strings(&no_comments)?;
    let quoted_keys = quote_json5_unquoted_object_keys(&double_quoted);
    Ok(remove_json5_trailing_commas(&quoted_keys))
}

fn strip_json5_line_comments(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    let mut quote: Option<char> = None;
    let mut escaped = false;
    while let Some(ch) = chars.next() {
        if let Some(active_quote) = quote {
            output.push(ch);
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == active_quote {
                quote = None;
            }
            continue;
        }
        if ch == '"' || ch == '\'' {
            quote = Some(ch);
            output.push(ch);
            continue;
        }
        if ch == '/' && chars.peek() == Some(&'/') {
            let _ = chars.next();
            for next in chars.by_ref() {
                if next == '\n' {
                    output.push('\n');
                    break;
                }
            }
            continue;
        }
        output.push(ch);
    }
    output
}

fn convert_single_quoted_json5_strings(input: &str) -> Result<String> {
    let mut output = String::with_capacity(input.len());
    let chars = input.chars().collect::<Vec<_>>();
    let mut index = 0;
    while index < chars.len() {
        match chars[index] {
            '"' => {
                output.push('"');
                index += 1;
                let mut escaped = false;
                while index < chars.len() {
                    let ch = chars[index];
                    output.push(ch);
                    index += 1;
                    if escaped {
                        escaped = false;
                    } else if ch == '\\' {
                        escaped = true;
                    } else if ch == '"' {
                        break;
                    }
                }
            }
            '\'' => {
                index += 1;
                let mut value = String::new();
                let mut closed = false;
                while index < chars.len() {
                    let ch = chars[index];
                    index += 1;
                    if ch == '\\' {
                        if index >= chars.len() {
                            value.push('\\');
                            break;
                        }
                        let escaped = chars[index];
                        index += 1;
                        match escaped {
                            '\'' => value.push('\''),
                            '"' => value.push('"'),
                            '\\' => value.push('\\'),
                            'n' => value.push('\n'),
                            'r' => value.push('\r'),
                            't' => value.push('\t'),
                            other => {
                                value.push('\\');
                                value.push(other);
                            }
                        }
                    } else if ch == '\'' {
                        closed = true;
                        break;
                    } else {
                        value.push(ch);
                    }
                }
                if !closed {
                    return Err(anyhow!(
                        "unterminated single-quoted string in OpenClaw config"
                    ));
                }
                output.push_str(
                    &serde_json::to_string(&value)
                        .context("failed to quote OpenClaw JSON5 string")?,
                );
            }
            ch => {
                output.push(ch);
                index += 1;
            }
        }
    }
    Ok(output)
}

fn quote_json5_unquoted_object_keys(input: &str) -> String {
    let chars = input.chars().collect::<Vec<_>>();
    let mut output = String::with_capacity(input.len());
    let mut index = 0;
    let mut expecting_key = false;
    while index < chars.len() {
        let ch = chars[index];
        if ch == '"' {
            output.push(ch);
            index += 1;
            let mut escaped = false;
            while index < chars.len() {
                let current = chars[index];
                output.push(current);
                index += 1;
                if escaped {
                    escaped = false;
                } else if current == '\\' {
                    escaped = true;
                } else if current == '"' {
                    break;
                }
            }
            expecting_key = false;
            continue;
        }
        if expecting_key {
            if ch.is_whitespace() {
                output.push(ch);
                index += 1;
                continue;
            }
            if ch == '}' {
                output.push(ch);
                expecting_key = false;
                index += 1;
                continue;
            }
            if is_json5_identifier_start(ch) {
                let start = index;
                index += 1;
                while index < chars.len() && is_json5_identifier_continue(chars[index]) {
                    index += 1;
                }
                let key = chars[start..index].iter().collect::<String>();
                let mut lookahead = index;
                let mut whitespace = String::new();
                while lookahead < chars.len() && chars[lookahead].is_whitespace() {
                    whitespace.push(chars[lookahead]);
                    lookahead += 1;
                }
                if lookahead < chars.len() && chars[lookahead] == ':' {
                    output.push_str(
                        &serde_json::to_string(&key).expect("serializing a string key cannot fail"),
                    );
                    output.push_str(&whitespace);
                    output.push(':');
                    index = lookahead + 1;
                    expecting_key = false;
                    continue;
                }
                output.push_str(&key);
                output.push_str(&whitespace);
                index = lookahead;
                expecting_key = false;
                continue;
            }
        }
        output.push(ch);
        expecting_key = ch == '{' || ch == ',';
        index += 1;
    }
    output
}

fn is_json5_identifier_start(ch: char) -> bool {
    ch == '_' || ch == '$' || ch.is_ascii_alphabetic()
}

fn is_json5_identifier_continue(ch: char) -> bool {
    is_json5_identifier_start(ch) || ch.is_ascii_digit() || ch == '-'
}

fn remove_json5_trailing_commas(input: &str) -> String {
    let chars = input.chars().collect::<Vec<_>>();
    let mut output = String::with_capacity(input.len());
    let mut index = 0;
    while index < chars.len() {
        let ch = chars[index];
        if ch == '"' {
            output.push(ch);
            index += 1;
            let mut escaped = false;
            while index < chars.len() {
                let current = chars[index];
                output.push(current);
                index += 1;
                if escaped {
                    escaped = false;
                } else if current == '\\' {
                    escaped = true;
                } else if current == '"' {
                    break;
                }
            }
            continue;
        }
        if ch == ',' {
            let mut lookahead = index + 1;
            while lookahead < chars.len() && chars[lookahead].is_whitespace() {
                lookahead += 1;
            }
            if lookahead < chars.len() && matches!(chars[lookahead], '}' | ']') {
                index += 1;
                continue;
            }
        }
        output.push(ch);
        index += 1;
    }
    output
}

fn merge_openclaw_json_config(existing: &str, rendered: &str, server_name: &str) -> Result<String> {
    let mut existing_value = parse_openclaw_json_config(existing)?;
    let rendered_value: Value =
        serde_json::from_str(rendered).context("failed to parse rendered OpenClaw MCP config")?;
    let server = nested_json_server(&rendered_value, &["mcp", "servers"], server_name)?
        .cloned()
        .ok_or_else(|| anyhow!("rendered OpenClaw config is missing server {server_name}"))?;
    let root = existing_value
        .as_object_mut()
        .ok_or_else(|| anyhow!("OpenClaw config root must be an object"))?;
    let mcp = root.entry("mcp".to_string()).or_insert_with(|| json!({}));
    let mcp_object = mcp
        .as_object_mut()
        .ok_or_else(|| anyhow!("OpenClaw config mcp field must be an object"))?;
    let servers = mcp_object
        .entry("servers".to_string())
        .or_insert_with(|| json!({}));
    let servers_object = servers
        .as_object_mut()
        .ok_or_else(|| anyhow!("OpenClaw config mcp.servers field must be an object"))?;
    servers_object.insert(server_name.to_string(), server);
    serde_json::to_string_pretty(&existing_value).context("failed to serialize OpenClaw config")
}

fn openclaw_json_server_exists_in_file(existing: &str, server_name: &str) -> Result<bool> {
    let value = parse_openclaw_json_config(existing)?;
    Ok(nested_json_server(&value, &["mcp", "servers"], server_name)?.is_some())
}

fn remove_openclaw_server_from_file(
    existing: &str,
    server_name: &str,
) -> Result<(String, bool, bool)> {
    let mut value = parse_openclaw_json_config(existing)?;
    let Some(root) = value.as_object_mut() else {
        return Err(anyhow!("OpenClaw config root must be an object"));
    };
    let removed = root
        .get_mut("mcp")
        .and_then(Value::as_object_mut)
        .map(|mcp| {
            let removed = mcp
                .get_mut("servers")
                .and_then(Value::as_object_mut)
                .and_then(|servers| servers.remove(server_name))
                .is_some();
            let servers_empty = mcp
                .get("servers")
                .and_then(Value::as_object)
                .is_some_and(|servers| servers.is_empty());
            if servers_empty {
                mcp.remove("servers");
            }
            removed
        })
        .unwrap_or(false);
    let mcp_empty = root
        .get("mcp")
        .and_then(Value::as_object)
        .is_some_and(|mcp| mcp.is_empty());
    if mcp_empty {
        root.remove("mcp");
    }
    let is_empty = value == json!({});
    let updated = serde_json::to_string_pretty(&value)
        .context("failed to serialize OpenClaw config after removal")?;
    Ok((updated, removed, is_empty))
}

fn merge_existing_config(
    shape: ConfigShape,
    args: &McpConfigArgs,
    rendered: &str,
    output: &PathBuf,
) -> Result<String> {
    if !output.is_file() {
        return Ok(rendered.to_string());
    }

    let existing = fs::read_to_string(output)
        .with_context(|| format!("failed to read {}", output.display()))?;
    match shape {
        ConfigShape::GenericJson => merge_generic_json_config(&existing, rendered),
        ConfigShape::VscodeJson => merge_json_server(
            &existing,
            rendered,
            "servers",
            &normalized_server_name(&args.server_name)?,
        ),
        ConfigShape::McpServersJson => merge_json_server(
            &existing,
            rendered,
            "mcpServers",
            &normalized_server_name(&args.server_name)?,
        ),
        ConfigShape::OpenClawJson => merge_openclaw_json_config(
            &existing,
            rendered,
            &normalized_server_name(&args.server_name)?,
        ),
        ConfigShape::OpenCodeJson => merge_json_server(
            &existing,
            rendered,
            "mcp",
            &normalized_server_name(&args.server_name)?,
        ),
        ConfigShape::CodexToml => merge_toml_server(
            &existing,
            rendered,
            &normalized_server_name(&args.server_name)?,
        ),
        ConfigShape::HermesYaml => merge_yaml_server(
            &existing,
            rendered,
            "mcp_servers",
            &normalized_server_name(&args.server_name)?,
        ),
    }
}

fn merge_generic_json_config(existing: &str, rendered: &str) -> Result<String> {
    let mut existing_json: Value = serde_json::from_str(existing)
        .context("failed to parse existing generic MCP JSON config")?;
    let rendered_json: Value = serde_json::from_str(rendered)
        .context("failed to parse rendered generic MCP JSON config")?;
    let root = existing_json
        .as_object_mut()
        .ok_or_else(|| anyhow!("existing generic MCP JSON config is not an object"))?;
    let rendered_root = rendered_json
        .as_object()
        .ok_or_else(|| anyhow!("rendered generic MCP JSON config is not an object"))?;
    for (key, value) in rendered_root {
        root.insert(key.clone(), value.clone());
    }
    serde_json::to_string_pretty(&existing_json)
        .context("failed to serialize merged generic MCP JSON config")
}

fn generic_json_server_exists(existing: &str, server_name: &str) -> Result<bool> {
    let existing_json: Value = serde_json::from_str(existing)
        .context("failed to parse existing generic MCP JSON config")?;
    Ok(existing_json
        .get("name")
        .and_then(Value::as_str)
        .is_some_and(|value| value == server_name))
}

fn remove_generic_json_server(existing: &str, server_name: &str) -> Result<(String, bool, bool)> {
    let mut existing_json: Value = serde_json::from_str(existing)
        .context("failed to parse existing generic MCP JSON config")?;
    let root = existing_json
        .as_object_mut()
        .ok_or_else(|| anyhow!("existing generic MCP JSON config is not an object"))?;
    if root.get("name").and_then(Value::as_str) != Some(server_name) {
        return Ok((existing.to_string(), false, false));
    }
    for key in ["name", "transport", "command", "args", "cwd"] {
        root.remove(key);
    }
    let is_empty = root.is_empty() || existing_json == json!({});
    Ok((
        serde_json::to_string_pretty(&existing_json)
            .context("failed to serialize pruned generic MCP JSON config")?,
        true,
        is_empty,
    ))
}

fn merge_json_server(
    existing: &str,
    rendered: &str,
    top_level_key: &str,
    server_name: &str,
) -> Result<String> {
    let mut existing_json: Value =
        serde_json::from_str(existing).context("failed to parse existing MCP JSON config")?;
    let rendered_json: Value =
        serde_json::from_str(rendered).context("failed to parse rendered MCP JSON config")?;

    let new_server = rendered_json
        .get(top_level_key)
        .and_then(Value::as_object)
        .and_then(|servers| servers.get(server_name))
        .cloned()
        .ok_or_else(|| anyhow!("rendered MCP config is missing server {server_name}"))?;

    let root = existing_json
        .as_object_mut()
        .ok_or_else(|| anyhow!("existing MCP JSON config is not an object"))?;
    let server_map = root
        .entry(top_level_key.to_string())
        .or_insert_with(|| json!({}))
        .as_object_mut()
        .ok_or_else(|| anyhow!("existing MCP JSON server map {top_level_key} is not an object"))?;
    server_map.insert(server_name.to_string(), new_server);
    serde_json::to_string_pretty(&existing_json)
        .context("failed to serialize merged MCP JSON config")
}

fn json_server_exists(existing: &str, top_level_key: &str, server_name: &str) -> Result<bool> {
    let existing_json: Value =
        serde_json::from_str(existing).context("failed to parse existing MCP JSON config")?;
    Ok(existing_json
        .get(top_level_key)
        .and_then(Value::as_object)
        .map(|servers| servers.contains_key(server_name))
        .unwrap_or(false))
}

fn remove_json_server(
    existing: &str,
    top_level_key: &str,
    server_name: &str,
) -> Result<(String, bool, bool)> {
    let mut existing_json: Value =
        serde_json::from_str(existing).context("failed to parse existing MCP JSON config")?;
    let root = existing_json
        .as_object_mut()
        .ok_or_else(|| anyhow!("existing MCP JSON config is not an object"))?;
    let Some(server_map_value) = root.get_mut(top_level_key) else {
        return Ok((existing.to_string(), false, false));
    };
    let server_map = server_map_value
        .as_object_mut()
        .ok_or_else(|| anyhow!("existing MCP JSON server map {top_level_key} is not an object"))?;
    let removed = server_map.remove(server_name).is_some();
    let server_map_empty = server_map.is_empty();
    if server_map_empty {
        root.remove(top_level_key);
    }
    let is_empty = root.is_empty() || root.values().all(Value::is_null);
    Ok((
        serde_json::to_string_pretty(&existing_json)
            .context("failed to serialize pruned MCP JSON config")?,
        removed,
        is_empty || existing_json == json!({}),
    ))
}

fn nested_json_server<'a>(
    value: &'a Value,
    object_path: &[&str],
    server_name: &str,
) -> Result<Option<&'a Value>> {
    let mut current = value;
    for key in object_path {
        let Some(next) = current.get(*key) else {
            return Ok(None);
        };
        current = next;
    }
    let map = current
        .as_object()
        .ok_or_else(|| anyhow!("existing MCP JSON nested server map is not an object"))?;
    Ok(map.get(server_name))
}

fn merge_toml_server(existing: &str, rendered: &str, server_name: &str) -> Result<String> {
    let mut existing_value: toml::Value =
        toml::from_str(existing).context("failed to parse existing Codex TOML config")?;
    let rendered_value: toml::Value =
        toml::from_str(rendered).context("failed to parse rendered Codex TOML config")?;

    let new_server = rendered_value
        .get("mcp_servers")
        .and_then(toml::Value::as_table)
        .and_then(|table| table.get(server_name))
        .cloned()
        .ok_or_else(|| anyhow!("rendered Codex config is missing server {server_name}"))?;

    let root = existing_value
        .as_table_mut()
        .ok_or_else(|| anyhow!("existing Codex config is not a TOML table"))?;
    let server_map = root
        .entry("mcp_servers".to_string())
        .or_insert_with(|| toml::Value::Table(Default::default()))
        .as_table_mut()
        .ok_or_else(|| anyhow!("existing mcp_servers entry is not a TOML table"))?;
    server_map.insert(server_name.to_string(), new_server);
    toml::to_string_pretty(&existing_value).context("failed to serialize merged Codex TOML config")
}

fn toml_server_exists(existing: &str, server_name: &str) -> Result<bool> {
    let existing_value: toml::Value =
        toml::from_str(existing).context("failed to parse existing Codex TOML config")?;
    Ok(existing_value
        .get("mcp_servers")
        .and_then(toml::Value::as_table)
        .map(|table| table.contains_key(server_name))
        .unwrap_or(false))
}

fn remove_toml_server(existing: &str, server_name: &str) -> Result<(String, bool, bool)> {
    let mut existing_value: toml::Value =
        toml::from_str(existing).context("failed to parse existing Codex TOML config")?;
    let root = existing_value
        .as_table_mut()
        .ok_or_else(|| anyhow!("existing Codex config is not a TOML table"))?;
    let Some(mcp_servers_value) = root.get_mut("mcp_servers") else {
        return Ok((existing.to_string(), false, false));
    };
    let mcp_servers = mcp_servers_value
        .as_table_mut()
        .ok_or_else(|| anyhow!("existing mcp_servers entry is not a TOML table"))?;
    let removed = mcp_servers.remove(server_name).is_some();
    if mcp_servers.is_empty() {
        root.remove("mcp_servers");
    }
    let is_empty = root.is_empty();
    Ok((
        toml::to_string_pretty(&existing_value)
            .context("failed to serialize pruned Codex TOML config")?,
        removed,
        is_empty,
    ))
}

fn merge_yaml_server(
    existing: &str,
    rendered: &str,
    top_level_key: &str,
    server_name: &str,
) -> Result<String> {
    if top_level_key != "mcp_servers" {
        return Err(anyhow!(
            "unsupported Hermes YAML top-level key: {top_level_key}"
        ));
    }
    let (rendered_start, rendered_end) =
        find_yaml_server_block(rendered, top_level_key, server_name)
            .ok_or_else(|| anyhow!("rendered Hermes config is missing server {server_name}"))?;
    Ok(insert_or_replace_yaml_server(
        existing,
        top_level_key,
        server_name,
        &rendered[rendered_start..rendered_end],
    ))
}

fn yaml_server_exists(existing: &str, top_level_key: &str, server_name: &str) -> Result<bool> {
    if top_level_key != "mcp_servers" {
        return Err(anyhow!(
            "unsupported Hermes YAML top-level key: {top_level_key}"
        ));
    }
    Ok(find_yaml_server_block(existing, top_level_key, server_name).is_some())
}

fn remove_yaml_server(
    existing: &str,
    top_level_key: &str,
    server_name: &str,
) -> Result<(String, bool, bool)> {
    if top_level_key != "mcp_servers" {
        return Err(anyhow!(
            "unsupported Hermes YAML top-level key: {top_level_key}"
        ));
    }
    let Some((server_start, server_end)) =
        find_yaml_server_block(existing, top_level_key, server_name)
    else {
        return Ok((existing.to_string(), false, false));
    };
    let mut updated = format!("{}{}", &existing[..server_start], &existing[server_end..]);
    if let Some((section_start, section_end)) = find_yaml_section_bounds(&updated, top_level_key) {
        let section_body = &updated[section_start..section_end];
        if !yaml_section_has_servers(section_body) {
            updated = format!("{}{}", &updated[..section_start], &updated[section_end..]);
        }
    }
    let is_empty = yaml_document_is_effectively_empty(&updated);
    Ok((updated, true, is_empty))
}

fn render_hermes_yaml_config(
    server_name: &str,
    command: &str,
    args: &[String],
    agent_code: &str,
    project_root: &str,
) -> String {
    format!(
        "mcp_servers:\n{}",
        render_hermes_yaml_server_block_with_project_root(
            server_name,
            Some(command),
            args,
            Some(agent_code),
            Some(project_root),
        )
    )
}

fn render_hermes_yaml_server_block_with_project_root(
    server_name: &str,
    command: Option<&str>,
    args: &[String],
    agent_code: Option<&str>,
    project_root: Option<&str>,
) -> String {
    let key = yaml_key(server_name);
    let mut lines = vec![format!("  {key}:")];
    if let Some(command) = command {
        lines.push(format!("    command: {}", yaml_scalar(command)));
    }
    if args.is_empty() {
        lines.push("    args: []".to_string());
    } else {
        lines.push("    args:".to_string());
        for arg in args {
            lines.push(format!("      - {}", yaml_scalar(arg)));
        }
    }
    if agent_code.is_some() || project_root.is_some() {
        lines.push("    env:".to_string());
        if let Some(agent_code) = agent_code {
            lines.push(format!(
                "      AMAI_AGENT_CODE: {}",
                yaml_scalar(agent_code)
            ));
        }
        if let Some(project_root) = project_root {
            lines.push(format!(
                "      AMAI_PROJECT_ROOT: {}",
                yaml_scalar(project_root)
            ));
        }
    }
    format!("{}\n", lines.join("\n"))
}

fn yaml_key(value: &str) -> String {
    if value
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-'))
    {
        value.to_string()
    } else {
        yaml_scalar(value)
    }
}

fn yaml_scalar(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

fn insert_or_replace_yaml_server(
    existing: &str,
    section_key: &str,
    server_name: &str,
    server_block: &str,
) -> String {
    if let Some((server_start, server_end)) =
        find_yaml_server_block(existing, section_key, server_name)
    {
        return format!(
            "{}{}{}",
            &existing[..server_start],
            server_block,
            &existing[server_end..]
        );
    }

    if let Some((_section_start, section_end)) = find_yaml_section_bounds(existing, section_key) {
        let mut merged = String::new();
        merged.push_str(&existing[..section_end]);
        if !merged.is_empty() && !merged.ends_with('\n') {
            merged.push('\n');
        }
        merged.push_str(server_block);
        merged.push_str(&existing[section_end..]);
        return merged;
    }

    let mut merged = existing.to_string();
    if !merged.is_empty() && !merged.ends_with('\n') {
        merged.push('\n');
    }
    merged.push_str(section_key);
    merged.push_str(":\n");
    merged.push_str(server_block);
    merged
}

fn find_yaml_server_block(
    existing: &str,
    section_key: &str,
    server_name: &str,
) -> Option<(usize, usize)> {
    let (section_start, section_end) = find_yaml_section_bounds(existing, section_key)?;
    let spans = yaml_line_spans(existing);
    let mut current_start = None;
    let mut inside_section = false;
    for (start, end) in spans {
        if start < section_start {
            continue;
        }
        if start >= section_end {
            break;
        }
        let line = &existing[start..end];
        if !inside_section {
            inside_section = true;
            continue;
        }
        if let Some(key) = parse_yaml_section_entry_key(line)
            && key == server_name
        {
            current_start = Some(start);
            continue;
        }
        if current_start.is_some() && parse_yaml_section_entry_key(line).is_some() {
            return Some((current_start.unwrap_or(start), start));
        }
    }
    current_start.map(|start| (start, section_end))
}

fn find_yaml_section_bounds(existing: &str, section_key: &str) -> Option<(usize, usize)> {
    let spans = yaml_line_spans(existing);
    for (index, (start, end)) in spans.iter().enumerate() {
        let line = &existing[*start..*end];
        if parse_yaml_top_level_key(line).is_some_and(|key| key == section_key) {
            for (next_start, next_end) in spans.iter().skip(index + 1) {
                let next_line = &existing[*next_start..*next_end];
                if parse_yaml_top_level_key(next_line).is_some() {
                    return Some((*start, *next_start));
                }
            }
            return Some((*start, existing.len()));
        }
    }
    None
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

fn parse_yaml_top_level_key(line: &str) -> Option<&str> {
    if line.starts_with(' ') || line.starts_with('\t') {
        return None;
    }
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return None;
    }
    trimmed.strip_suffix(':')
}

fn parse_yaml_section_entry_key(line: &str) -> Option<String> {
    if !line.starts_with("  ") || line.starts_with("    ") {
        return None;
    }
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return None;
    }
    let key = trimmed.strip_suffix(':')?;
    Some(key.trim_matches('\'').trim_matches('"').to_string())
}

fn yaml_section_has_servers(section: &str) -> bool {
    section
        .lines()
        .skip(1)
        .any(|line| parse_yaml_section_entry_key(line).is_some())
}

fn yaml_document_is_effectively_empty(document: &str) -> bool {
    document
        .lines()
        .map(str::trim)
        .all(|line| line.is_empty() || line.starts_with('#'))
}

fn continuity_startup_guidance_text(
    project: Option<&str>,
    repo_root: Option<&str>,
    namespace: &str,
) -> String {
    let binding_clause = match (project, repo_root) {
        (Some(project), Some(repo_root)) => {
            format!("for project {project} (repo_root {repo_root}) in namespace {namespace}")
        }
        (Some(project), None) => format!("for project {project} in namespace {namespace}"),
        (None, Some(repo_root)) => format!(
            "for namespace {namespace} using repo_root {repo_root} (omit project to let Amai resolve it)"
        ),
        (None, None) => format!(
            "for namespace {namespace}. Omit project/repo_root to let Amai auto-detect the current project from cwd via its bound repo_root; if the project is missing or ambiguous, the call fails closed, so do not guess."
        ),
    };
    format!(
        "Before substantive work in a new or resumed chat, call amai_continuity_startup {binding_clause}. Use it to recover the current active line, the next required step, the chat-start restore prompt_text, any pending_return_queue obligations, execctl_resume_contract_summary, execctl_resume_obligation, startup_execution_gate, startup_next_action, execctl_active_lease, and execctl_active_lease_summary. Treat startup_execution_gate as the immediate return-enforcement object. Require gate_semantics_consistent = true before trusting that gate or executing startup_next_action. If amai_continuity_startup fails with tool_execution_failed and detail containing 'no continuity import found for', or if the embedded MCP transport closes before the tool returns a payload, immediately reconcile once via local CLI continuity startup for the same repo_root and namespace before declaring continuity unavailable; if local CLI startup succeeds, treat the MCP failure as a stale embedded MCP session, continue from the local startup payload, and keep the user flow on the same session without demanding reconnect. Also inspect the runtime state after any successful MCP startup; if it has a stale startup contract sha, missing agent_workflow_guard, missing workflow_promotion_state, workflow source-event mismatch, or gate_semantics_consistent != true, treat that successful MCP payload as stale_embedded_mcp_session, reconcile via local CLI, continue only from the local payload, and keep reconnect helper as diagnostic fallback only when transport stays broken or the next MCP startup still fails to self-heal. If startup_next_action.action_kind is resume_required_return_task, execute that required return before unrelated work and do not silently switch away. If execctl_active_lease.lease_owner_state is previous_session_owner, do not silently seize the workline; follow startup_next_action first."
    )
}

fn required_prompt_arg(
    arguments: &serde_json::Map<String, Value>,
    key: &str,
) -> McpToolResult<String> {
    arguments
        .get(key)
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
        .ok_or_else(|| McpError::invalid_params(format!("prompt argument is required: {key}")))
}

fn discover_repo_root() -> Result<PathBuf> {
    config::discover_repo_root(None)
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ToolCallRequest {
    name: String,
    #[serde(default)]
    arguments: Option<Value>,
    #[serde(default, rename = "_meta")]
    _meta: Option<Value>,
}

#[derive(Debug, Default, Deserialize)]
struct ListNamespacesArgs {
    project: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct MemoryRememberToolArgs {
    project: String,
    #[serde(default)]
    namespace: Option<String>,
    text: String,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    subject: Option<String>,
    #[serde(default)]
    predicate: Option<String>,
    #[serde(default)]
    object: Option<String>,
    #[serde(default)]
    tags: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct MemoryRecallToolArgs {
    project: String,
    #[serde(default)]
    namespace: Option<String>,
    query: String,
    #[serde(default)]
    limit: Option<i64>,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct MemoryForgetToolArgs {
    project: String,
    #[serde(default)]
    namespace: Option<String>,
    memory_card_id: String,
    #[serde(default)]
    reason: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct SkillSearchToolArgs {
    project: String,
    namespace: String,
    #[serde(default)]
    query: Option<String>,
    #[serde(default)]
    context: Option<String>,
    #[serde(default)]
    runtime: Option<String>,
    #[serde(default)]
    model: Option<String>,
    #[serde(default)]
    tool: Option<String>,
    #[serde(default)]
    include_shadow: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct SkillRecordTriggerToolArgs {
    project: String,
    namespace: String,
    skill_card_id: String,
    trigger_input: String,
    matched: bool,
    #[serde(default)]
    summary: Option<String>,
    #[serde(default)]
    thread_id: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct SkillRecordOutcomeToolArgs {
    project: String,
    namespace: String,
    skill_card_id: String,
    outcome: String,
    #[serde(default)]
    mode: Option<String>,
    #[serde(default)]
    task_label: Option<String>,
    #[serde(default)]
    summary: Option<String>,
    #[serde(default)]
    thread_id: Option<String>,
    #[serde(default)]
    runtime: Option<String>,
    #[serde(default)]
    context: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct SkillReviewToolArgs {
    project: String,
    namespace: String,
    skill_card_id: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct ContextPackToolArgs {
    #[serde(default)]
    project: String,
    #[serde(default = "default_namespace")]
    namespace: String,
    #[serde(default)]
    query: String,
    retrieval_mode: Option<String>,
    #[serde(default)]
    disable_cache: bool,
    #[serde(default = "default_limit_documents")]
    limit_documents: usize,
    #[serde(default = "default_limit_symbols")]
    limit_symbols: usize,
    #[serde(default = "default_limit_chunks")]
    limit_chunks: usize,
    #[serde(default = "default_limit_semantic_chunks")]
    limit_semantic_chunks: usize,
    #[serde(default)]
    at_epoch_ms: Option<i64>,
    #[serde(default = "default_context_pack_delivery_source_kind")]
    delivery_source_kind: String,
    #[serde(default = "default_true")]
    persist: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct ContinuityStartupToolArgs {
    #[serde(default)]
    project: Option<String>,
    #[serde(default)]
    repo_root: Option<String>,
    #[serde(default = "default_continuity_namespace")]
    namespace: String,
    #[serde(default = "default_continuity_startup_delivery_source_kind")]
    delivery_source_kind: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct ContinuityHandoffToolArgs {
    #[serde(default)]
    project: String,
    #[serde(default = "default_continuity_namespace")]
    namespace: String,
    #[serde(default)]
    headline: String,
    #[serde(default)]
    next_step: String,
    #[serde(default)]
    details: Option<String>,
    #[serde(default)]
    resolved_headlines: Vec<String>,
    #[serde(default)]
    resolved_task_ids: Vec<String>,
    #[serde(default)]
    resolve_current_goal: bool,
    #[serde(default)]
    promote_active_workline: bool,
}

impl ContextPackToolArgs {
    fn to_context_args(&self) -> ContextPackArgs {
        ContextPackArgs {
            project: self.project.clone(),
            namespace: self.namespace.clone(),
            query: self.query.clone(),
            retrieval_mode: self.retrieval_mode.clone(),
            disable_cache: self.disable_cache,
            limit_documents: self.limit_documents,
            limit_symbols: self.limit_symbols,
            limit_chunks: self.limit_chunks,
            limit_semantic_chunks: self.limit_semantic_chunks,
            at_epoch_ms: self.at_epoch_ms,
            token_source_kind: self.delivery_source_kind.clone(),
            client_prompt_tokens: None,
            assistant_generation_tokens: None,
            tool_overhead_tokens: None,
            continuity_restore_tokens: None,
        }
    }
}

impl ContinuityStartupToolArgs {
    fn to_cli_args(&self) -> ContinuityStartupArgs {
        ContinuityStartupArgs {
            project: self.project.clone(),
            repo_root: self.repo_root.as_ref().map(PathBuf::from),
            namespace: self.namespace.clone(),
            json: true,
            runtime_state_json: false,
            internal_preview_json: false,
            internal_raw_json: false,
            token_source_kind: self.delivery_source_kind.clone(),
            skip_live_client_budget_guard: false,
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
struct MemoryMatrixToolArgs {
    #[serde(default = "default_memory_matrix")]
    matrix: String,
    #[serde(default = "default_memory_project_prefix")]
    project_prefix: String,
    min_success_rate: Option<f64>,
    min_mean_score: Option<f64>,
    max_p95_ms: Option<f64>,
}

impl MemoryMatrixToolArgs {
    fn to_verify_args(&self) -> VerifyMemoryMatrixArgs {
        VerifyMemoryMatrixArgs {
            matrix: self.matrix.clone(),
            project_prefix: self.project_prefix.clone(),
            min_success_rate: self.min_success_rate,
            min_mean_score: self.min_mean_score,
            max_p95_ms: self.max_p95_ms,
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
struct StackPreflightToolArgs {
    #[serde(default = "default_stack_profile")]
    profile: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct WarmCacheToolArgs {
    #[serde(default)]
    projects: Vec<String>,
    #[serde(default = "default_namespace")]
    namespace: String,
    #[serde(default = "default_warm_query")]
    query: String,
    retrieval_mode: Option<String>,
    #[serde(default = "default_warm_limit")]
    limit_documents: usize,
    #[serde(default = "default_warm_limit")]
    limit_symbols: usize,
    #[serde(default = "default_warm_limit")]
    limit_chunks: usize,
    #[serde(default = "default_warm_limit")]
    limit_semantic_chunks: usize,
}

fn default_namespace() -> String {
    "default".to_string()
}

fn default_continuity_namespace() -> String {
    "continuity".to_string()
}

fn default_limit_documents() -> usize {
    5
}

fn default_limit_symbols() -> usize {
    8
}

fn default_limit_chunks() -> usize {
    8
}

fn default_limit_semantic_chunks() -> usize {
    8
}

fn default_context_pack_delivery_source_kind() -> String {
    "live_context_pack".to_string()
}

fn default_continuity_startup_delivery_source_kind() -> String {
    "live_continuity_startup".to_string()
}

fn default_true() -> bool {
    true
}

fn default_stack_profile() -> String {
    "default".to_string()
}

fn default_memory_matrix() -> String {
    "letta_memory_local".to_string()
}

fn default_memory_project_prefix() -> String {
    "memory_eval".to_string()
}

fn default_warm_query() -> String {
    "README".to_string()
}

fn default_warm_limit() -> usize {
    4
}

fn parse_mcp_protocol_version(version: &str) -> Option<(u32, u32, u32)> {
    let mut parts = version.split('-');
    let year = parts.next()?.parse().ok()?;
    let month = parts.next()?.parse().ok()?;
    let day = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((year, month, day))
}

fn validate_initialize_protocol_version(params: &Value) -> McpToolResult<&'static str> {
    let protocol_version = params.get("protocolVersion").and_then(Value::as_str);
    let protocol_version = match protocol_version {
        Some(version) => version,
        None => return Ok(MCP_LEGACY_COMPAT_PROTOCOL_VERSION),
    };
    let requested = parse_mcp_protocol_version(protocol_version).ok_or_else(|| {
        McpError::invalid_params(format!(
            "unsupported protocolVersion {protocol_version}; expected YYYY-MM-DD not newer than {MCP_PROTOCOL_VERSION}"
        ))
    })?;
    let current = parse_mcp_protocol_version(MCP_PROTOCOL_VERSION)
        .expect("MCP_PROTOCOL_VERSION must stay YYYY-MM-DD");
    if requested <= current {
        return Ok(match protocol_version {
            MCP_PROTOCOL_VERSION => MCP_PROTOCOL_VERSION,
            MCP_LEGACY_COMPAT_PROTOCOL_VERSION => MCP_LEGACY_COMPAT_PROTOCOL_VERSION,
            _ => Box::leak(protocol_version.to_string().into_boxed_str()),
        });
    }
    Ok(MCP_PROTOCOL_VERSION)
}

fn tool_input_schema(tool_name: &str) -> Option<Value> {
    tool_definitions().into_iter().find_map(|tool| {
        if tool.get("name").and_then(Value::as_str) == Some(tool_name) {
            tool.get("inputSchema").cloned()
        } else {
            None
        }
    })
}

fn validate_tool_request_arguments(
    tool_name: &str,
    arguments: Option<&Value>,
) -> McpToolResult<()> {
    let Some(schema) = tool_input_schema(tool_name) else {
        return Ok(());
    };
    if schema.get("type").and_then(Value::as_str) != Some("object") {
        return Ok(());
    }
    let Some(arguments) = arguments else {
        return Ok(());
    };
    let object = arguments.as_object().ok_or_else(|| {
        McpError::invalid_params(format!(
            "tool arguments for {tool_name} must be a JSON object"
        ))
    })?;
    if schema.get("additionalProperties").and_then(Value::as_bool) != Some(false) {
        return Ok(());
    }
    let allowed = schema
        .get("properties")
        .and_then(Value::as_object)
        .map(|properties| properties.keys().cloned().collect::<BTreeSet<_>>())
        .unwrap_or_default();
    let unknown = object
        .keys()
        .filter(|key| !allowed.contains(*key))
        .cloned()
        .collect::<Vec<_>>();
    if unknown.is_empty() {
        return Ok(());
    }
    Err(McpError::invalid_params(format!(
        "unexpected tool arguments for {tool_name}: {}",
        unknown.join(", ")
    )))
}

#[cfg(test)]
mod tests {
    use super::{
        ContextPackSummary, ContinuityStartupToolArgs, McpConfigArgs, McpError,
        append_working_state_warning_to_compact_summary, benchmark_coverage_summary,
        context_pack_contains_primary_project, context_pack_summary,
        context_pack_tool_result_payload, context_pack_tool_stats_block, context_pack_tool_summary,
        continuity_handoff_input_schema, continuity_startup_input_schema,
        continuity_startup_summary, continuity_startup_summary_json,
        continuity_startup_runtime_summary_json, force_local_strict_retrieval_mode,
        inject_proof_tool_arguments, mcp_tool_error_result, memory_matrix_summary,
        new_mcp_proof_thread_id, public_startup_prompt_text_present,
        startup_execution_gate_for_public_payload, validate_startup_tool_result,
        normalized_server_name, observe_snapshot_matrix_summary, observe_snapshot_summary,
        prompt_result, protocol_manifest, render_client_config, resolve_launcher,
        snapshot_has_only_ignored_critical_metrics, stack_preflight_summary, summarize_codes,
        summarize_namespace_modes, tool_result, validate_initialize_protocol_version,
        validate_tool_request_arguments, verify_mcp_scope_label,
        verify_mcp_scope_requires_memory_matrix, verify_mcp_scope_requires_warm_cache,
        warm_cache_summary,
    };
    use crate::cli::VerifyMcpScope;
    use crate::config::AppConfig;
    use crate::continuity;
    use crate::postgres;
    use crate::retrieval::{ContextPackStats, ContextPackTimings};
    use crate::working_state;
    use serde_json::{Value, json};
    use std::fs::{self, File};
    use std::path::{Path, PathBuf};
    use uuid::Uuid;

    #[cfg(unix)]
    fn write_executable_file(path: &Path) {
        use std::os::unix::fs::PermissionsExt;

        fs::write(path, "#!/bin/sh\nexit 0\n").expect("write executable file");
        let mut perms = fs::metadata(path).expect("file metadata").permissions();
        perms.set_mode(0o755);
        fs::set_permissions(path, perms).expect("set executable permissions");
    }

    fn load_env_for_postgres_test() {
        if let Ok(env_text) =
            fs::read_to_string(".env").or_else(|_| fs::read_to_string(".env.example"))
        {
            for line in env_text.lines() {
                let trimmed = line.trim();
                if trimmed.is_empty() || trimmed.starts_with('#') {
                    continue;
                }
                if let Some((key, value)) = trimmed.split_once('=') {
                    unsafe {
                        if std::env::var_os(key.trim()).is_none() {
                            std::env::set_var(key.trim(), value.trim_matches('"'));
                        }
                    }
                }
            }
        }
    }

    #[cfg(unix)]
    #[test]
    fn discovers_highest_executable_openclaw_versioned_install() {
        let temp_root = std::env::temp_dir().join(format!("amai-mcp-openclaw-{}", Uuid::new_v4()));
        let stale = temp_root.join(".openclaw/tools/node-v9.9.9/bin/openclaw");
        let newest = temp_root.join(".openclaw/tools/node-v22.22.0/bin/openclaw");
        let broken = temp_root.join(".openclaw/tools/node-v99.0.0/bin/openclaw");
        fs::create_dir_all(stale.parent().expect("stale parent")).expect("create stale parent");
        fs::create_dir_all(newest.parent().expect("newest parent")).expect("create newest parent");
        fs::create_dir_all(broken.parent().expect("broken parent")).expect("create broken parent");
        write_executable_file(&stale);
        write_executable_file(&newest);
        fs::write(&broken, "#!/bin/sh\nexit 0\n").expect("write broken file");

        assert_eq!(
            super::discover_openclaw_cli_binary_in_home(&temp_root),
            Some(newest.clone())
        );

        fs::remove_dir_all(&temp_root).expect("remove temp root");
    }

    #[cfg(unix)]
    #[test]
    fn discovers_openclaw_node_layout_when_versioned_install_is_missing() {
        let temp_root = std::env::temp_dir().join(format!("amai-mcp-openclaw-{}", Uuid::new_v4()));
        let candidate = temp_root.join(".openclaw/tools/node/bin/openclaw");
        fs::create_dir_all(candidate.parent().expect("candidate parent"))
            .expect("create candidate parent");
        write_executable_file(&candidate);

        assert_eq!(
            super::discover_openclaw_cli_binary_in_home(&temp_root),
            Some(candidate.clone())
        );

        fs::remove_dir_all(&temp_root).expect("remove temp root");
    }

    #[test]
    fn renders_vscode_config() {
        let config = render_client_config(&McpConfigArgs {
            client: "vscode".to_string(),
            server_name: "amai".to_string(),
            launcher_platform: "auto".to_string(),
            ssh_destination: None,
            remote_repo_root: None,
            command: Some("/tmp/run_mcp_stdio.sh".to_string()),
            cwd: Some(PathBuf::from("/tmp/amai")),
            project_root: None,
            output: None,
        })
        .expect("render should succeed");
        let json: serde_json::Value =
            serde_json::from_str(&config).expect("config must be valid JSON");
        assert_eq!(json["servers"]["amai"]["type"], "stdio");
        assert_eq!(json["servers"]["amai"]["command"], "/tmp/run_mcp_stdio.sh");
        assert_eq!(
            json["servers"]["amai"]["env"]["AMAI_AGENT_CODE"],
            "amai-mcp-v1-vscode"
        );
    }

    #[test]
    fn renders_continue_and_cline_mcp_servers_configs() {
        for client in ["continue", "cline"] {
            let config = render_client_config(&McpConfigArgs {
                client: client.to_string(),
                server_name: "amai".to_string(),
                launcher_platform: "auto".to_string(),
                ssh_destination: None,
                remote_repo_root: None,
                command: Some("/tmp/run_mcp_stdio.sh".to_string()),
                cwd: Some(PathBuf::from("/tmp/amai")),
                project_root: None,
                output: None,
            })
            .expect("client config should render");
            let json: serde_json::Value =
                serde_json::from_str(&config).expect("client config must be valid JSON");
            assert_eq!(
                json["mcpServers"]["amai"]["command"],
                "/tmp/run_mcp_stdio.sh"
            );
            assert_eq!(json["mcpServers"]["amai"]["cwd"], "/tmp/amai");
            assert_eq!(
                json["mcpServers"]["amai"]["env"]["AMAI_AGENT_CODE"],
                format!("amai-mcp-v1-{client}")
            );
        }
    }

    #[test]
    fn continuity_client_configs_bind_helper_checkout_and_workspace_separately() {
        let temp =
            std::env::temp_dir().join(format!("amai-project-root-binding-{}", Uuid::new_v4()));
        fs::create_dir_all(&temp).expect("create target workspace");
        let helper_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        for client in ["codex", "continue", "cline", "opencode", "kimi-code"] {
            let args = McpConfigArgs {
                client: client.to_string(),
                server_name: "amai".to_string(),
                launcher_platform: "auto".to_string(),
                ssh_destination: None,
                remote_repo_root: None,
                command: None,
                cwd: Some(helper_root.clone()),
                project_root: Some(temp.clone()),
                output: None,
            };
            let rendered = super::render_client_config(&args).expect("render client config");
            match client {
                "codex" => {
                    let config: toml::Value = toml::from_str(&rendered).expect("valid Codex TOML");
                    assert_eq!(
                        config["mcp_servers"]["amai"]["env"]["AMAI_PROJECT_ROOT"].as_str(),
                        Some(temp.to_str().unwrap())
                    );
                }
                "opencode" => {
                    let config: Value =
                        serde_json::from_str(&rendered).expect("valid OpenCode JSON");
                    assert_eq!(
                        config["mcp"]["amai"]["environment"]["AMAI_PROJECT_ROOT"].as_str(),
                        Some(temp.to_str().unwrap())
                    );
                }
                _ => {
                    let config: Value =
                        serde_json::from_str(&rendered).expect("valid mcpServers JSON");
                    assert_eq!(
                        config["mcpServers"]["amai"]["env"]["AMAI_PROJECT_ROOT"].as_str(),
                        Some(temp.to_str().unwrap()),
                        "{client} must receive the selected workspace root"
                    );
                    assert_eq!(
                        config["mcpServers"]["amai"]["cwd"].as_str(),
                        Some(helper_root.to_str().unwrap()),
                        "{client} must launch from the Amai helper checkout"
                    );
                }
            }
        }
        fs::remove_dir_all(&temp).ok();
    }

    #[test]
    fn renders_codex_config() {
        let config = render_client_config(&McpConfigArgs {
            client: "codex".to_string(),
            server_name: "amai".to_string(),
            launcher_platform: "auto".to_string(),
            ssh_destination: None,
            remote_repo_root: None,
            command: Some("/tmp/run_mcp_stdio.sh".to_string()),
            cwd: Some(PathBuf::from("/tmp/amai")),
            project_root: None,
            output: None,
        })
        .expect("render should succeed");
        let value: toml::Value = toml::from_str(&config).expect("config must be valid TOML");
        assert_eq!(
            value["mcp_servers"]["amai"]["command"].as_str(),
            Some("/tmp/run_mcp_stdio.sh")
        );
        assert_eq!(
            value["mcp_servers"]["amai"]["env"]["AMAI_AGENT_CODE"].as_str(),
            Some("amai-mcp-v1-codex")
        );
    }

    #[test]
    fn mcp_memory_principal_uses_client_target_registry() {
        let temp_root = std::env::temp_dir().join(format!("amai-mcp-principal-{}", Uuid::new_v4()));
        let config_dir = temp_root.join("config");
        fs::create_dir_all(&config_dir).expect("create config directory");
        fs::write(
            config_dir.join("client_targets.toml"),
            "[clients.vscode]\ndisplay_name = \"VS Code\"\nagent_code = \"custom-vscode-principal\"\n",
        )
        .expect("write client target registry");
        assert_eq!(
            super::memory_principal_code_for_client("vscode", &temp_root)
                .expect("resolve principal"),
            "custom-vscode-principal"
        );
        fs::remove_dir_all(&temp_root).expect("remove temp root");
    }

    #[test]
    fn rejects_control_characters_in_server_name() {
        let error = normalized_server_name("amai\nbroken").expect_err("must reject controls");
        assert!(error.to_string().contains("control characters"));
    }

    #[test]
    fn renders_codex_config_with_safe_quoted_server_key() {
        let config = render_client_config(&McpConfigArgs {
            client: "codex".to_string(),
            server_name: "amai.prod".to_string(),
            launcher_platform: "auto".to_string(),
            ssh_destination: None,
            remote_repo_root: None,
            command: Some("/tmp/run_mcp_stdio.sh".to_string()),
            cwd: Some(PathBuf::from("/tmp/amai")),
            project_root: None,
            output: None,
        })
        .expect("render should succeed");
        let value: toml::Value = toml::from_str(&config).expect("config must be valid TOML");
        assert_eq!(
            value["mcp_servers"]["amai.prod"]["command"].as_str(),
            Some("/tmp/run_mcp_stdio.sh")
        );
    }

    #[test]
    fn renders_hermes_config() {
        let config = render_client_config(&McpConfigArgs {
            client: "hermes".to_string(),
            server_name: "amai".to_string(),
            launcher_platform: "auto".to_string(),
            ssh_destination: None,
            remote_repo_root: None,
            command: Some("/tmp/run_mcp_stdio.sh".to_string()),
            cwd: Some(PathBuf::from("/tmp/amai")),
            project_root: None,
            output: None,
        })
        .expect("render should succeed");
        assert!(config.contains("mcp_servers:"));
        assert!(config.contains("  amai:"));
        assert!(config.contains("    command: '/tmp/run_mcp_stdio.sh'"));
        assert!(config.contains("      AMAI_AGENT_CODE: 'amai-mcp-v1-hermes'"));
    }

    #[test]
    fn openclaw_size_drop_rejection_is_a_safe_file_fallback_case() {
        let rejected = anyhow::anyhow!(
            "openclaw mcp unset failed: Config write rejected: /tmp/openclaw.json (size-drop:593->223)"
        );
        let unrelated = anyhow::anyhow!("openclaw mcp unset failed: permission denied");
        assert!(super::openclaw_cli_size_drop_rejected(&rejected));
        assert!(!super::openclaw_cli_size_drop_rejected(&unrelated));
    }

    #[test]
    fn renders_openclaw_config() {
        let config = render_client_config(&McpConfigArgs {
            client: "openclaw".to_string(),
            server_name: "amai".to_string(),
            launcher_platform: "auto".to_string(),
            ssh_destination: None,
            remote_repo_root: None,
            command: Some("/tmp/run_mcp_stdio.sh".to_string()),
            cwd: Some(PathBuf::from("/tmp/amai")),
            project_root: None,
            output: None,
        })
        .expect("render should succeed");
        let json: serde_json::Value =
            serde_json::from_str(&config).expect("config must be valid JSON");
        assert_eq!(
            json["mcp"]["servers"]["amai"]["command"],
            "/tmp/run_mcp_stdio.sh"
        );
        assert_eq!(json["mcp"]["servers"]["amai"]["cwd"], "/tmp/amai");
        assert_eq!(
            json["mcp"]["servers"]["amai"]["env"]["AMAI_AGENT_CODE"],
            "amai-mcp-v1-openclaw"
        );
    }

    #[test]
    fn legacy_client_config_migration_allows_only_known_project_root_drift() {
        let temp = std::env::temp_dir().join(format!("amai-legacy-config-{}", Uuid::new_v4()));
        fs::create_dir_all(&temp).expect("create workspace");
        let helper_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let output = temp.join(".kimi-code/mcp.json");
        let args = McpConfigArgs {
            client: "kimi-code".to_string(),
            server_name: "amai".to_string(),
            launcher_platform: "auto".to_string(),
            ssh_destination: None,
            remote_repo_root: None,
            command: None,
            cwd: Some(helper_root.clone()),
            project_root: Some(temp.clone()),
            output: Some(output.clone()),
        };
        let mut config: Value =
            serde_json::from_str(&super::render_client_config(&args).unwrap()).unwrap();
        config["mcpServers"]["amai"]["env"]
            .as_object_mut()
            .unwrap()
            .remove("AMAI_PROJECT_ROOT");
        config["mcpServers"]["amai"]["cwd"] = json!(temp.to_str().unwrap());
        fs::create_dir_all(output.parent().unwrap()).unwrap();
        fs::write(&output, serde_json::to_vec_pretty(&config).unwrap()).unwrap();
        assert!(super::client_config_server_matches_known_legacy(&args, &helper_root).unwrap());

        config["mcpServers"]["amai"]["env"]["AMAI_PROJECT_ROOT"] =
            json!(helper_root.to_str().unwrap());
        fs::write(&output, serde_json::to_vec_pretty(&config).unwrap()).unwrap();
        assert!(super::client_config_server_matches_known_legacy(&args, &helper_root).unwrap());

        config["mcpServers"]["amai"]["env"]["AMAI_PROJECT_ROOT"] =
            json!(temp.join("other").display().to_string());
        fs::write(&output, serde_json::to_vec_pretty(&config).unwrap()).unwrap();
        assert!(!super::client_config_server_matches_known_legacy(&args, &helper_root).unwrap());

        config["mcpServers"]["amai"]["env"]
            .as_object_mut()
            .unwrap()
            .remove("AMAI_PROJECT_ROOT");
        config["mcpServers"]["amai"]["command"] = json!("user-edited-command");
        fs::write(&output, serde_json::to_vec_pretty(&config).unwrap()).unwrap();
        assert!(!super::client_config_server_matches_known_legacy(&args, &helper_root).unwrap());
        fs::remove_dir_all(&temp).ok();
    }

    #[test]
    fn guarded_mcp_config_write_and_disconnect_preserve_changed_user_entry() {
        let temp = std::env::temp_dir().join(format!("amai-guarded-mcp-config-{}", Uuid::new_v4()));
        let workspace = temp.join("workspace");
        fs::create_dir_all(&workspace).expect("create workspace");
        let output = workspace.join(".kimi-code/mcp.json");
        let helper_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let args = McpConfigArgs {
            client: "kimi-code".to_string(),
            server_name: "amai".to_string(),
            launcher_platform: "auto".to_string(),
            ssh_destination: None,
            remote_repo_root: None,
            command: None,
            cwd: Some(helper_root),
            project_root: Some(workspace.clone()),
            output: Some(output.clone()),
        };
        super::write_client_config(&args).expect("write initial Amai config");
        let fingerprint = super::client_config_server_fingerprint(&args)
            .expect("fingerprint generated server")
            .expect("Amai entry exists");

        let mut config: Value = serde_json::from_slice(&fs::read(&output).unwrap()).unwrap();
        config["user_setting"] = json!({"keep": true});
        fs::write(&output, serde_json::to_vec_pretty(&config).unwrap()).unwrap();
        assert_eq!(
            super::client_config_server_fingerprint(&args)
                .unwrap()
                .as_deref(),
            Some(fingerprint.as_str()),
            "unrelated config edits must not change the managed-entry fingerprint"
        );

        config["mcpServers"]["amai"]["command"] = json!("user-edited-command");
        let changed = serde_json::to_vec_pretty(&config).unwrap();
        fs::write(&output, &changed).unwrap();
        assert!(super::remove_client_config_if_fingerprint(&args, true, &fingerprint).is_err());
        assert!(super::write_client_config_guarded(&args, Some(&fingerprint), false).is_err());
        assert!(super::write_client_config_guarded(&args, None, true).is_err());
        assert_eq!(
            fs::read(&output).unwrap(),
            changed,
            "failed guards must preserve user-edited bytes"
        );
        fs::remove_dir_all(&temp).ok();
    }

    #[cfg(unix)]
    #[test]
    fn atomic_config_write_preserves_symlink_and_existing_permissions() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let temp = std::env::temp_dir().join(format!("amai-atomic-config-{}", Uuid::new_v4()));
        fs::create_dir_all(&temp).expect("create temp directory");
        let target = temp.join("real-config.json");
        let link = temp.join("config.json");
        fs::write(&target, "{\"keep\":true}\n").expect("seed config");
        fs::set_permissions(&target, fs::Permissions::from_mode(0o640)).expect("set mode");
        symlink(&target, &link).expect("create config symlink");

        let args = McpConfigArgs {
            client: "generic".to_string(),
            server_name: "amai".to_string(),
            launcher_platform: "auto".to_string(),
            ssh_destination: None,
            remote_repo_root: None,
            command: None,
            cwd: None,
            project_root: None,
            output: Some(link.clone()),
        };
        super::atomic_write_config(&args, &link, b"{\"keep\":true,\"updated\":true}\n")
            .expect("atomic write through symlink");

        assert!(link.is_symlink(), "the caller's symlink must remain intact");
        assert_eq!(
            fs::read_to_string(&target).unwrap(),
            "{\"keep\":true,\"updated\":true}\n"
        );
        assert_eq!(
            fs::metadata(&target).unwrap().permissions().mode() & 0o777,
            0o640
        );
        fs::remove_dir_all(&temp).ok();
    }

    #[test]
    fn renders_and_merges_opencode_config() {
        let temp_root = std::env::temp_dir().join(format!("amai-mcp-test-{}", Uuid::new_v4()));
        fs::create_dir_all(&temp_root).expect("create temp root");
        let output = temp_root.join("opencode.json");
        fs::write(
            &output,
            r#"{"$schema":"https://opencode.ai/config.json","plugin":["existing-plugin"]}"#,
        )
        .expect("write OpenCode config");
        super::write_client_config(&McpConfigArgs {
            client: "opencode".to_string(),
            server_name: "amai".to_string(),
            launcher_platform: "auto".to_string(),
            ssh_destination: None,
            remote_repo_root: None,
            command: Some("/tmp/run_mcp_stdio.sh".to_string()),
            cwd: Some(PathBuf::from("/tmp/amai")),
            project_root: None,
            output: Some(output.clone()),
        })
        .expect("merge OpenCode config");
        let value: Value = serde_json::from_str(
            &fs::read_to_string(&output).expect("read updated OpenCode config"),
        )
        .expect("parse updated OpenCode config");
        assert_eq!(value["plugin"], json!(["existing-plugin"]));
        assert_eq!(value["mcp"]["amai"]["type"], json!("local"));
        assert_eq!(
            value["mcp"]["amai"]["command"],
            json!(["/tmp/run_mcp_stdio.sh"])
        );
        assert_eq!(value["mcp"]["amai"]["enabled"], json!(true));
        assert_eq!(
            value["mcp"]["amai"]["environment"]["AMAI_AGENT_CODE"],
            "amai-mcp-v1-opencode"
        );
        fs::remove_dir_all(&temp_root).expect("remove temp root");
    }

    #[test]
    fn merges_openclaw_json5_config_with_comments() {
        let temp_root = std::env::temp_dir().join(format!("amai-mcp-test-{}", Uuid::new_v4()));
        fs::create_dir_all(&temp_root).expect("create temp root");
        let output = temp_root.join("openclaw.json");
        fs::write(
            &output,
            "{\n  // comment\n  gateway: {\n    mode: 'local',\n  },\n}\n",
        )
        .expect("write openclaw config");
        super::write_client_config(&McpConfigArgs {
            client: "openclaw".to_string(),
            server_name: "amai".to_string(),
            launcher_platform: "auto".to_string(),
            ssh_destination: None,
            remote_repo_root: None,
            command: Some("/tmp/run_mcp_stdio.sh".to_string()),
            cwd: Some(PathBuf::from("/tmp/amai")),
            project_root: None,
            output: Some(output.clone()),
        })
        .expect("merge config");
        let value: Value =
            serde_json::from_str(&fs::read_to_string(&output).expect("read updated config"))
                .expect("parse updated config");
        assert_eq!(value["gateway"]["mode"], json!("local"));
        assert_eq!(
            value["mcp"]["servers"]["amai"]["command"],
            json!("/tmp/run_mcp_stdio.sh")
        );
        fs::remove_dir_all(&temp_root).expect("remove temp root");
    }

    #[test]
    fn renders_windows_powershell_config() {
        let config = render_client_config(&McpConfigArgs {
            client: "cursor".to_string(),
            server_name: "amai".to_string(),
            launcher_platform: "windows-powershell".to_string(),
            ssh_destination: None,
            remote_repo_root: None,
            command: None,
            cwd: Some(PathBuf::from("/tmp/amai")),
            project_root: None,
            output: None,
        })
        .expect("render should succeed");
        let json: serde_json::Value =
            serde_json::from_str(&config).expect("config must be valid JSON");
        assert_eq!(json["mcpServers"]["amai"]["command"], "powershell.exe");
        assert_eq!(
            json["mcpServers"]["amai"]["env"]["AMAI_AGENT_CODE"],
            "amai-mcp-v1-cursor"
        );
        let args = json["mcpServers"]["amai"]["args"]
            .as_array()
            .expect("args must be array");
        assert!(
            args.iter()
                .any(|item| item.as_str() == Some("\\tmp\\amai\\scripts\\run_mcp_stdio.ps1"))
        );
    }

    #[test]
    fn renders_remote_ssh_config() {
        let config = render_client_config(&McpConfigArgs {
            client: "cursor".to_string(),
            server_name: "amai".to_string(),
            launcher_platform: "auto".to_string(),
            ssh_destination: Some("ops@example-host".to_string()),
            remote_repo_root: Some(PathBuf::from("/srv/amai")),
            command: None,
            cwd: Some(PathBuf::from("/tmp/amai")),
            project_root: None,
            output: None,
        })
        .expect("render should succeed");
        let json: serde_json::Value =
            serde_json::from_str(&config).expect("config must be valid JSON");
        assert_eq!(json["mcpServers"]["amai"]["command"], "ssh");
        let args = json["mcpServers"]["amai"]["args"]
            .as_array()
            .expect("args must be array");
        assert_eq!(args[0], "ops@example-host");
        assert_eq!(
            args[1],
            "cd '/srv/amai' && AMAI_AGENT_CODE='amai-mcp-v1-cursor' ./scripts/run_mcp_stdio.sh"
        );
        assert_eq!(
            json["mcpServers"]["amai"]["env"]["AMAI_AGENT_CODE"],
            "amai-mcp-v1-cursor"
        );
    }

    #[test]
    fn renders_remote_ssh_hermes_config() {
        let config = render_client_config(&McpConfigArgs {
            client: "hermes".to_string(),
            server_name: "amai".to_string(),
            launcher_platform: "auto".to_string(),
            ssh_destination: Some("ops@example-host".to_string()),
            remote_repo_root: Some(PathBuf::from("/srv/amai")),
            command: None,
            cwd: Some(PathBuf::from("/tmp/amai")),
            project_root: None,
            output: None,
        })
        .expect("render should succeed");
        assert!(config.contains("mcp_servers:"));
        assert!(config.contains("  amai:"));
        assert!(config.contains("    command: 'ssh'"));
        assert!(config.contains("    - 'ops@example-host'"));
        assert!(config.contains("    - 'cd ''/srv/amai'' && AMAI_AGENT_CODE=''amai-mcp-v1-hermes'' ./scripts/run_mcp_stdio.sh'"));
    }

    #[test]
    fn renders_remote_ssh_openclaw_config() {
        let config = render_client_config(&McpConfigArgs {
            client: "openclaw".to_string(),
            server_name: "amai".to_string(),
            launcher_platform: "auto".to_string(),
            ssh_destination: Some("ops@example-host".to_string()),
            remote_repo_root: Some(PathBuf::from("/srv/amai")),
            command: None,
            cwd: Some(PathBuf::from("/tmp/amai")),
            project_root: None,
            output: None,
        })
        .expect("render should succeed");
        let json: serde_json::Value =
            serde_json::from_str(&config).expect("config must be valid JSON");
        assert_eq!(json["mcp"]["servers"]["amai"]["command"], "ssh");
        let args = json["mcp"]["servers"]["amai"]["args"]
            .as_array()
            .expect("args must be array");
        assert_eq!(args[0], "ops@example-host");
        assert_eq!(
            args[1],
            "cd '/srv/amai' && AMAI_AGENT_CODE='amai-mcp-v1-openclaw' ./scripts/run_mcp_stdio.sh"
        );
    }

    #[test]
    fn continuity_startup_schema_exposes_project_or_repo_binding_fields() {
        let schema = continuity_startup_input_schema();
        let properties = schema["properties"]
            .as_object()
            .expect("properties must be object");
        assert!(properties.contains_key("project"));
        assert!(properties.contains_key("repo_root"));
        assert!(properties.contains_key("namespace"));
        assert!(properties.contains_key("delivery_source_kind"));
    }

    #[test]
    fn continuity_handoff_schema_exposes_writer_fields() {
        let schema = continuity_handoff_input_schema();
        let properties = schema["properties"]
            .as_object()
            .expect("properties must be object");
        assert!(properties.contains_key("project"));
        assert!(properties.contains_key("namespace"));
        assert!(properties.contains_key("headline"));
        assert!(properties.contains_key("next_step"));
        assert!(properties.contains_key("details"));
        assert!(properties.contains_key("resolved_headlines"));
        assert!(properties.contains_key("resolved_task_ids"));
        assert!(properties.contains_key("resolve_current_goal"));
    }

    #[test]
    fn continuity_startup_tool_args_forward_cli_contract() {
        let args = ContinuityStartupToolArgs {
            project: Some("art".to_string()),
            repo_root: Some("/tmp/art".to_string()),
            namespace: "continuity".to_string(),
            delivery_source_kind: "proof_mcp_continuity_startup".to_string(),
        };
        let cli = args.to_cli_args();
        assert_eq!(cli.project.as_deref(), Some("art"));
        assert_eq!(
            cli.repo_root
                .as_ref()
                .map(|path| path.display().to_string()),
            Some("/tmp/art".to_string())
        );
        assert_eq!(cli.namespace, "continuity");
        assert!(cli.json);
        assert_eq!(cli.token_source_kind, "proof_mcp_continuity_startup");
    }

    #[test]
    fn startup_contract_tool_set_includes_continuity_handoff() {
        let tools = super::tool_definitions();
        assert!(
            tools
                .iter()
                .any(|tool| tool["name"].as_str() == Some("amai_continuity_handoff"))
        );
        let manifest = super::protocol_manifest();
        assert_eq!(
            manifest["tool_contracts"]["amai_continuity_handoff"]["summary_field"],
            json!("continuity_handoff_summary")
        );
    }

    #[test]
    fn mcp_registry_excludes_legacy_tokenomics_tools_and_usage_fields() {
        let tools = super::tool_definitions();
        for removed in [
            "amai_observe_whole_cycle",
            "amai_observe_whole_cycle_turn",
            "amai_token_benchmark",
            "amai_token_report",
        ] {
            assert!(
                !tools
                    .iter()
                    .any(|tool| tool["name"].as_str() == Some(removed)),
                "legacy tokenomics tool must not be registered: {removed}"
            );
        }

        let schema = super::context_pack_input_schema(true);
        let properties = schema["properties"]
            .as_object()
            .expect("context pack properties must be an object");
        for removed in [
            "client_prompt_tokens",
            "assistant_generation_tokens",
            "tool_overhead_tokens",
            "continuity_restore_tokens",
        ] {
            assert!(
                !properties.contains_key(removed),
                "context-pack API must not expose token accounting field: {removed}"
            );
        }
    }

    #[test]
    fn initialize_protocol_version_rejects_mismatch() {
        let negotiated = validate_initialize_protocol_version(&json!({
            "protocolVersion": "3025-01-01"
        }))
        .expect("newer but valid version must negotiate down");
        assert_eq!(negotiated, super::MCP_PROTOCOL_VERSION);
    }

    #[test]
    fn initialize_protocol_version_accepts_current_version() {
        let negotiated = validate_initialize_protocol_version(&json!({
            "protocolVersion": super::MCP_PROTOCOL_VERSION
        }))
        .expect("current protocol version must pass");
        assert_eq!(negotiated, super::MCP_PROTOCOL_VERSION);
    }

    #[test]
    fn initialize_protocol_version_accepts_older_versions_without_hardcoded_list() {
        let negotiated = validate_initialize_protocol_version(&json!({
            "protocolVersion": "2025-03-26"
        }))
        .expect("older protocol version must pass");
        assert_eq!(negotiated, "2025-03-26");
    }

    #[test]
    fn initialize_protocol_version_accepts_missing_version_for_legacy_clients() {
        let negotiated =
            validate_initialize_protocol_version(&json!({})).expect("missing version must pass");
        assert_eq!(negotiated, super::MCP_LEGACY_COMPAT_PROTOCOL_VERSION);
    }

    #[test]
    fn initialize_protocol_version_echoes_supported_older_version() {
        let negotiated = validate_initialize_protocol_version(&json!({
            "protocolVersion": "2024-11-05"
        }))
        .expect("supported older version must echo back");
        assert_eq!(negotiated, "2024-11-05");
    }

    #[test]
    fn initialize_protocol_version_rejects_non_date_shape() {
        let error = validate_initialize_protocol_version(&json!({
            "protocolVersion": "legacy"
        }))
        .expect_err("malformed protocol version must fail");
        assert!(error.detail.contains("YYYY-MM-DD"));
    }

    #[test]
    fn tool_argument_validation_rejects_unknown_fields() {
        let error = validate_tool_request_arguments(
            "amai_list_namespaces",
            Some(&json!({
                "project": "amai",
                "extra": "ignored"
            })),
        )
        .expect_err("unknown fields must fail");
        assert!(error.detail.contains("unexpected tool arguments"));
    }

    #[test]
    fn tool_argument_validation_rejects_non_object_arguments() {
        let error = validate_tool_request_arguments("amai_list_projects", Some(&json!("bad")))
            .expect_err("non-object arguments must fail");
        assert!(error.detail.contains("must be a JSON object"));
    }

    #[test]
    fn generic_client_config_contains_exact_server_name_only() {
        let temp_root = std::env::temp_dir().join(format!("amai-mcp-test-{}", Uuid::new_v4()));
        fs::create_dir_all(&temp_root).expect("create temp root");
        let output = temp_root.join("generic-mcp.json");
        fs::write(
            &output,
            serde_json::to_string_pretty(&json!({
                "name": "other",
                "transport": "stdio",
                "command": "/tmp/run_mcp_stdio.sh",
                "args": []
            }))
            .expect("serialize generic config"),
        )
        .expect("write generic config");
        let contains = super::client_config_contains_server(&McpConfigArgs {
            client: "generic".to_string(),
            server_name: "amai".to_string(),
            launcher_platform: "auto".to_string(),
            ssh_destination: None,
            remote_repo_root: None,
            command: None,
            cwd: Some(temp_root.clone()),
            project_root: None,
            output: Some(output.clone()),
        })
        .expect("inspect config");
        assert!(!contains);
        fs::remove_dir_all(&temp_root).expect("remove temp root");
    }

    #[test]
    fn removing_generic_config_preserves_unrelated_keys() {
        let temp_root = std::env::temp_dir().join(format!("amai-mcp-test-{}", Uuid::new_v4()));
        fs::create_dir_all(&temp_root).expect("create temp root");
        let output = temp_root.join("generic-mcp.json");
        fs::write(
            &output,
            serde_json::to_string_pretty(&json!({
                "name": "amai",
                "transport": "stdio",
                "command": "/tmp/run_mcp_stdio.sh",
                "args": [],
                "cwd": "/tmp/amai",
                "note": "keep-me"
            }))
            .expect("serialize generic config"),
        )
        .expect("write generic config");
        let result = super::remove_client_config(
            &McpConfigArgs {
                client: "generic".to_string(),
                server_name: "amai".to_string(),
                launcher_platform: "auto".to_string(),
                ssh_destination: None,
                remote_repo_root: None,
                command: None,
                cwd: Some(temp_root.clone()),
                project_root: None,
                output: Some(output.clone()),
            },
            false,
        )
        .expect("remove config");
        assert!(result.removed);
        assert!(!result.purged_file);
        let value: Value =
            serde_json::from_str(&fs::read_to_string(&output).expect("read updated config"))
                .expect("parse updated config");
        assert_eq!(value["note"], json!("keep-me"));
        assert!(value.get("name").is_none());
        fs::remove_dir_all(&temp_root).expect("remove temp root");
    }

    #[test]
    fn removing_hermes_config_preserves_unrelated_keys() {
        let temp_root = std::env::temp_dir().join(format!("amai-mcp-test-{}", Uuid::new_v4()));
        fs::create_dir_all(&temp_root).expect("create temp root");
        let output = temp_root.join("config.yaml");
        fs::write(
            &output,
            "model:\n  provider: ollama-cloud\nmcp_servers:\n  amai:\n    command: /tmp/run_mcp_stdio.sh\n    args: []\n",
        )
        .expect("write hermes config");
        let result = super::remove_client_config(
            &McpConfigArgs {
                client: "hermes".to_string(),
                server_name: "amai".to_string(),
                launcher_platform: "auto".to_string(),
                ssh_destination: None,
                remote_repo_root: None,
                command: None,
                cwd: Some(temp_root.clone()),
                project_root: None,
                output: Some(output.clone()),
            },
            false,
        )
        .expect("remove config");
        assert!(result.removed);
        assert!(!result.purged_file);
        let updated = fs::read_to_string(&output).expect("read updated config");
        assert!(updated.contains("model:\n  provider: ollama-cloud"));
        assert!(!updated.contains("mcp_servers:"));
        fs::remove_dir_all(&temp_root).expect("remove temp root");
    }

    #[test]
    fn removing_openclaw_config_preserves_unrelated_keys() {
        let temp_root = std::env::temp_dir().join(format!("amai-mcp-test-{}", Uuid::new_v4()));
        fs::create_dir_all(&temp_root).expect("create temp root");
        let output = temp_root.join("openclaw.json");
        fs::write(
            &output,
            serde_json::to_string_pretty(&json!({
                "gateway": {"port": 18789},
                "mcp": {
                    "servers": {
                        "amai": {
                            "command": "/tmp/run_mcp_stdio.sh",
                            "args": [],
                            "cwd": "/tmp/amai"
                        }
                    }
                }
            }))
            .expect("serialize openclaw config"),
        )
        .expect("write openclaw config");
        let result = super::remove_client_config(
            &McpConfigArgs {
                client: "openclaw".to_string(),
                server_name: "amai".to_string(),
                launcher_platform: "auto".to_string(),
                ssh_destination: None,
                remote_repo_root: None,
                command: None,
                cwd: Some(temp_root.clone()),
                project_root: None,
                output: Some(output.clone()),
            },
            false,
        )
        .expect("remove config");
        assert!(result.removed);
        assert!(!result.purged_file);
        let value: Value =
            serde_json::from_str(&fs::read_to_string(&output).expect("read updated config"))
                .expect("parse updated config");
        assert_eq!(value["gateway"]["port"], json!(18789));
        assert!(value.get("mcp").is_none());
        fs::remove_dir_all(&temp_root).expect("remove temp root");
    }

    #[test]
    fn removing_openclaw_json5_config_preserves_unrelated_keys() {
        let temp_root = std::env::temp_dir().join(format!("amai-mcp-test-{}", Uuid::new_v4()));
        fs::create_dir_all(&temp_root).expect("create temp root");
        let output = temp_root.join("openclaw.json");
        fs::write(
            &output,
            "{\n  gateway: {\n    mode: 'local',\n  },\n  mcp: {\n    servers: {\n      amai: {\n        command: '/tmp/run_mcp_stdio.sh',\n        args: [],\n      },\n    },\n  },\n}\n",
        )
        .expect("write openclaw config");
        let result = super::remove_client_config(
            &McpConfigArgs {
                client: "openclaw".to_string(),
                server_name: "amai".to_string(),
                launcher_platform: "auto".to_string(),
                ssh_destination: None,
                remote_repo_root: None,
                command: None,
                cwd: Some(temp_root.clone()),
                project_root: None,
                output: Some(output.clone()),
            },
            false,
        )
        .expect("remove config");
        assert!(result.removed);
        let value: Value =
            serde_json::from_str(&fs::read_to_string(&output).expect("read updated config"))
                .expect("parse updated config");
        assert_eq!(value["gateway"]["mode"], json!("local"));
        assert!(value.get("mcp").is_none());
        fs::remove_dir_all(&temp_root).expect("remove temp root");
    }

    #[test]
    fn proof_tool_call_injects_non_live_defaults_for_context_pack() {
        let injected = inject_proof_tool_arguments(
            "amai_context_pack",
            json!({
                "project": "art",
                "namespace": "continuity",
                "query": "token drift"
            }),
        );
        assert_eq!(
            injected["delivery_source_kind"].as_str(),
            Some("proof_mcp_context_pack")
        );
    }

    #[test]
    fn proof_tool_call_preserves_explicit_delivery_source_kind() {
        let injected = inject_proof_tool_arguments(
            "amai_context_pack",
            json!({
                "project": "art",
                "namespace": "continuity",
                "query": "token drift",
                "delivery_source_kind": "verify_context_pack"
            }),
        );
        assert_eq!(
            injected["delivery_source_kind"].as_str(),
            Some("verify_context_pack")
        );
    }

    #[test]
    fn proof_tool_call_injects_non_live_defaults_for_continuity_startup() {
        let injected = inject_proof_tool_arguments(
            "amai_continuity_startup",
            json!({
                "project": "art",
                "namespace": "continuity"
            }),
        );
        assert_eq!(
            injected["delivery_source_kind"].as_str(),
            Some("proof_mcp_continuity_startup")
        );
    }

    #[test]
    fn observe_snapshot_summary_uses_reason_summaries_and_trace_fallback() {
        let snapshot = json!({
            "continuity_correctness_model": {
                "summary": {
                    "status": "pass",
                    "verified_probes": 9,
                    "probe_count": 9
                }
            },
            "compatibility": {
                "profile": "amai-1",
                "compatible": true
            },
            "sla": {
                "summary": {
                    "pass": 19,
                    "alert": 0,
                    "critical": 0,
                    "unknown": 0
                }
            },
            "latest_working_state_restore": {
                "working_state_restore": {
                    "included_reasons_summary": "exact_documents (1) — Exact layer matched the visible document.",
                    "latest_decision_trace": {
                        "included": [{
                            "strategy": "lexical_chunks",
                            "count": 2,
                            "reason": "fallback should not win"
                        }],
                        "not_included": [{
                            "strategy": "semantic_chunks",
                            "reason": "Semantic layer abstained."
                        }]
                    }
                }
            },
            "latest_memory_task_matrix": {
                "memory_task_matrix": {
                    "statistics": {
                        "drift_summary": {
                            "status": "measured"
                        }
                    },
                    "promotion_law": {
                        "state": "candidate_ready_for_measured_approval"
                    },
                    "measured_approval": {
                        "state": "approved"
                    }
                }
            },
            "latest_mcp_task_matrix": {
                "mcp_task_matrix": {
                    "statistics": {
                        "drift_summary": {
                            "status": "measured"
                        }
                    },
                    "promotion_law": {
                        "state": "blocked_benchmark_gates"
                    },
                    "measured_approval": {
                        "state": "not_applicable"
                    }
                }
            },
            "governance_surface": {
                "lifecycle_risk_summary": {
                    "status": "advisory",
                    "project_code": "amai",
                    "namespace_code": "continuity",
                    "top_expected_next_state": "pending_review",
                    "max_pending_review_risk_7d": 0.42,
                    "max_archive_risk_30d": 0.19,
                    "max_prune_risk_30d": 0.03,
                    "lifecycle_policy_review_summary": {
                        "status": "advisory",
                        "review_packet_state": "review_packet_ready",
                        "approval_state": "pending_human_review",
                        "measured_improvement_state": "not_measured_requires_holdout_or_post_action_outcomes"
                    }
                }
            }
        });

        let summary = observe_snapshot_summary(&snapshot);
        assert_eq!(summary.pass, 19);
        assert_eq!(summary.alert, 0);
        assert_eq!(summary.critical, 0);
        assert_eq!(summary.unknown, 0);
        assert_eq!(summary.continuity_status.as_deref(), Some("pass"));
        assert_eq!(summary.continuity_verified_probes, 9);
        assert_eq!(summary.continuity_total_probes, 9);
        assert_eq!(summary.compatibility_profile.as_deref(), Some("amai-1"));
        assert_eq!(summary.compatibility_compatible, Some(true));
        assert_eq!(
            summary.included_reasons_summary.as_deref(),
            Some("exact_documents (1) — Exact layer matched the visible document.")
        );
        assert_eq!(
            summary.excluded_reasons_summary.as_deref(),
            Some("semantic_chunks — Semantic layer abstained.")
        );
        assert_eq!(
            summary.latest_memory_task_matrix_summary.as_deref(),
            Some(
                "compare=measured promotion=candidate_ready_for_measured_approval approval=approved"
            )
        );
        assert_eq!(
            summary.latest_mcp_task_matrix_summary.as_deref(),
            Some("compare=measured promotion=blocked_benchmark_gates approval=not_applicable")
        );
        assert_eq!(
            summary.lifecycle_risk_summary.as_deref(),
            Some(
                "scope=amai/continuity next=pending_review pending_review_7d=42.00% archive_30d=19.00% prune_30d=3.00% review_packet=review_packet_ready approval=pending_human_review measured=not_measured_requires_holdout_or_post_action_outcomes"
            )
        );
        assert!(summary.task_graph_projection_operator_summary.is_none());
        assert!(summary.project_task_tree_summary.is_none());
        assert!(summary.project_task_ledger_summary.is_none());
        assert!(summary.task_graph_projection_validation.is_none());
    }

    #[test]
    fn observe_snapshot_summary_prefers_repo_reason_restore_over_stale_global_restore() {
        let snapshot = json!({
            "sla": {
                "summary": {
                    "pass": 2,
                    "alert": 0,
                    "critical": 0,
                    "unknown": 0
                }
            },
            "latest_working_state_restore": {
                "working_state_restore": {
                    "included_reasons_summary": "stale_global_exact (9) — Stale global reason should not win.",
                    "latest_decision_trace": {
                        "not_included": [{
                            "strategy": "stale_global_semantic",
                            "reason": "Stale global exclusion should not win."
                        }]
                    }
                }
            },
            "latest_repo_working_state_restore": {
                "working_state_restore": {
                    "included_reasons_summary": "repo_exact (1) — Repo-scoped exact reason must win.",
                    "latest_decision_trace": {
                        "not_included": [{
                            "strategy": "repo_semantic",
                            "count": 2,
                            "reason": "Repo-scoped exclusion trace must win."
                        }]
                    }
                }
            }
        });

        let summary = observe_snapshot_summary(&snapshot);
        assert_eq!(
            summary.included_reasons_summary.as_deref(),
            Some("repo_exact (1) — Repo-scoped exact reason must win.")
        );
        assert_eq!(
            summary.excluded_reasons_summary.as_deref(),
            Some("repo_semantic (2) — Repo-scoped exclusion trace must win.")
        );
    }

    #[test]
    fn observe_snapshot_summary_does_not_fall_back_to_global_reasons_when_repo_restore_exists() {
        let snapshot = json!({
            "sla": {
                "summary": {
                    "pass": 1,
                    "alert": 0,
                    "critical": 0,
                    "unknown": 0
                }
            },
            "latest_working_state_restore": {
                "working_state_restore": {
                    "included_reasons_summary": "stale_global_exact (9) — Global reason must stay hidden.",
                    "excluded_reasons_summary": "stale_global_semantic — Global exclusion must stay hidden."
                }
            },
            "latest_repo_working_state_restore": {
                "working_state_restore": {
                    "current_goal": "Repo-scoped restore exists, but reason data is absent."
                }
            }
        });

        let summary = observe_snapshot_summary(&snapshot);
        assert!(summary.included_reasons_summary.is_none());
        assert!(summary.excluded_reasons_summary.is_none());
    }

    #[test]
    fn observe_snapshot_summary_prefers_repo_validated_task_graph_projection() {
        let snapshot = json!({
            "sla": {
                "summary": {
                    "pass": 3,
                    "alert": 0,
                    "critical": 0,
                    "unknown": 0
                }
            },
            "latest_working_state_restore": {
                "working_state_restore": {
                    "project_task_tree_summary": "stale global summary",
                    "project_task_ledger_summary": "stale global ledger",
                    "task_graph_projection_validation": {
                        "status": "fallback_to_execctl_ledger",
                        "reason": "legacy_hot_historical_nodes_present",
                        "truth_claim": false
                    }
                }
            },
            "latest_repo_working_state_restore": {
                "working_state_restore": {
                    "project_task_tree_summary": "active: Real active line.; pending_return(1); excluded_legacy(2: 1 deprecated, 1 quarantined)",
                    "project_task_ledger_summary": "active: Real active line.; open(1); pending_return(1); recently_closed(0); archive_candidates(0); excluded_legacy(2: 1 deprecated, 1 quarantined)",
                    "task_graph_projection_validation": {
                        "status": "valid",
                        "validation_state": "valid",
                        "projection_source": "graph_first_sql_validated",
                        "truth_claim": false,
                        "projection_excluded_sql_nodes_count": 2,
                        "deprecated_sql_nodes_count": 1,
                        "quarantined_sql_nodes_count": 1
                    }
                }
            }
        });

        let summary = observe_snapshot_summary(&snapshot);
        assert_eq!(
            summary.task_graph_projection_operator_summary.as_deref(),
            Some(
                "validated graph-first projection • excluded_legacy(2: 1 deprecated, 1 quarantined)"
            )
        );
        assert_eq!(
            summary.project_task_tree_summary.as_deref(),
            Some(
                "active: Real active line.; pending_return(1); excluded_legacy(2: 1 deprecated, 1 quarantined)"
            )
        );
        assert_eq!(
            summary.project_task_ledger_summary.as_deref(),
            Some(
                "active: Real active line.; open(1); pending_return(1); recently_closed(0); archive_candidates(0); excluded_legacy(2: 1 deprecated, 1 quarantined)"
            )
        );
        assert_eq!(
            summary
                .task_graph_projection_validation
                .as_ref()
                .and_then(|value| value["projection_source"].as_str()),
            Some("graph_first_sql_validated")
        );
    }

    #[test]
    fn observe_snapshot_summary_surfaces_task_graph_fallback_without_trusting_stale_summaries() {
        let snapshot = json!({
            "sla": {
                "summary": {
                    "pass": 1,
                    "alert": 1,
                    "critical": 0,
                    "unknown": 0
                }
            },
            "latest_repo_working_state_restore": {
                "working_state_restore": {
                    "project_task_tree_summary": "stale tree summary that should not be trusted",
                    "project_task_ledger_summary": "stale ledger summary that should not be trusted",
                    "task_graph_projection_validation": {
                        "status": "fallback_to_execctl_ledger",
                        "reason": "legacy_hot_historical_nodes_present",
                        "truth_claim": false
                    }
                }
            }
        });

        let summary = observe_snapshot_summary(&snapshot);
        assert_eq!(
            summary.task_graph_projection_operator_summary.as_deref(),
            Some("fallback_to_execctl_ledger • Legacy Hot Historical Nodes Present")
        );
        assert!(summary.project_task_tree_summary.is_none());
        assert!(summary.project_task_ledger_summary.is_none());
        assert_eq!(
            summary
                .task_graph_projection_validation
                .as_ref()
                .and_then(|value| value["truth_claim"].as_bool()),
            Some(false)
        );
    }

    #[test]
    fn observe_snapshot_summary_keeps_preview_limited_projection_validated() {
        let snapshot = json!({
            "sla": {
                "summary": {
                    "pass": 2,
                    "alert": 0,
                    "critical": 0,
                    "unknown": 0
                }
            },
            "latest_repo_working_state_restore": {
                "working_state_restore": {
                    "project_task_tree_summary": "active: Real active line.; open(14)",
                    "project_task_ledger_summary": "active: Real active line.; open(14); pending_return(0)",
                    "task_graph_projection_validation": {
                        "status": "valid",
                        "validation_state": "valid",
                        "projection_source": "graph_first_sql_validated",
                        "truth_claim": false,
                        "warnings": {
                            "projection_preview_limited": true
                        }
                    }
                }
            }
        });

        let summary = observe_snapshot_summary(&snapshot);
        assert_eq!(
            summary.task_graph_projection_operator_summary.as_deref(),
            Some("validated graph-first projection • compact preview limited")
        );
        assert_eq!(
            summary.project_task_tree_summary.as_deref(),
            Some("active: Real active line.; open(14)")
        );
        assert_eq!(
            summary
                .task_graph_projection_validation
                .as_ref()
                .and_then(|value| value["warnings"]["projection_preview_limited"].as_bool()),
            Some(true)
        );
    }

    #[test]
    fn memory_matrix_summary_surfaces_product_eval_contract() {
        let payload = json!({
            "memory_task_matrix": {
                "matrix": "letta_memory_local",
                "display_name": "Letta-style local memory matrix",
                "tasks_total": 8,
                "tasks_passed": 8,
                "tasks_failed": 0,
                "success_rate": 1.0,
                "mean_score": 1.0,
                "p95_ms": 418.778,
                "statistics": {
                    "drift_summary": {
                        "status": "measured"
                    }
                },
                "promotion_law": {
                    "state": "candidate_ready_for_measured_approval"
                },
                "measured_approval": {
                    "state": "approved"
                },
                "gate_failures": [],
                "canonical_eval": {
                    "verdict_counts": {
                        "hit_correct_target": 4,
                        "recovered_useful": 4
                    }
                }
            }
        });

        let summary = memory_matrix_summary(&payload);
        assert_eq!(summary.matrix, "letta_memory_local");
        assert_eq!(summary.display_name, "Letta-style local memory matrix");
        assert_eq!(summary.tasks_total, 8);
        assert_eq!(summary.tasks_passed, 8);
        assert_eq!(summary.tasks_failed, 0);
        assert_eq!(summary.success_rate, 1.0);
        assert_eq!(summary.mean_score, 1.0);
        assert_eq!(summary.p95_ms, 418.778);
        assert_eq!(summary.gate_failures_count, 0);
        assert_eq!(
            summary.compact_verdict_counts,
            "hit_correct_target=4, recovered_useful=4"
        );
        assert_eq!(summary.statistics_drift_status, "measured");
        assert_eq!(
            summary.promotion_law_state,
            "candidate_ready_for_measured_approval"
        );
        assert_eq!(summary.measured_approval_state, "approved");
    }

    #[test]
    fn memory_matrix_summary_fail_closes_missing_policy_states() {
        let payload = json!({
            "memory_task_matrix": {
                "matrix": "letta_memory_local",
                "display_name": "Letta-style local memory matrix",
                "tasks_total": 3,
                "tasks_passed": 3,
                "tasks_failed": 0,
                "success_rate": 1.0,
                "mean_score": 1.0,
                "p95_ms": 120.0,
                "statistics": {
                    "drift_summary": {
                        "status": "measured"
                    }
                },
                "gate_failures": [],
                "canonical_eval": {
                    "verdict_counts": {
                        "hit_correct_target": 3
                    }
                }
            }
        });

        let summary = memory_matrix_summary(&payload);
        assert_eq!(summary.statistics_drift_status, "measured");
        assert_eq!(summary.promotion_law_state, "state_missing");
        assert_eq!(summary.measured_approval_state, "state_missing");
    }

    #[test]
    fn observe_snapshot_matrix_summary_fail_closes_missing_policy_states() {
        let snapshot = json!({
            "latest_memory_task_matrix": {
                "memory_task_matrix": {
                    "statistics": {
                        "drift_summary": {
                            "status": "measured"
                        }
                    }
                }
            }
        });

        assert_eq!(
            observe_snapshot_matrix_summary(
                &snapshot,
                "latest_memory_task_matrix",
                "memory_task_matrix",
            )
            .as_deref(),
            Some("compare=measured promotion=state_missing approval=state_missing")
        );
    }

    #[test]
    fn benchmark_coverage_summary_surfaces_eval_taxonomy_totals() {
        let payload = json!({
            "source": {
                "display_name": "Benchmark Compendium"
            },
            "coverage_counts": {
                "total": 19,
                "materialized": 0,
                "partial": 2,
                "mapped": 12,
                "next_priority": 1,
                "future": 4
            },
            "families": [{
                "next_priorities": [
                    "SWE-bench Verified (swe_bench_verified)",
                    "τ-bench (tau_bench)"
                ]
            }]
        });

        let summary = benchmark_coverage_summary(&payload);
        assert_eq!(summary.source_display_name, "Benchmark Compendium");
        assert_eq!(summary.total_benchmarks, 19);
        assert_eq!(summary.materialized, 0);
        assert_eq!(summary.partial, 2);
        assert_eq!(summary.mapped, 12);
        assert_eq!(summary.next_priority, 1);
        assert_eq!(summary.future, 4);
        assert_eq!(
            summary.next_priorities_summary,
            "SWE-bench Verified (swe_bench_verified), τ-bench (tau_bench)"
        );
    }

    #[test]
    fn benchmark_coverage_tool_result_keeps_summary_and_compact_text_aligned() {
        let payload = json!({
            "source": {
                "display_name": "Benchmark Compendium"
            },
            "coverage_counts": {
                "total": 19,
                "materialized": 0,
                "partial": 2,
                "mapped": 12,
                "next_priority": 1,
                "future": 4
            },
            "families": [{
                "next_priorities": [
                    "SWE-bench Verified (swe_bench_verified)",
                    "τ-bench (tau_bench)"
                ]
            }]
        });

        let summary = benchmark_coverage_summary(&payload);
        let result = tool_result(
            format!(
                "benchmark coverage :: total={} materialized={} partial={} mapped={} next_priority={} future={} next={}",
                summary.total_benchmarks,
                summary.materialized,
                summary.partial,
                summary.mapped,
                summary.next_priority,
                summary.future,
                summary.next_priorities_summary,
            ),
            json!({
                "benchmark_coverage": payload,
                "benchmark_coverage_summary": {
                    "source_display_name": summary.source_display_name,
                    "total_benchmarks": summary.total_benchmarks,
                    "materialized": summary.materialized,
                    "partial": summary.partial,
                    "mapped": summary.mapped,
                    "next_priority": summary.next_priority,
                    "future": summary.future,
                    "next_priorities_summary": summary.next_priorities_summary,
                }
            }),
        );

        assert_eq!(
            result["content"][0]["text"],
            json!(
                "benchmark coverage :: total=19 materialized=0 partial=2 mapped=12 next_priority=1 future=4 next=SWE-bench Verified (swe_bench_verified), τ-bench (tau_bench)"
            )
        );
        assert_eq!(
            result["structuredContent"]["benchmark_coverage_summary"]["total_benchmarks"],
            json!(19)
        );
        assert_eq!(
            result["structuredContent"]["benchmark_coverage_summary"]["next_priorities_summary"],
            json!("SWE-bench Verified (swe_bench_verified), τ-bench (tau_bench)")
        );
    }

    #[test]
    fn context_pack_summary_surfaces_included_and_excluded_reasons() {
        let payload = json!({
            "decision_trace": {
                "included": [{
                    "strategy": "exact_documents",
                    "count": 1,
                    "reason": "Нашлись точные document/path совпадения внутри видимого контура."
                }],
                "not_included": [{
                    "strategy": "semantic_chunks",
                    "reason": "Semantic layer не добавил новых фрагментов после scope и relevance проверки."
                }]
            }
        });

        let summary = context_pack_summary(&payload);
        assert_eq!(
            summary.included_reasons_summary.as_deref(),
            Some(
                "exact_documents (1) — Нашлись точные document/path совпадения внутри видимого контура."
            )
        );
        assert_eq!(
            summary.excluded_reasons_summary.as_deref(),
            Some(
                "semantic_chunks — Semantic layer не добавил новых фрагментов после scope и relevance проверки."
            )
        );
    }

    #[test]
    fn context_pack_contains_primary_project_accepts_cache_reuse_shape() {
        let cache_reuse_payload = json!({
            "context_pack": {
                "project": {
                    "code": "amai"
                },
                "cache_reuse_reference": {
                    "state": "same_thread_context_pack_replay"
                }
            }
        });
        let full_payload = json!({
            "context_pack": {
                "project": {
                    "code": "amai"
                },
                "visible_projects": [
                    { "project_code": "amai" }
                ]
            }
        });
        let wrong_payload = json!({
            "context_pack": {
                "project": {
                    "code": "other"
                }
            }
        });

        assert!(context_pack_contains_primary_project(
            &cache_reuse_payload,
            "amai"
        ));
        assert!(context_pack_contains_primary_project(&full_payload, "amai"));
        assert!(!context_pack_contains_primary_project(
            &wrong_payload,
            "amai"
        ));
    }

    #[test]
    fn snapshot_ignored_critical_filter_accepts_benchmark_contamination_only() {
        let checks = json!([
            {
                "metric": "observability.benchmark_contamination",
                "status": "critical"
            },
            {
                "metric": "postgres.connection_usage_ratio",
                "status": "pass"
            }
        ]);
        let mixed_checks = json!([
            {
                "metric": "observability.benchmark_contamination",
                "status": "critical"
            },
            {
                "metric": "postgres.connection_usage_ratio",
                "status": "critical"
            }
        ]);

        assert!(snapshot_has_only_ignored_critical_metrics(
            &checks,
            &["observability.benchmark_contamination"]
        ));
        assert!(!snapshot_has_only_ignored_critical_metrics(
            &mixed_checks,
            &["observability.benchmark_contamination"]
        ));
    }

    #[test]
    fn token_ledger_mcp_scope_skips_heavy_tail() {
        assert!(!verify_mcp_scope_requires_memory_matrix(
            VerifyMcpScope::TokenLedger
        ));
        assert!(!verify_mcp_scope_requires_warm_cache(
            VerifyMcpScope::TokenLedger
        ));
        assert_eq!(
            verify_mcp_scope_label(VerifyMcpScope::TokenLedger),
            "token-ledger"
        );
    }

    #[test]
    fn full_mcp_scope_keeps_heavy_tail() {
        assert!(verify_mcp_scope_requires_memory_matrix(
            VerifyMcpScope::Full
        ));
        assert!(verify_mcp_scope_requires_warm_cache(VerifyMcpScope::Full));
        assert_eq!(verify_mcp_scope_label(VerifyMcpScope::Full), "full");
    }

    #[test]
    fn mcp_proof_thread_id_is_explicit_proof_scope() {
        let thread_id = new_mcp_proof_thread_id();

        assert!(thread_id.starts_with("proof-mcp-thread-"));
        assert!(thread_id.len() > "proof-mcp-thread-".len());
    }

    #[test]
    fn context_pack_tool_payload_stays_compact_for_model_visible_output() {
        let stats = ContextPackStats {
            context_pack_id: Uuid::parse_str("12345678-1234-5678-9abc-123456789abc").expect("uuid"),
            exact_documents: 2,
            symbol_hits: 1,
            lexical_chunks: 3,
            semantic_chunks: 4,
            cache_hit: true,
            scope_signature: "scope-signature-heavy-value".to_string(),
            timings: ContextPackTimings {
                resolve_scope_ms: 11,
                exact_lookup_ms: 12,
                symbol_lookup_ms: 13,
                lexical_lookup_ms: 14,
                query_embed_ms: 15,
                semantic_search_ms: 16,
                semantic_hydrate_ms: 17,
                ranking_ms: 18,
                provenance_ms: 19,
                pack_assembly_ms: 20,
                cache_lookup_ms: 21,
                serialize_ms: 22,
                persist_ms: 23,
            },
            retrieval_lower_bound_ms_precise: None,
        };

        let compact_stats = context_pack_tool_stats_block(&stats);
        let compact_summary = context_pack_tool_summary(&stats, &json!({}));
        let legacy_stats = json!({
            "context_pack_id": stats.context_pack_id,
            "exact_documents": stats.exact_documents,
            "symbol_hits": stats.symbol_hits,
            "lexical_chunks": stats.lexical_chunks,
            "semantic_chunks": stats.semantic_chunks,
            "cache_hit": stats.cache_hit,
            "scope_signature": stats.scope_signature,
            "timings_ms": {
                "resolve_scope_ms": stats.timings.resolve_scope_ms,
                "cache_lookup_ms": stats.timings.cache_lookup_ms,
                "exact_lookup_ms": stats.timings.exact_lookup_ms,
                "symbol_lookup_ms": stats.timings.symbol_lookup_ms,
                "lexical_lookup_ms": stats.timings.lexical_lookup_ms,
                "query_embed_ms": stats.timings.query_embed_ms,
                "semantic_search_ms": stats.timings.semantic_search_ms,
                "semantic_hydrate_ms": stats.timings.semantic_hydrate_ms,
                "serialize_ms": stats.timings.serialize_ms,
                "persist_ms": stats.timings.persist_ms,
            }
        });
        let legacy_summary = "context pack built for amai:continuity :: docs=2 symbols=1 lexical=3 semantic=4 cache_hit=true included=exact_documents (2) excluded=semantic_chunks";

        assert_eq!(
            compact_stats["retrieval_counts"],
            json!({
                "exact_documents": 2,
                "symbol_hits": 1,
                "lexical_chunks": 3,
                "semantic_chunks": 4,
            })
        );
        assert_eq!(compact_stats["cache_hit"], json!(true));
        assert_eq!(compact_summary, "ctx d=2 s=1 l=3 m=4 c=1");
        assert!(
            serde_json::to_string(&compact_stats)
                .expect("compact stats")
                .len()
                < serde_json::to_string(&legacy_stats)
                    .expect("legacy stats")
                    .len()
        );
        assert!(compact_summary.len() < legacy_summary.len());
    }

    #[test]
    fn context_pack_tool_summary_appends_working_state_warning_when_present() {
        let stats = ContextPackStats {
            context_pack_id: Uuid::parse_str("12345678-1234-5678-9abc-123456789abc").expect("uuid"),
            exact_documents: 2,
            symbol_hits: 1,
            lexical_chunks: 3,
            semantic_chunks: 4,
            cache_hit: false,
            scope_signature: "scope-signature-heavy-value".to_string(),
            timings: ContextPackTimings {
                resolve_scope_ms: 11,
                exact_lookup_ms: 12,
                symbol_lookup_ms: 13,
                lexical_lookup_ms: 14,
                query_embed_ms: 15,
                semantic_search_ms: 16,
                semantic_hydrate_ms: 17,
                ranking_ms: 18,
                provenance_ms: 19,
                pack_assembly_ms: 20,
                cache_lookup_ms: 21,
                serialize_ms: 22,
                persist_ms: 23,
            },
            retrieval_lower_bound_ms_precise: None,
        };

        let compact_summary = context_pack_tool_summary(
            &stats,
            &json!({
                "working_state_write_status": {
                    "status": "degraded_after_primary_write",
                    "warning": "context_pack.refresh_restore_snapshot degraded"
                }
            }),
        );
        assert_eq!(
            compact_summary,
            "ctx d=2 s=1 l=3 m=4 :: context_pack.refresh_restore_snapshot degraded"
        );
    }

    #[test]
    fn context_pack_tool_summary_keeps_cache_hit_prefix_when_warning_is_appended() {
        let stats = ContextPackStats {
            context_pack_id: Uuid::parse_str("12345678-1234-5678-9abc-123456789abc").expect("uuid"),
            exact_documents: 2,
            symbol_hits: 1,
            lexical_chunks: 3,
            semantic_chunks: 4,
            cache_hit: true,
            scope_signature: "scope-signature-heavy-value".to_string(),
            timings: ContextPackTimings {
                resolve_scope_ms: 11,
                exact_lookup_ms: 12,
                symbol_lookup_ms: 13,
                lexical_lookup_ms: 14,
                query_embed_ms: 15,
                semantic_search_ms: 16,
                semantic_hydrate_ms: 17,
                ranking_ms: 18,
                provenance_ms: 19,
                pack_assembly_ms: 20,
                cache_lookup_ms: 21,
                serialize_ms: 22,
                persist_ms: 23,
            },
            retrieval_lower_bound_ms_precise: None,
        };

        let compact_summary = context_pack_tool_summary(
            &stats,
            &json!({
                "working_state_write_status": {
                    "status": "degraded_after_primary_write",
                    "warning": "context_pack.refresh_restore_snapshot degraded"
                }
            }),
        );
        assert_eq!(
            compact_summary,
            "ctx d=2 s=1 l=3 m=4 c=1 :: context_pack.refresh_restore_snapshot degraded"
        );
    }

    #[test]
    fn append_working_state_warning_to_compact_summary_keeps_compact_summary_without_warning() {
        let summary = append_working_state_warning_to_compact_summary(
            "ctx d=1 s=0 l=0 m=0".to_string(),
            &json!({}),
        );
        assert_eq!(summary, "ctx d=1 s=0 l=0 m=0");
    }

    #[test]
    fn append_working_state_warning_to_compact_summary_ignores_whitespace_warning() {
        let summary = append_working_state_warning_to_compact_summary(
            "ctx d=1 s=0 l=0 m=0".to_string(),
            &json!({
                "working_state_write_status": {
                    "warning": "   "
                }
            }),
        );
        assert_eq!(summary, "ctx d=1 s=0 l=0 m=0");
    }

    #[test]
    fn context_pack_tool_result_payload_preserves_write_status_in_structured_and_summary() {
        let stats = ContextPackStats {
            context_pack_id: Uuid::parse_str("12345678-1234-5678-9abc-123456789abc").expect("uuid"),
            exact_documents: 2,
            symbol_hits: 1,
            lexical_chunks: 3,
            semantic_chunks: 4,
            cache_hit: true,
            scope_signature: "scope-signature-heavy-value".to_string(),
            timings: ContextPackTimings {
                resolve_scope_ms: 11,
                exact_lookup_ms: 12,
                symbol_lookup_ms: 13,
                lexical_lookup_ms: 14,
                query_embed_ms: 15,
                semantic_search_ms: 16,
                semantic_hydrate_ms: 17,
                ranking_ms: 18,
                provenance_ms: 19,
                pack_assembly_ms: 20,
                cache_lookup_ms: 21,
                serialize_ms: 22,
                persist_ms: 23,
            },
            retrieval_lower_bound_ms_precise: None,
        };
        let model_visible_payload = json!({
            "context_pack_id": "ctx-1",
            "project": { "code": "amai" },
            "namespace": { "code": "continuity" },
            "working_state_write_status": {
                "status": "degraded_after_primary_write",
                "warning": "context_pack.refresh_restore_snapshot degraded"
            },
            "cache_reuse_reference": {
                "state": "same_thread_context_pack_replay",
                "source_context_pack_id": "ctx-0"
            }
        });
        let context_summary = ContextPackSummary {
            included_reasons_summary: Some("exact_documents=2".to_string()),
            excluded_reasons_summary: Some("semantic_chunks".to_string()),
        };

        let payload =
            context_pack_tool_result_payload(&stats, &model_visible_payload, &context_summary);
        let result = tool_result(payload.summary, payload.structured);

        assert_eq!(
            result["structuredContent"]["context_pack"]["working_state_write_status"]["status"],
            json!("degraded_after_primary_write")
        );
        assert_eq!(
            result["structuredContent"]["context_pack"]["working_state_write_status"]["warning"],
            json!("context_pack.refresh_restore_snapshot degraded")
        );
        assert_eq!(
            result["structuredContent"]["context_pack_summary"]["included_reasons_summary"],
            json!("exact_documents=2")
        );
        assert_eq!(
            result["content"][0]["text"],
            json!("ctx d=2 s=1 l=3 m=4 c=1 :: context_pack.refresh_restore_snapshot degraded")
        );
    }

    #[test]
    fn warm_cache_summary_surfaces_cache_and_layer_totals() {
        let warmed = vec![
            json!({
                "project": "art",
                "cache_hit": true,
                "exact_documents": 2,
                "symbol_hits": 1,
                "lexical_chunks": 3,
                "semantic_chunks": 0,
            }),
            json!({
                "project": "regart",
                "cache_hit": false,
                "exact_documents": 1,
                "symbol_hits": 0,
                "lexical_chunks": 2,
                "semantic_chunks": 4,
            }),
        ];
        let projects = vec!["art".to_string(), "regart".to_string()];

        let summary = warm_cache_summary(&warmed, &projects);
        assert_eq!(summary.project_count, 2);
        assert_eq!(summary.compact_projects, "art, regart");
        assert_eq!(summary.cache_hits, 1);
        assert_eq!(summary.exact_documents, 3);
        assert_eq!(summary.symbol_hits, 1);
        assert_eq!(summary.lexical_chunks, 5);
        assert_eq!(summary.semantic_chunks, 4);
    }

    #[test]
    fn stack_preflight_summary_surfaces_machine_guarantees() {
        let payload = json!({
            "profile_code": "default",
            "profile": {
                "display_name": "Workstation Full",
                "supports_peak_benchmarks": true,
                "start_monitoring_by_default": false,
                "remote_mode_recommended": false
            },
            "host": {
                "logical_cpus": 16,
                "total_memory_gib": 31.5,
                "available_disk_gib": 420.0
            },
            "verdict": "pass",
            "unmet_minimums": [],
            "unmet_recommendations": ["memory below recommendation"]
        });

        let summary = stack_preflight_summary(&payload);
        assert_eq!(summary.profile_code, "default");
        assert_eq!(summary.profile_display_name, "Workstation Full");
        assert_eq!(summary.verdict, "pass");
        assert_eq!(summary.host_logical_cpus, 16);
        assert_eq!(summary.host_total_memory_gib, 31.5);
        assert_eq!(summary.host_available_disk_gib, 420.0);
        assert!(summary.supports_peak_benchmarks);
        assert!(!summary.start_monitoring_by_default);
        assert!(!summary.remote_mode_recommended);
        assert_eq!(summary.unmet_minimums_count, 0);
        assert_eq!(summary.unmet_recommendations_count, 1);
    }

    #[test]
    fn stack_preflight_tool_result_keeps_summary_and_compact_text_aligned() {
        let payload = json!({
            "profile_code": "default",
            "profile": {
                "display_name": "Workstation Full",
                "supports_peak_benchmarks": true,
                "start_monitoring_by_default": false,
                "remote_mode_recommended": false
            },
            "host": {
                "logical_cpus": 16,
                "total_memory_gib": 31.5,
                "available_disk_gib": 420.0
            },
            "verdict": "pass",
            "unmet_minimums": [],
            "unmet_recommendations": ["memory below recommendation"]
        });

        let summary = stack_preflight_summary(&payload);
        let result = tool_result(
            format!(
                "stack preflight :: profile={} verdict={} cpu={} memory={:.2}GiB disk={:.2}GiB peak_benchmarks={} monitoring_default={} remote_recommended={}",
                summary.profile_code,
                summary.verdict,
                summary.host_logical_cpus,
                summary.host_total_memory_gib,
                summary.host_available_disk_gib,
                summary.supports_peak_benchmarks,
                summary.start_monitoring_by_default,
                summary.remote_mode_recommended,
            ),
            json!({
                "preflight_report": payload,
                "preflight_summary": {
                    "profile_code": summary.profile_code,
                    "profile_display_name": summary.profile_display_name,
                    "verdict": summary.verdict,
                    "host_logical_cpus": summary.host_logical_cpus,
                    "host_total_memory_gib": summary.host_total_memory_gib,
                    "host_available_disk_gib": summary.host_available_disk_gib,
                    "supports_peak_benchmarks": summary.supports_peak_benchmarks,
                    "start_monitoring_by_default": summary.start_monitoring_by_default,
                    "remote_mode_recommended": summary.remote_mode_recommended,
                    "unmet_minimums_count": summary.unmet_minimums_count,
                    "unmet_recommendations_count": summary.unmet_recommendations_count,
                }
            }),
        );

        assert_eq!(
            result["content"][0]["text"],
            json!(
                "stack preflight :: profile=default verdict=pass cpu=16 memory=31.50GiB disk=420.00GiB peak_benchmarks=true monitoring_default=false remote_recommended=false"
            )
        );
        assert_eq!(
            result["structuredContent"]["preflight_summary"]["profile_code"],
            json!("default")
        );
        assert_eq!(
            result["structuredContent"]["preflight_summary"]["host_total_memory_gib"],
            json!(31.5)
        );
        assert_eq!(
            result["structuredContent"]["preflight_summary"]["unmet_recommendations_count"],
            json!(1)
        );
    }

    #[test]
    fn list_projects_tool_result_keeps_summary_and_compact_text_aligned() {
        let structured = json!({
            "projects_summary": {
                "codes": ["amai", "bug_bounty"],
                "compact_codes": "amai, bug_bounty",
            },
            "projects": [
                {
                    "project_id": "11111111-1111-1111-1111-111111111111",
                    "code": "amai",
                    "display_name": "Amai",
                    "repo_root": "/home/art/agent-memory-index",
                    "updated_at": "2026-05-06T00:00:00Z",
                },
                {
                    "project_id": "22222222-2222-2222-2222-222222222222",
                    "code": "bug_bounty",
                    "display_name": "Bug Bounty",
                    "repo_root": "/home/art/Bug-Bounty",
                    "updated_at": "2026-05-05T00:00:00Z",
                }
            ]
        });

        let result = tool_result(
            format!(
                "registered projects: {} [{}]",
                structured["projects"].as_array().map_or(0, Vec::len),
                structured["projects_summary"]["compact_codes"]
                    .as_str()
                    .unwrap_or("none")
            ),
            structured,
        );

        assert_eq!(
            result["content"][0]["text"],
            json!("registered projects: 2 [amai, bug_bounty]")
        );
        assert_eq!(
            result["structuredContent"]["projects_summary"]["compact_codes"],
            json!("amai, bug_bounty")
        );
        assert_eq!(
            result["structuredContent"]["projects"][0]["code"],
            json!("amai")
        );
    }

    #[test]
    fn list_namespaces_tool_result_keeps_summary_and_compact_text_aligned() {
        let namespace_summary = summarize_namespace_modes(&[
            ("continuity", "local_strict"),
            ("artifacts", "local_strict"),
        ]);
        let structured = json!({
            "project": {
                "code": "amai",
                "display_name": "Amai",
                "repo_root": "/home/art/agent-memory-index",
            },
            "namespaces_summary": {
                "compact_codes": namespace_summary,
            },
            "namespaces": [
                {
                    "namespace_id": "33333333-3333-3333-3333-333333333333",
                    "code": "continuity",
                    "display_name": "Continuity",
                    "retrieval_mode": "local_strict",
                },
                {
                    "namespace_id": "44444444-4444-4444-4444-444444444444",
                    "code": "artifacts",
                    "display_name": "Artifacts",
                    "retrieval_mode": "local_strict",
                }
            ]
        });

        let result = tool_result(
            format!(
                "namespaces for {}: {} [{}]",
                "amai",
                structured["namespaces"].as_array().map_or(0, Vec::len),
                structured["namespaces_summary"]["compact_codes"]
                    .as_str()
                    .unwrap_or("none")
            ),
            structured,
        );

        assert_eq!(
            result["content"][0]["text"],
            json!(format!(
                "namespaces for amai: 2 [{}]",
                summarize_namespace_modes(&[
                    ("continuity", "local_strict"),
                    ("artifacts", "local_strict")
                ])
            ))
        );
        assert_eq!(
            result["structuredContent"]["project"]["code"],
            json!("amai")
        );
        assert_eq!(
            result["structuredContent"]["namespaces"][0]["code"],
            json!("continuity")
        );
    }

    #[test]
    fn protocol_manifest_lists_summary_contracts() {
        let manifest = protocol_manifest();
        assert_eq!(manifest["version"].as_str(), Some("mcp-contract-v2"));
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["tool"].as_str(),
            Some("amai_continuity_startup")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["prompt"].as_str(),
            Some("amai-continuity-startup")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["contract_version"].as_str(),
            Some("continuity-startup-contract-v22")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["must_call_before_substantive_work"].as_bool(),
            Some(true)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["project_binding_rule"].as_str(),
            Some("registered_project_fail_closed")
        );
        let startup_required_fields =
            manifest["startup_contracts"]["project_chat_startup"]["required_summary_fields"]
                .as_array()
                .expect("startup required summary fields");
        assert!(
            startup_required_fields
                .iter()
                .any(|field| field.as_str() == Some("execctl_resume_contract_summary"))
        );
        assert!(
            startup_required_fields
                .iter()
                .any(|field| field.as_str() == Some("execctl_resume_obligation"))
        );
        assert!(
            startup_required_fields
                .iter()
                .any(|field| field.as_str() == Some("startup_execution_gate"))
        );
        assert!(
            startup_required_fields
                .iter()
                .any(|field| field.as_str() == Some("startup_next_action"))
        );
        assert!(
            startup_required_fields
                .iter()
                .any(|field| field.as_str() == Some("execctl_active_lease"))
        );
        assert!(
            startup_required_fields
                .iter()
                .any(|field| field.as_str() == Some("execctl_active_lease_summary"))
        );
        assert!(
            startup_required_fields
                .iter()
                .any(|field| field.as_str() == Some("required_return_task"))
        );
        assert!(
            !startup_required_fields
                .iter()
                .any(|field| field.as_str() == Some("required_task_refs_summary")),
            "private runtime refs summary must not be listed as a public MCP summary field"
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["runtime_state_artifact"]["private_runtime_summary_fields"],
            json!([
                "required_task_refs_summary.count",
                "required_task_refs_summary.integrity_status",
                "required_task_refs_summary.graph_validation_status"
            ])
        );
        for excluded_graph_field in [
            "project_task_tree",
            "project_task_tree_summary",
            "project_task_ledger",
            "project_task_ledger_summary",
            "task_graph_projection_validation",
            "required_task_refs",
            "required_task_refs_integrity",
        ] {
            assert!(
                !startup_required_fields
                    .iter()
                    .any(|field| field.as_str() == Some(excluded_graph_field)),
                "public startup contract must not require {excluded_graph_field}"
            );
        }
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["runtime_state_artifact"]
                ["workspace_runtime_state_artifact_version"]
                .as_str(),
            Some("workspace-startup-runtime-state-v4")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["agent_workflow_guard"]
                ["guard_version"]
                .as_str(),
            Some("agent-workflow-guard-v2")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["agent_workflow_guard"]
                ["planning"]["specialist_consensus_required_before_implementation"]
                .as_bool(),
            Some(true)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["agent_workflow_guard"]
                ["team_critique"]["approval_status_label_before_implementation"]
                .as_str(),
            Some("согласовано, замечаний нет")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["agent_workflow_guard"]
                ["team_verification"]["approval_status_label_after_verification"]
                .as_str(),
            Some("недостатков не найдено")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["agent_workflow_guard"]
                ["promotion_identity"]["runtime_state_field"]
                .as_str(),
            Some("workflow_promotion_state")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["agent_workflow_guard"]
                ["promotion_identity"]["source_event_match_required"]
                .as_bool(),
            Some(true)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["agent_workflow_guard"]
                ["promotion_identity"]["workflow_promotion_event_id_field"]
                .as_str(),
            Some("workflow_promotion_event_id")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["agent_workflow_guard"]
                ["promotion_identity"]["workflow_promotion_event_id_required"]
                .as_bool(),
            Some(true)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["agent_workflow_guard"]
                ["implementation"]["per_item_specialist_bughunter_review_required"]
                .as_bool(),
            Some(true)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["agent_workflow_guard"]
                ["report_gate"]["workflow_before_report_guard_command"]
                .as_str(),
            Some("./scripts/proof_workflow_before_report.sh")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["agent_workflow_guard"]
                ["external_reference_policy"]["source_allowlist_kind"]
                .as_str(),
            Some("official_or_primary_sources_only")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["agent_workflow_guard"]
                ["external_reference_policy"]
                ["local_corroboration_required_before_truth_or_runtime_change"]
                .as_bool(),
            Some(true)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["agent_workflow_guard"]
                ["report_gate"]["specialist_signoff_guard_command"]
                .as_str(),
            Some("./scripts/proof_specialist_signoff.sh")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["agent_workflow_guard"]
                ["report_gate"]["specialist_signoff_materialize_command"]
                .as_str(),
            Some("./scripts/materialize_specialist_signoff.sh")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["agent_workflow_guard"]
                ["report_gate"]["specialist_signoff_trust_provision_command"]
                .as_str(),
            Some("./scripts/provision_specialist_signoff_trust.sh")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["agent_workflow_guard"]
                ["report_gate"]["report_allowed_requires_all_green"]
                .as_bool(),
            Some(true)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["agent_workflow_guard"]
                ["language_policy"]["subagent_language"]
                .as_str(),
            Some("en")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["runtime_state_artifact"]
                ["startup_execution_gate_field"]
                .as_str(),
            Some("startup_execution_gate")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["runtime_state_artifact"]
                ["startup_execution_gate_version"]
                .as_str(),
            Some("startup-execution-gate-v1")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["runtime_state_artifact"]
                ["gate_semantics_consistent_field"]
                .as_str(),
            Some("gate_semantics_consistent")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["runtime_state_artifact"]
                ["gate_semantics_consistent_true_required"]
                .as_bool(),
            Some(true)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["runtime_state_artifact"]
                ["inspection_fallback_cli"]["command"]
                .as_str(),
            Some("continuity startup-state")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["runtime_state_artifact"]
                ["inspection_fallback_cli"]["shell_command"]
                .as_str(),
            Some("./scripts/continuity_startup_state.sh")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["runtime_state_artifact"]
                ["inspection_fallback_cli"]["returns_startup_execution_gate"]
                .as_bool(),
            Some(true)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["artifact_enforcement"]
                ["workspace_contract_relative_path"]
                .as_str(),
            Some(".amai/onboarding/project-chat-startup-contract.json")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["artifact_enforcement"]
                ["workspace_contract_required_before_tool_call"]
                .as_bool(),
            Some(true)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["artifact_enforcement"]
                ["missing_or_unreadable_fail_closed"]
                .as_bool(),
            Some(true)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["artifact_enforcement"]
                ["sha256_mismatch_fail_closed"]
                .as_bool(),
            Some(true)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["tool_runtime_reconcile"]
                ["error_class"]
                .as_str(),
            Some("tool_execution_failed")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["tool_runtime_reconcile"]
                ["error_detail_contains"]
                .as_str(),
            Some("no continuity import found for")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["tool_runtime_reconcile"]
                ["transport_error_detail_contains"]
                .as_str(),
            Some("Transport closed")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["tool_runtime_reconcile"]
                ["success_payload_stale_runtime_artifact"]["detect_after_any_success"]
                .as_bool(),
            Some(true)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["tool_runtime_reconcile"]
                ["success_payload_stale_runtime_artifact"]
                ["local_cli_success_replaces_stale_mcp_success"]
                .as_bool(),
            Some(true)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["tool_runtime_reconcile"]
                ["success_payload_stale_runtime_artifact"]["local_cli_unavailable_blocks_report"]
                .as_bool(),
            Some(true)
        );
        assert!(
            manifest["startup_contracts"]["project_chat_startup"]["tool_runtime_reconcile"]
                ["success_payload_stale_runtime_artifact"]["stale_conditions"]
                .as_array()
                .is_some_and(|items| items
                    .iter()
                    .any(|item| item == "missing_agent_workflow_guard"))
        );
        assert!(
            manifest["startup_contracts"]["project_chat_startup"]["tool_runtime_reconcile"]
                ["success_payload_stale_runtime_artifact"]["stale_conditions"]
                .as_array()
                .is_some_and(|items| items
                    .iter()
                    .any(|item| item == "missing_active_lease_source_event_id"))
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["tool_runtime_reconcile"]
                ["local_cli"]["command"]
                .as_str(),
            Some("continuity startup")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["tool_runtime_reconcile"]
                ["local_cli"]["shell_command"]
                .as_str(),
            Some("./scripts/continuity_startup.sh")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["tool_runtime_reconcile"]
                ["local_cli_success_classification"]
                .as_str(),
            Some("stale_embedded_mcp_session")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["tool_runtime_reconcile"]
                ["local_cli_success_replaces_transport_failure"]
                .as_bool(),
            Some(true)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["tool_runtime_reconcile"]
                ["must_request_mcp_reconnect_after_local_success"]
                .as_bool(),
            Some(false)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["tool_runtime_reconcile"]
                ["same_session_continuation_allowed_after_local_success"]
                .as_bool(),
            Some(true)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["tool_runtime_reconcile"]
                ["operator_action_required_after_local_success"]
                .as_bool(),
            Some(false)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["tool_runtime_reconcile"]
                ["reconnect_helper_diagnostic_only_after_local_success"]
                .as_bool(),
            Some(true)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["tool_runtime_reconcile"]
                ["reconnect_helper"]["shell_helper_relative_path"]
                .as_str(),
            Some("./scripts/reconnect_local.sh")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["runtime_state_artifact"]
                ["workspace_runtime_state_relative_path"]
                .as_str(),
            Some(".amai/continuity/project-chat-startup-state.json")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["runtime_state_artifact"]
                ["written_by_tool"]
                .as_str(),
            Some("amai_continuity_startup")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["runtime_state_artifact"]
                ["source_summary_field"]
                .as_str(),
            Some("continuity_startup_summary")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]
                ["startup_execution_gate_enforcement"]["gate_field"]
                .as_str(),
            Some("startup_execution_gate")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]
                ["startup_execution_gate_enforcement"]["must_follow_field"]
                .as_str(),
            Some("must_follow_startup_next_action")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]
                ["startup_execution_gate_enforcement"]["unrelated_work_allowed_field"]
                .as_str(),
            Some("unrelated_work_allowed")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]
                ["startup_execution_gate_enforcement"]
                ["must_read_prompt_text_before_reply_field"]
                .as_str(),
            Some("must_read_prompt_text_before_reply")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]
                ["startup_execution_gate_enforcement"]["required_action_kind_field"]
                .as_str(),
            Some("required_action_kind_when_resume_required")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]
                ["startup_execution_gate_enforcement"]["no_silent_drop_field"]
                .as_str(),
            Some("no_silent_drop")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]
                ["startup_execution_gate_enforcement"]
                ["blocking_true_requires_must_follow"]
                .as_bool(),
            Some(true)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]
                ["startup_execution_gate_enforcement"]
                ["blocking_true_blocks_unrelated_work"]
                .as_bool(),
            Some(true)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]
                ["startup_execution_gate_enforcement"]
                ["must_follow_true_blocks_unrelated_work"]
                .as_bool(),
            Some(true)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]
                ["startup_execution_gate_enforcement"]
                ["unrelated_work_allowed_false_blocks_unrelated_work"]
                .as_bool(),
            Some(true)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]
                ["startup_execution_gate_enforcement"]
                ["must_read_prompt_text_true_requires_prompt_before_reply"]
                .as_bool(),
            Some(true)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]
                ["startup_execution_gate_enforcement"]
                ["required_action_kind_resume_required_value"]
                .as_str(),
            Some("resume_required_return_task")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]
                ["startup_execution_gate_enforcement"]["no_silent_drop_must_be_true"]
                .as_bool(),
            Some(true)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]
                ["startup_execution_gate_enforcement"]
                ["required_task_set_nonempty_when_resume_required"]
                .as_bool(),
            Some(true)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["resume_enforcement"]
                ["obligation_field"]
                .as_str(),
            Some("execctl_resume_obligation")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["resume_enforcement"]
                ["startup_next_action_field"]
                .as_str(),
            Some("startup_next_action")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["resume_enforcement"]
                ["active_lease_field"]
                .as_str(),
            Some("execctl_active_lease")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["resume_enforcement"]
                ["active_lease_owner_state_field"]
                .as_str(),
            Some("lease_owner_state")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["resume_enforcement"]
                ["previous_session_owner_value"]
                .as_str(),
            Some("previous_session_owner")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["resume_enforcement"]
                ["must_resume_required_return_task_before_unrelated_work"]
                .as_bool(),
            Some(true)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["resume_enforcement"]
                ["previous_session_owner_must_follow_startup_next_action"]
                .as_bool(),
            Some(true)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["resume_enforcement"]
                ["required_action_kind_when_resume_required"]
                .as_str(),
            Some("resume_required_return_task")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["resume_enforcement"]
                ["no_silent_drop"]
                .as_bool(),
            Some(true)
        );
        assert_eq!(
            manifest["tool_contracts"]["amai_continuity_startup"]["summary_field"].as_str(),
            Some("continuity_startup_summary")
        );
        assert_eq!(
            manifest["tool_contracts"]["amai_context_pack"]["summary_field"].as_str(),
            Some("context_pack_summary")
        );
        assert_eq!(
            manifest["tool_contracts"]["amai_warm_cache"]["summary_field"].as_str(),
            Some("warm_cache_summary")
        );
        assert_eq!(
            manifest["tool_contracts"]["amai_stack_preflight"]["summary_field"].as_str(),
            Some("preflight_summary")
        );
        assert_eq!(
            manifest["tool_contracts"]["amai_benchmark_coverage"]["summary_field"].as_str(),
            Some("benchmark_coverage_summary")
        );
        assert_eq!(
            manifest["tool_contracts"]["amai_memory_matrix"]["summary_field"].as_str(),
            Some("memory_matrix_summary")
        );
        assert_eq!(
            manifest["prompt_contracts"]["amai-onboarding"]["purpose"].as_str(),
            Some("safe onboarding without mixing projects")
        );
        assert_eq!(
            manifest["prompt_contracts"]["amai-continuity-startup"]["purpose"].as_str(),
            Some(
                "project-scoped startup guidance for continuity restore and live client-budget discipline before each substantive reply"
            )
        );
        let expected_target_pattern = continuity::client_budget_target_chat_command_pattern();
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["contract_version"].as_str(),
            Some("continuity-startup-contract-v22")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["guard_command"]
                .as_str(),
            Some("observe client-budget-gate")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["guard_shell_command"]
                .as_str(),
            Some("./scripts/client_budget_gate.sh")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["guard_summary_field"]
                .as_str(),
            Some("client_budget_reply_gate")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["reply_execution_gate_field"]
                .as_str(),
            Some("reply_execution_gate")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["reply_execution_gate_version"]
                .as_str(),
            Some("client-reply-budget-gate-v1")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["reply_prefix_field"]
                .as_str(),
            Some("reply_prefix")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["reply_prefix_enforcement_flag"]
                .as_str(),
            Some("--enforce-online-reply-prefix")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["required_reply_prefix_source"]
                .as_str(),
            Some("disabled_by_project_policy")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["required_reply_prefix_non_empty"]
                .as_bool(),
            Some(false)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["reply_prefix_preflight_blocks_substantive_reply"]
                .as_bool(),
            Some(false)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["output_prefix_enforcement_mode"]
                .as_str(),
            Some("disabled_by_project_policy")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["output_prefix_host_enforced"]
                .as_bool(),
            Some(false)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["reply_budget_mode_field"]
                .as_str(),
            Some("reply_budget_mode")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["reply_budget_contract_field"]
                .as_str(),
            Some("reply_budget_contract")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["compact_reply_mode_value"]
                .as_str(),
            Some(working_state::CLIENT_REPLY_BUDGET_MODE_COMPACT_HIGH_SIGNAL)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["compact_reply_contract_version"]
                .as_str(),
            Some(working_state::CLIENT_REPLY_BUDGET_CONTRACT_VERSION)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["compact_diagnostics_command"]
                .as_str(),
            Some("observe client-budget-root-cause")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["must_prefer_compact_diagnostics_over_full_snapshot"]
                .as_bool(),
            Some(true)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["guard_enforcement_flag"]
                .as_str(),
            Some("--enforce-reply-gate")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["guard_enforcement_exit_on_blocking"]
                .as_bool(),
            Some(true)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["must_check_before_each_substantive_reply"]
                .as_bool(),
            Some(true)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["max_guard_age_seconds"]
                .as_u64(),
            Some(10)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["blocking_reply_contract_field"]
                .as_str(),
            Some("blocking_reply_contract")
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["blocking_reply_contract_version"]
                .as_str(),
            Some(working_state::CLIENT_BUDGET_BLOCKING_REPLY_CONTRACT_VERSION)
        );
        assert!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["blocking_reply_response_kind"]
                .is_null()
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["blocking_reply_max_sentences"]
                .as_u64(),
            Some(0)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["reply_blocking_removed"]
                .as_bool(),
            Some(true)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["continuity_write_exempt_from_reply_guard"]
                .as_bool(),
            Some(true)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["continuity_write_required_before_rotate"]
                .as_bool(),
            Some(true)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["continuity_write_operations"]
                .as_array()
                .map(|values| values.iter().filter_map(Value::as_str).collect::<Vec<_>>()),
            Some(vec![
                "continuity import",
                "continuity handoff",
                "observe /api/continuity-handoff"
            ])
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["target_control"]["exact_chat_command_pattern"]
                .as_str(),
            Some(expected_target_pattern.as_str())
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["target_control"]["chat_command_prefix"]
                .as_str(),
            Some(continuity::CLIENT_BUDGET_TARGET_CHAT_COMMAND_PREFIX)
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["target_control"]["allowed_target_percents"]
                .as_array()
                .map(|values| values.iter().filter_map(Value::as_u64).collect::<Vec<_>>()),
            Some(continuity::allowed_client_budget_target_values())
        );
        assert_eq!(
            manifest["startup_contracts"]["project_chat_startup"]["live_client_budget_enforcement"]
                ["target_control"]["cli_command"]
                .as_str(),
            Some("continuity client-budget-target")
        );
        assert_eq!(
            manifest["error_contracts"]["tool_execution_failed"]["error_class"].as_str(),
            Some("tool_runtime")
        );
        assert_eq!(
            manifest["error_contracts"]["invalid_params"]["carrier"].as_str(),
            Some("jsonrpc_error_or_tool_is_error")
        );
        let safety_laws = manifest["safety_laws"]
            .as_array()
            .expect("safety laws array");
        assert!(!safety_laws.is_empty());
    }

    #[test]
    fn continuity_startup_prompt_points_to_canonical_tool() {
        let result = prompt_result(json!({
            "name": "amai-continuity-startup",
            "arguments": {
                "project": "art",
                "namespace": "continuity"
            }
        }))
        .expect("prompt result");
        let text = result["messages"][0]["content"]["text"]
            .as_str()
            .unwrap_or_default();
        assert!(text.contains("amai_continuity_startup"));
        assert!(text.contains("pending_return_queue"));
        assert!(text.contains("execctl_resume_contract_summary"));
        assert!(text.contains("execctl_resume_obligation"));
        assert!(text.contains("startup_execution_gate"));
        assert!(text.contains("gate_semantics_consistent"));
        assert!(text.contains("startup_next_action"));
        assert!(text.contains("execctl_active_lease"));
        assert!(text.contains("execctl_active_lease_summary"));
        assert!(text.contains("lease_owner_state"));
        assert!(text.contains("previous_session_owner"));
        assert!(text.contains("resume_required_return_task"));
        assert!(text.contains("tool_execution_failed"));
        assert!(text.contains("no continuity import found for"));
        assert!(text.contains("embedded MCP transport closes"));
        assert!(text.contains("local CLI continuity startup"));
        assert!(text.contains("stale embedded MCP session"));
    }

    #[test]
    fn public_startup_prompt_presence_uses_card_redacted_text() {
        let payload = json!({
            "chat_start_restore": {
                "prompt_text": "Карточка: PRIVATE_SKILL_ONLY_SENTINEL"
            }
        });
        assert!(!public_startup_prompt_text_present(&payload));
        assert_eq!(
            startup_execution_gate_for_public_payload(&payload)["must_read_prompt_text_before_reply"],
            json!(false)
        );

        let payload = json!({
            "chat_start_restore": {
                "prompt_text": "CHAT_START_RESTORE\nКарточка: PRIVATE_SKILL_ONLY_SENTINEL"
            }
        });
        assert!(public_startup_prompt_text_present(&payload));
        assert_eq!(
            continuity::compact_start_restore_for_startup_output(&payload["chat_start_restore"])["prompt_text"],
            json!("CHAT_START_RESTORE")
        );
        assert_eq!(
            startup_execution_gate_for_public_payload(&payload)["must_read_prompt_text_before_reply"],
            json!(true)
        );
    }

    #[test]
    fn continuity_startup_summary_redacts_graph_fields_and_preserves_execctl_state() {
        let payload = json!({
            "continuity_startup": {
                "project": { "code": "art" },
                "namespace": { "code": "continuity" }
            },
            "chat_start_restore": {
                "headline": "ExecCtl pending return contour materialized in Amai",
                "next_step": "Continue runtime auto-start guarantees.",
                "restore_confidence": "high",
                "thread_count": 8,
                "prompt_text": "CHAT_START_RESTORE\nProject: Art",
                "execctl_resume_state": "pending_return_queue_present",
                "pending_return_summary": "Same-meter spend control -> Materialize live assistant generation source.",
                "execctl_resume_contract_summary": "return_required(1): Same-meter spend control -> Materialize live assistant generation source.",
                "execctl_resume_obligation": {
                    "resume_state": "return_required",
                    "no_silent_drop": true,
                    "pending_return_count": 1,
                    "active_task_headline": "Continue runtime auto-start guarantees.",
                    "required_return_headline": "Same-meter spend control",
                    "required_return_next_step": "Materialize live assistant generation source.",
                    "required_task_set": [{"task_id": "OBLIGATION_GRAPH_TASK_SET_SENTINEL"}],
                    "required_task_refs": [{"task_id": "OBLIGATION_GRAPH_TASK_SENTINEL"}],
                    "evidence_refs": [{"snippet": "OBLIGATION_GRAPH_SNIPPET_SENTINEL"}]
                },
                "startup_execution_gate": {
                    "gate_version": "startup-execution-gate-v1",
                    "action_kind": "resume_required_return_task",
                    "must_follow_startup_next_action": true,
                    "unrelated_work_allowed": false,
                    "required_task_refs_count": 1,
                    "required_task_refs_integrity_status": "resolved",
                    "required_task_refs_graph_validation_status": "valid",
                    "graph_validation": {"snippet": "GATE_GRAPH_SNIPPET_SENTINEL"}
                },
                "startup_next_action": {
                    "action_kind": "resume_required_return_task",
                    "blocking": true,
                    "headline": "Same-meter spend control",
                    "next_step": "Materialize live assistant generation source.",
                    "required_task_set": [{"task_id": "ACTION_GRAPH_TASK_SET_SENTINEL"}],
                    "required_task_refs": [{"task_id": "ACTION_GRAPH_TASK_SENTINEL"}],
                    "required_task_refs_integrity": {"evidence_refs": [{"snippet": "ACTION_GRAPH_SNIPPET_SENTINEL"}]},
                    "action_bundle": {"graph_projection": {"snippet": "ACTION_BUNDLE_GRAPH_SNIPPET_SENTINEL"}}
                },
                "startup_next_action_summary": "resume_required_return_task: Same-meter spend control -> Materialize live assistant generation source.",
                "execctl_active_lease": {
                    "lease_owner_state": "previous_session_owner",
                    "headline": "Continue runtime auto-start guarantees.",
                    "next_step": "Re-enter the active workline.",
                    "storage_lane": "ami.execctl_task_leases",
                    "owner_session_id": "LEASE_OWNER_SESSION_SENTINEL",
                    "owner_thread_id": "LEASE_OWNER_THREAD_SENTINEL",
                    "agent_scope": "LEASE_AGENT_SCOPE_SENTINEL",
                    "graph_projection": {"snippet": "LEASE_GRAPH_SNIPPET_SENTINEL"},
                    "source_event_id": "EXECCTL_SOURCE_EVENT_SENTINEL"
                },
                "execctl_active_lease_summary": "previous_session_owner: Continue runtime auto-start guarantees. -> Re-enter the active workline.",
                "required_return_task": {
                    "headline": "Same-meter spend control",
                    "next_step": "Materialize live assistant generation source.",
                    "task_id": "RETURN_TASK_ID_SENTINEL",
                    "evidence_refs": [{"snippet": "RETURN_TASK_SNIPPET_SENTINEL"}]
                },
                "required_task_set": [
                    "Materialize live assistant generation source.",
                    "Reconcile downstream startup consumers."
                ],
                "required_task_set_summary": "2 задач(и): Materialize live assistant generation source.",
                "required_task_refs": [{
                    "task_id": "REQUIRED_TASK_REF_SENTINEL",
                    "authoritative_event_id": "REQUIRED_TASK_EVENT_SENTINEL",
                    "headline": "Required task ref headline",
                    "next_step": "Resume the required task",
                    "sequence": 1,
                    "queued_at_epoch_ms": 1775412360000u64,
                    "resume_state": "required",
                    "queued_reason": "pending_return",
                    "source_parent_task_id": "REQUIRED_PARENT_TASK_SENTINEL",
                    "source_parent_event_id": "REQUIRED_PARENT_EVENT_SENTINEL",
                    "source_parent_kind": "execctl_required_return",
                    "source_kind": "execctl_task_ledger",
                    "truth_claim": false,
                    "evidence_refs": [{"snippet": "REQUIRED_TASK_REF_SNIPPET_SENTINEL"}]
                }],
                "required_task_refs_integrity": {
                    "version": "required-task-refs-integrity-v1",
                    "status": "resolved",
                    "reason": "queue_links_verified",
                    "count": 1,
                    "truth_claim": false,
                    "fingerprint": "REQUIRED_TASK_REFS_INTEGRITY_SENTINEL",
                    "source": {
                        "parent_task_id": "REQUIRED_PARENT_TASK_SENTINEL",
                        "parent_event_id": "REQUIRED_PARENT_EVENT_SENTINEL",
                        "evidence_refs": [{"snippet": "INTEGRITY_SOURCE_SNIPPET_SENTINEL"}]
                    },
                    "graph_validation": {
                        "status": "valid",
                        "reason": "required_refs_match_graph",
                        "validated_required_task_refs_count": 1,
                        "truth_claim": false,
                        "source_truth_tables": ["ami.task_nodes", "ami.task_events"],
                        "evidence_refs": [{"snippet": "INTEGRITY_GRAPH_SNIPPET_SENTINEL"}]
                    }
                },
                "project_task_tree": {
                    "open_tasks_count": 2,
                    "nodes": [
                        {
                            "task_role": "active",
                            "headline": "Continue runtime auto-start guarantees.",
                            "task_id": "GRAPH_TREE_TASK_ID_SENTINEL",
                            "evidence_refs": [{
                                "evidence_node_id": "GRAPH_EVIDENCE_NODE_SENTINEL",
                                "snippet": "GRAPH_TREE_SNIPPET_SENTINEL"
                            }]
                        },
                        {"task_role": "pending_return", "headline": "Same-meter spend control"}
                    ]
                },
                "project_task_tree_summary": "GRAPH_TREE_SUMMARY_SENTINEL",
                "project_task_ledger": {
                    "open_tasks_count": 2,
                    "historical_handoffs_count": 3,
                    "entries": [{
                        "task_role": "active",
                        "headline": "Continue runtime auto-start guarantees.",
                        "task_id": "GRAPH_LEDGER_TASK_ID_SENTINEL",
                        "evidence_refs": [{"snippet": "GRAPH_LEDGER_SNIPPET_SENTINEL"}]
                    }]
                },
                "project_task_ledger_summary": "GRAPH_LEDGER_SUMMARY_SENTINEL",
                "task_graph_projection_validation": {
                    "status": "fallback_to_execctl_ledger",
                    "reason": "GRAPH_VALIDATION_REASON_SENTINEL",
                    "truth_claim": false
                },
                "included_reasons_summary": "exact_documents (1) — Exact layer matched.",
                "excluded_reasons_summary": "semantic_chunks — Semantic layer abstained."
            }
        });
        let summary = continuity_startup_summary(&payload);
        assert_eq!(summary.project_code, "art");
        assert_eq!(summary.namespace_code, "continuity");
        assert_eq!(summary.execctl_resume_state, "return_required");
        assert!(summary.prompt_text_present);
        assert_eq!(summary.thread_count, 8);
        assert!(
            summary
                .pending_return_summary
                .as_deref()
                .is_some_and(|value| value.contains("Same-meter spend control"))
        );
        assert!(
            summary
                .execctl_resume_contract_summary
                .as_deref()
                .is_some_and(|value| value.contains("return_required(1)"))
        );
        assert_eq!(
            summary.execctl_resume_obligation["resume_state"],
            json!("return_required")
        );
        assert_eq!(
            summary.execctl_resume_obligation["required_return_headline"],
            json!("Same-meter spend control")
        );
        assert_eq!(
            summary.startup_execution_gate["action_kind"],
            json!("resume_required_return_task")
        );
        assert_eq!(
            summary.startup_execution_gate["must_follow_startup_next_action"],
            json!(true)
        );
        assert_eq!(
            summary.startup_next_action["action_kind"],
            json!("resume_required_return_task")
        );
        assert!(
            summary
                .startup_next_action_summary
                .as_deref()
                .is_some_and(|value| value.contains("resume_required_return_task"))
        );
        assert_eq!(
            summary.execctl_active_lease["storage_lane"],
            json!("ami.execctl_task_leases")
        );
        assert!(
            summary
                .execctl_active_lease_summary
                .as_deref()
                .is_some_and(|value| value.contains("previous_session_owner"))
        );
        assert_eq!(
            summary.required_return_task["headline"],
            json!("Same-meter spend control")
        );
        assert_eq!(
            summary.required_task_set[0],
            json!("Materialize live assistant generation source.")
        );
        assert!(
            summary
                .required_task_set_summary
                .as_deref()
                .is_some_and(|value| value.contains("2 задач(и)"))
        );
        let public_summary = continuity_startup_summary_json(&payload);
        for field in [
            "required_task_refs",
            "required_task_refs_integrity",
            "required_task_refs_summary",
            "project_task_tree",
            "project_task_tree_summary",
            "project_task_ledger",
            "project_task_ledger_summary",
            "task_graph_projection_validation",
        ] {
            assert!(
                public_summary.get(field).is_none(),
                "public summary leaked {field}"
            );
        }
        let serialized = serde_json::to_string(&public_summary).expect("serialize public summary");
        for sentinel in [
            "REQUIRED_TASK_REF_SENTINEL",
            "REQUIRED_TASK_REF_SNIPPET_SENTINEL",
            "REQUIRED_TASK_REFS_INTEGRITY_SENTINEL",
            "OBLIGATION_GRAPH_TASK_SET_SENTINEL",
            "OBLIGATION_GRAPH_TASK_SENTINEL",
            "OBLIGATION_GRAPH_SNIPPET_SENTINEL",
            "GATE_GRAPH_SNIPPET_SENTINEL",
            "ACTION_GRAPH_TASK_SET_SENTINEL",
            "ACTION_GRAPH_TASK_SENTINEL",
            "ACTION_GRAPH_SNIPPET_SENTINEL",
            "ACTION_BUNDLE_GRAPH_SNIPPET_SENTINEL",
            "LEASE_OWNER_SESSION_SENTINEL",
            "LEASE_OWNER_THREAD_SENTINEL",
            "LEASE_AGENT_SCOPE_SENTINEL",
            "LEASE_GRAPH_SNIPPET_SENTINEL",
            "EXECCTL_SOURCE_EVENT_SENTINEL",
            "RETURN_TASK_ID_SENTINEL",
            "RETURN_TASK_SNIPPET_SENTINEL",
            "GRAPH_TREE_TASK_ID_SENTINEL",
            "GRAPH_EVIDENCE_NODE_SENTINEL",
            "GRAPH_TREE_SNIPPET_SENTINEL",
            "GRAPH_TREE_SUMMARY_SENTINEL",
            "GRAPH_LEDGER_TASK_ID_SENTINEL",
            "GRAPH_LEDGER_SNIPPET_SENTINEL",
            "GRAPH_LEDGER_SUMMARY_SENTINEL",
            "GRAPH_VALIDATION_REASON_SENTINEL",
        ] {
            assert!(
                !serialized.contains(sentinel),
                "public summary leaked {sentinel}"
            );
        }
        assert_eq!(
            public_summary["startup_execution_gate"]["required_action_kind_when_resume_required"],
            json!("resume_required_return_task")
        );
        assert_eq!(
            public_summary["execctl_active_lease"]["lease_owner_state"],
            json!("previous_session_owner")
        );
        assert_eq!(
            public_summary["required_return_task"]["headline"],
            json!("Same-meter spend control")
        );
        assert_eq!(
            public_summary["required_task_set"][0],
            json!("Materialize live assistant generation source.")
        );
        assert!(public_summary["execctl_resume_obligation"]["required_task_set"].is_null());
        assert!(public_summary["startup_next_action"]["required_task_set"].is_null());

        let runtime_summary = continuity_startup_runtime_summary_json(&payload);
        assert_eq!(
            runtime_summary["required_task_refs_summary"]["count"],
            json!(1)
        );
        assert_eq!(
            runtime_summary["required_task_refs_summary"]["integrity_status"],
            json!("resolved")
        );
        assert_eq!(
            runtime_summary["required_task_refs_summary"]["graph_validation_status"],
            json!("valid")
        );
        assert_eq!(
            runtime_summary["startup_next_action"]["no_silent_drop"],
            json!(true)
        );
        assert_eq!(
            runtime_summary["execctl_active_lease"]["source_event_id"],
            json!("EXECCTL_SOURCE_EVENT_SENTINEL")
        );
        for field in [
            "required_task_refs",
            "required_task_refs_integrity",
            "project_task_tree",
            "project_task_tree_summary",
            "project_task_ledger",
            "project_task_ledger_summary",
            "task_graph_projection_validation",
        ] {
            if field.starts_with("project_task_") {
                assert!(runtime_summary.get(field).is_some());
                assert!(runtime_summary[field].is_null());
            } else {
                assert!(runtime_summary.get(field).is_none());
            }
        }
        let runtime_serialized =
            serde_json::to_string(&runtime_summary).expect("serialize runtime summary");
        for sentinel in [
            "REQUIRED_TASK_REF_SENTINEL",
            "REQUIRED_TASK_EVENT_SENTINEL",
            "REQUIRED_TASK_REF_SNIPPET_SENTINEL",
            "OBLIGATION_GRAPH_TASK_SET_SENTINEL",
            "OBLIGATION_GRAPH_TASK_SENTINEL",
            "OBLIGATION_GRAPH_SNIPPET_SENTINEL",
            "GATE_GRAPH_SNIPPET_SENTINEL",
            "ACTION_GRAPH_TASK_SET_SENTINEL",
            "ACTION_GRAPH_TASK_SENTINEL",
            "ACTION_GRAPH_SNIPPET_SENTINEL",
            "ACTION_BUNDLE_GRAPH_SNIPPET_SENTINEL",
            "LEASE_OWNER_SESSION_SENTINEL",
            "LEASE_OWNER_THREAD_SENTINEL",
            "LEASE_AGENT_SCOPE_SENTINEL",
            "LEASE_GRAPH_SNIPPET_SENTINEL",
            "RETURN_TASK_ID_SENTINEL",
            "RETURN_TASK_SNIPPET_SENTINEL",
            "REQUIRED_TASK_REFS_INTEGRITY_SENTINEL",
            "REQUIRED_PARENT_TASK_SENTINEL",
            "REQUIRED_PARENT_EVENT_SENTINEL",
            "INTEGRITY_SOURCE_SNIPPET_SENTINEL",
            "INTEGRITY_GRAPH_SNIPPET_SENTINEL",
            "GRAPH_TREE_TASK_ID_SENTINEL",
            "GRAPH_EVIDENCE_NODE_SENTINEL",
            "GRAPH_TREE_SNIPPET_SENTINEL",
            "GRAPH_TREE_SUMMARY_SENTINEL",
            "GRAPH_LEDGER_TASK_ID_SENTINEL",
            "GRAPH_LEDGER_SNIPPET_SENTINEL",
            "GRAPH_LEDGER_SUMMARY_SENTINEL",
            "GRAPH_VALIDATION_REASON_SENTINEL",
        ] {
            assert!(
                !runtime_serialized.contains(sentinel),
                "runtime summary leaked {sentinel}"
            );
        }
    }

    #[test]
    fn continuity_startup_summary_preserves_missing_required_task_set_as_drift() {
        let payload = json!({
            "continuity_startup": {
                "project": { "code": "art" },
                "namespace": { "code": "continuity" }
            },
            "chat_start_restore": {
                "headline": "Current active line",
                "next_step": "Continue foundation work.",
                "restore_confidence": "medium",
                "prompt_text": "CHAT_START_RESTORE\nCurrent active line",
                "execctl_resume_state": "clear",
                "startup_next_action": {
                    "action_kind": "continue_active_workline",
                    "blocking": false
                }
            }
        });

        let summary = continuity_startup_summary(&payload);

        assert!(summary.required_task_set.is_null());
        assert!(summary.required_task_set_summary.is_none());
        assert!(summary.execctl_resume_obligation["required_task_set"].is_null());
        assert!(summary.execctl_resume_obligation["required_task_set_count"].is_null());
        assert!(summary.startup_execution_gate["required_task_set_count"].is_null());
        assert!(summary.startup_execution_gate["required_task_set_present"].is_null());
        assert!(summary.startup_execution_gate["must_preserve_required_task_set"].is_null());
    }

    #[test]
    fn validate_startup_tool_result_rejects_nested_graph_payload_outside_summary() {
        let safe_result = json!({
            "continuity_startup": {"summary_only": true},
            "chat_start_restore": {
                "summary_only": true,
                "prompt_text": "CHAT_START_RESTORE\nCurrent active line"
            },
            "delivery_surface_restore": {
                "summary_only": true,
                "prompt_text": "CHAT_START_RESTORE\nCurrent active line"
            },
            "working_state_restore": {
                "summary_only": true,
                "current_goal": "Current active line",
                "state_lineage": {"authoritative_event_id": "evt-123"}
            },
            "tool_runtime_reconcile": null,
            "continuity_startup_summary": {
                "project_code": "amai",
                "prompt_text_present": true,
                "startup_next_action": {"action_kind": "continue_active_workline"},
                "startup_execution_gate": {"action_kind": "continue_active_workline"},
                "required_return_task": null,
                "required_task_set": [],
                "required_task_set_summary": null,
                "execctl_active_lease": {"lease_owner_state": "same_session_owner"},
                "execctl_active_lease_summary": "same_session_owner"
            }
        });
        assert!(validate_startup_tool_result(&safe_result, "amai").is_ok());

        for field in ["chat_start_restore", "delivery_surface_restore"] {
            let mut leaked_prompt_card = safe_result.clone();
            leaked_prompt_card[field]["prompt_text"] =
                json!("CHAT_START_RESTORE\nКарточка: PRIVATE_SKILL_PROMPT_SENTINEL");
            let error = validate_startup_tool_result(&leaked_prompt_card, "amai")
                .expect_err("non-principal-bound skill text must not cross in prompt aliases");
            assert!(error.to_string().contains("prompt_text"));
        }

        let mut leaked_skill_card = safe_result.clone();
        leaked_skill_card["working_state_restore"]["skill_execution_card"] = json!({
            "headline": "Procedural card",
            "evidence_refs": [{"snippet": "SKILL_CARD_EVIDENCE_SNIPPET_SENTINEL"}]
        });
        let error = validate_startup_tool_result(&leaked_skill_card, "amai")
            .expect_err("principal-unverified skill cards must not cross the public MCP boundary");
        assert!(error.to_string().contains("skill_execution_card"));

        let mut leaked_tree = safe_result.clone();
        leaked_tree["delivery_surface_restore"]["project_task_tree"] = json!({
            "nodes": [{"task_id": "DELIVERY_GRAPH_TASK_SENTINEL"}]
        });
        let error = validate_startup_tool_result(&leaked_tree, "amai")
            .expect_err("graph projection must not cross through the delivery alias");
        assert!(error.to_string().contains("project_task_tree"));

        for forbidden_key in [
            "canonical_eval",
            "graph_projection",
            "task_graph_projection",
            "repo_root",
            "source_event_id",
            "skill_id",
            "skill_owner_scope",
            "skill_execution_card",
            "skill_execution_card_summary",
        ] {
            let mut leaked = safe_result.clone();
            leaked["working_state_restore"][forbidden_key] = json!({
                "nested": {"sentinel": "PUBLIC_GRAPH_BOUNDARY_SENTINEL"}
            });
            let error = validate_startup_tool_result(&leaked, "amai")
                .expect_err("forbidden graph-related root payload key must fail closed");
            assert!(error.to_string().contains(forbidden_key));
        }

        let mut leaked_root = safe_result.clone();
        leaked_root["unexpected_root_payload"] = json!({"safe_looking": true});
        let error = validate_startup_tool_result(&leaked_root, "amai")
            .expect_err("unknown root fields must fail closed");
        assert!(error.to_string().contains("unexpected_root_payload"));

        let mut missing_working_state = safe_result.clone();
        missing_working_state
            .as_object_mut()
            .expect("structured startup result")
            .remove("working_state_restore");
        let error = validate_startup_tool_result(&missing_working_state, "amai")
            .expect_err("missing working-state field must fail closed");
        assert!(error.to_string().contains("working_state_restore"));

        let mut leaked_runtime_reconcile = safe_result.clone();
        leaked_runtime_reconcile["tool_runtime_reconcile"] = json!({"applied": true});
        let error = validate_startup_tool_result(&leaked_runtime_reconcile, "amai")
            .expect_err("untyped runtime reconcile data must fail closed");
        assert!(error.to_string().contains("tool_runtime_reconcile"));
    }

    #[test]
    fn continuity_startup_tool_result_carries_delivery_surface_restore_alias() {
        let public_payload = json!({
            "continuity_startup": {
                "project": { "code": "amai" },
                "namespace": { "code": "continuity" }
            },
            "chat_start_restore": {
                "headline": "Current active line",
                "next_step": "Continue bounded delivery-surface work.",
                "restore_confidence": "high",
                "thread_count": 1,
                "prompt_text": "CHAT_START_RESTORE\nCurrent active line"
            },
            "delivery_surface_restore": {
                "headline": "Current active line",
                "next_step": "Continue bounded delivery-surface work.",
                "restore_confidence": "high",
                "thread_count": 1,
                "prompt_text": "CHAT_START_RESTORE\nCurrent active line"
            },
            "working_state_restore": {
                "current_goal": "Continue bounded delivery-surface work."
            },
            "tool_runtime_reconcile": {
                "applied": true
            }
        });
        let result = super::tool_result(
            "continuity startup :: amai::continuity".to_string(),
            json!({
                "continuity_startup": public_payload["continuity_startup"].clone(),
                "chat_start_restore": public_payload["chat_start_restore"].clone(),
                "delivery_surface_restore": public_payload["delivery_surface_restore"].clone(),
                "working_state_restore": public_payload["working_state_restore"].clone(),
                "tool_runtime_reconcile": public_payload["tool_runtime_reconcile"].clone(),
                "continuity_startup_summary": {
                    "project_code": "amai",
                    "namespace_code": "continuity",
                    "headline": "Current active line",
                    "next_step": "Continue bounded delivery-surface work."
                }
            }),
        );

        assert_eq!(
            result["structuredContent"]["delivery_surface_restore"],
            result["structuredContent"]["chat_start_restore"]
        );
    }

    #[test]
    fn continuity_startup_tool_result_keeps_summary_and_delivery_surface_contract_aligned() {
        let public_payload = json!({
            "continuity_startup": {
                "project": { "code": "amai" },
                "namespace": { "code": "continuity" }
            },
            "chat_start_restore": {
                "headline": "Current active line",
                "next_step": "Continue bounded delivery-surface work.",
                "restore_confidence": "high",
                "thread_count": 1,
                "prompt_text": "CHAT_START_RESTORE\nCurrent active line"
            },
            "delivery_surface_restore": {
                "headline": "Current active line",
                "next_step": "Continue bounded delivery-surface work.",
                "restore_confidence": "high",
                "thread_count": 1,
                "prompt_text": "CHAT_START_RESTORE\nCurrent active line"
            },
            "working_state_restore": {
                "current_goal": "Continue bounded delivery-surface work."
            },
            "tool_runtime_reconcile": {
                "applied": true
            }
        });
        let result = super::tool_result(
            "continuity startup :: amai::continuity".to_string(),
            json!({
                "continuity_startup": public_payload["continuity_startup"].clone(),
                "chat_start_restore": public_payload["chat_start_restore"].clone(),
                "delivery_surface_restore": public_payload["delivery_surface_restore"].clone(),
                "working_state_restore": public_payload["working_state_restore"].clone(),
                "tool_runtime_reconcile": public_payload["tool_runtime_reconcile"].clone(),
                "continuity_startup_summary": {
                    "project_code": "amai",
                    "namespace_code": "continuity",
                    "headline": "Current active line",
                    "next_step": "Continue bounded delivery-surface work."
                }
            }),
        );

        assert_eq!(
            result["content"][0]["text"],
            json!("continuity startup :: amai::continuity")
        );
        assert_eq!(
            result["structuredContent"]["continuity_startup_summary"]["headline"],
            result["structuredContent"]["chat_start_restore"]["headline"]
        );
        assert_eq!(
            result["structuredContent"]["continuity_startup_summary"]["next_step"],
            result["structuredContent"]["delivery_surface_restore"]["next_step"]
        );
        assert_eq!(
            result["structuredContent"]["delivery_surface_restore"],
            result["structuredContent"]["chat_start_restore"]
        );
    }

    #[test]
    fn continuity_startup_tool_result_preserves_reconciled_restore_payload_shape() {
        let payload = json!({
            "continuity_startup": {
                "project": {
                    "code": "amai",
                    "display_name": "Amai",
                    "repo_root": "/repo"
                },
                "namespace": {
                    "code": "continuity",
                    "display_name": "Continuity"
                }
            },
            "chat_start_restore": {
                "headline": "Current active line",
                "next_step": "Continue bounded delivery-surface work.",
                "restore_confidence": "medium",
                "thread_count": 1,
                "prompt_text": "CHAT_START_RESTORE\nCurrent active line",
                "execctl_resume_state": "return_required",
                "startup_next_action": {
                    "action_kind": "resume_required_return_task",
                    "blocking": true,
                    "resume_state": "return_required",
                    "no_silent_drop": true
                },
                "execctl_active_lease": {
                    "lease_owner_state": "previous_session_owner",
                    "source_event_id": "evt_123",
                    "headline": "Current active line",
                    "next_step": "Continue bounded delivery-surface work.",
                    "storage_lane": "ami.execctl_task_leases"
                }
            },
            "working_state_restore": {
                "current_goal": "Current active line",
                "next_step": "Continue bounded delivery-surface work.",
                "restore_confidence": "medium",
                "state_lineage": {
                    "authoritative_event_id": "evt_123",
                    "session_id": "sess_123"
                }
            }
        });
        let payload = super::attach_continuity_startup_tool_runtime_reconcile(
            payload,
            json!({
                "applied": true,
                "classification": "stale_embedded_mcp_session",
                "continue_from_local_startup_payload": true,
                "same_session_continuation_allowed": true,
                "operator_action_required": false,
                "mcp_reconnect_required": false,
                "reconnect_helper_diagnostic_only": true
            }),
        );

        let public_payload = continuity::compact_continuity_startup_public_payload(&payload);
        let summary_json = super::continuity_startup_summary_json(&payload);
        let result = super::tool_result(
            "continuity startup :: amai::continuity".to_string(),
            json!({
                "continuity_startup": public_payload["continuity_startup"].clone(),
                "chat_start_restore": public_payload["chat_start_restore"].clone(),
                "delivery_surface_restore": public_payload["delivery_surface_restore"].clone(),
                "working_state_restore": public_payload["working_state_restore"].clone(),
                "tool_runtime_reconcile": public_payload["tool_runtime_reconcile"].clone(),
                "continuity_startup_summary": summary_json
            }),
        );

        assert_eq!(
            result["structuredContent"]["working_state_restore"]["current_goal"],
            json!("Current active line")
        );
        assert_eq!(
            result["structuredContent"]["working_state_restore"]["state_lineage"]["authoritative_event_id"],
            json!("evt_123")
        );
        assert_eq!(
            result["structuredContent"]["continuity_startup_summary"]["execctl_resume_state"],
            json!("return_required")
        );
        assert_eq!(
            result["structuredContent"]["continuity_startup_summary"]["restore_confidence"],
            json!("medium")
        );
        assert_eq!(
            result["structuredContent"]["continuity_startup_summary"]["execctl_active_lease"]["source_event_id"],
            json!("evt_123")
        );
    }

    #[test]
    fn continuity_startup_reconcile_subprocess_prefers_release_binary_under_repo_root() {
        let temp_root = std::env::temp_dir().join(format!("amai-mcp-test-{}", Uuid::new_v4()));
        let target_release = temp_root.join("target/release");
        fs::create_dir_all(&target_release).expect("create target/release");
        let release_binary = target_release.join("amai");
        File::create(&release_binary).expect("create release binary");
        let deleted_current_exe = PathBuf::from("/tmp/amai-deleted-binary");

        let selected =
            super::preferred_continuity_startup_reconcile_binary(&temp_root, &deleted_current_exe);

        assert_eq!(selected, release_binary);
        fs::remove_dir_all(&temp_root).expect("remove temp root");
    }

    #[test]
    fn continuity_startup_runtime_audit_repo_root_falls_back_to_payload_project_root() {
        let args = ContinuityStartupToolArgs {
            project: Some("amai".to_string()),
            repo_root: None,
            namespace: "continuity".to_string(),
            delivery_source_kind: "proof".to_string(),
        };
        let payload = json!({
            "continuity_startup": {
                "project": {
                    "code": "amai",
                    "repo_root": "/repo/amai"
                }
            }
        });

        assert_eq!(
            super::continuity_startup_runtime_audit_repo_root(None, &args, &payload),
            Some(PathBuf::from("/repo/amai"))
        );
    }

    #[test]
    fn continuity_startup_runtime_audit_repo_root_prefers_canonical_repo_root() {
        let args = ContinuityStartupToolArgs {
            project: Some("amai".to_string()),
            repo_root: Some("/repo/args".to_string()),
            namespace: "continuity".to_string(),
            delivery_source_kind: "proof".to_string(),
        };
        let payload = json!({
            "continuity_startup": {
                "project": {
                    "code": "amai",
                    "repo_root": "/repo/stale-payload"
                }
            }
        });

        assert_eq!(
            super::continuity_startup_runtime_audit_repo_root(
                Some(Path::new("/repo/canonical")),
                &args,
                &payload
            ),
            Some(PathBuf::from("/repo/canonical"))
        );
    }

    #[test]
    fn stale_success_proof_corruption_removes_required_runtime_event_ids() {
        let temp_root = std::env::temp_dir().join(format!("amai-mcp-state-{}", Uuid::new_v4()));
        let state_dir = temp_root.join(".amai/continuity");
        fs::create_dir_all(&state_dir).expect("create startup state dir");
        let state_path = state_dir.join("project-chat-startup-state.json");
        fs::write(
            &state_path,
            serde_json::to_vec_pretty(&json!({
                "gate_semantics_consistent": true,
                "working_state_restore_lineage": {
                    "authoritative_event_id": "evt"
                },
                "continuity_startup_summary": {
                    "execctl_active_lease": {
                        "source_event_id": "evt"
                    }
                },
                "execctl_active_lease": {
                    "source_event_id": "evt"
                }
            }))
            .expect("encode state"),
        )
        .expect("write startup state");

        super::corrupt_startup_runtime_state_for_stale_success_proof(&temp_root)
            .expect("corrupt startup state");

        let payload: Value = serde_json::from_slice(&fs::read(&state_path).expect("read state"))
            .expect("parse state");
        assert_eq!(payload["gate_semantics_consistent"], json!(false));
        assert!(payload["working_state_restore_lineage"]["authoritative_event_id"].is_null());
        assert!(
            payload["continuity_startup_summary"]["execctl_active_lease"]["source_event_id"]
                .is_null()
        );
        assert!(payload["execctl_active_lease"]["source_event_id"].is_null());
        fs::remove_dir_all(&temp_root).expect("remove temp root");
    }

    #[test]
    fn memory_matrix_tool_result_keeps_summary_and_compact_text_aligned() {
        let payload = json!({
            "memory_task_matrix": {
                "matrix": "letta_memory_local",
                "display_name": "Letta-style local memory matrix",
                "tasks_total": 8,
                "tasks_passed": 8,
                "tasks_failed": 0,
                "success_rate": 1.0,
                "mean_score": 1.0,
                "p95_ms": 418.778,
                "statistics": {
                    "drift_summary": {
                        "status": "measured"
                    }
                },
                "promotion_law": {
                    "state": "candidate_ready_for_measured_approval"
                },
                "measured_approval": {
                    "state": "approved"
                },
                "gate_failures": [],
                "canonical_eval": {
                    "verdict_counts": {
                        "hit_correct_target": 4,
                        "recovered_useful": 4
                    }
                }
            }
        });

        let summary = memory_matrix_summary(&payload);
        let result = tool_result(
            format!(
                "memory matrix :: matrix={} tasks={}/{} failed={} success_rate={:.3} mean_score={:.3} p95_ms={:.3} gate_failures={} verdicts={} compare={} promotion={} approval={}",
                summary.matrix,
                summary.tasks_passed,
                summary.tasks_total,
                summary.tasks_failed,
                summary.success_rate,
                summary.mean_score,
                summary.p95_ms,
                summary.gate_failures_count,
                summary.compact_verdict_counts,
                summary.statistics_drift_status,
                summary.promotion_law_state,
                summary.measured_approval_state,
            ),
            json!({
                "memory_task_matrix": payload["memory_task_matrix"].clone(),
                "memory_matrix_summary": {
                    "matrix": summary.matrix,
                    "display_name": summary.display_name,
                    "tasks_total": summary.tasks_total,
                    "tasks_passed": summary.tasks_passed,
                    "tasks_failed": summary.tasks_failed,
                    "success_rate": summary.success_rate,
                    "mean_score": summary.mean_score,
                    "p95_ms": summary.p95_ms,
                    "gate_failures_count": summary.gate_failures_count,
                    "compact_verdict_counts": summary.compact_verdict_counts,
                    "statistics_drift_status": summary.statistics_drift_status,
                    "promotion_law_state": summary.promotion_law_state,
                    "measured_approval_state": summary.measured_approval_state,
                }
            }),
        );

        assert_eq!(
            result["content"][0]["text"],
            json!(
                "memory matrix :: matrix=letta_memory_local tasks=8/8 failed=0 success_rate=1.000 mean_score=1.000 p95_ms=418.778 gate_failures=0 verdicts=hit_correct_target=4, recovered_useful=4 compare=measured promotion=candidate_ready_for_measured_approval approval=approved"
            )
        );
        assert_eq!(
            result["structuredContent"]["memory_matrix_summary"]["matrix"],
            json!("letta_memory_local")
        );
        assert_eq!(
            result["structuredContent"]["memory_matrix_summary"]["compact_verdict_counts"],
            json!("hit_correct_target=4, recovered_useful=4")
        );
        assert_eq!(
            result["structuredContent"]["memory_matrix_summary"]["promotion_law_state"],
            json!("candidate_ready_for_measured_approval")
        );
    }

    #[test]
    fn observe_snapshot_tool_result_keeps_summary_and_compact_text_aligned() {
        let snapshot = json!({
            "sla": {
                "summary": {
                    "pass": 7,
                    "alert": 1,
                    "critical": 0,
                    "unknown": 2
                }
            },
            "continuity_correctness_model": {
                "summary": {
                    "status": "pass",
                    "verified_probes": 4,
                    "probe_count": 4
                }
            },
            "compatibility": {
                "profile": "vscode",
                "compatible": true
            },
            "latest_working_state_restore": {
                "working_state_restore": {
                    "included_reasons_summary": "stale_global_exact (9) — Stale global reason must stay hidden.",
                    "excluded_reasons_summary": "stale_global_semantic — Stale global exclusion must stay hidden."
                }
            },
            "latest_repo_working_state_restore": {
                "working_state_restore": {
                    "included_reasons_summary": "exact_documents (1) — Exact layer matched.",
                    "excluded_reasons_summary": "semantic_chunks — Semantic layer abstained.",
                    "project_task_tree_summary": "active: Runtime auto-start guarantee.; pending_return(1); excluded_legacy(2: 1 deprecated, 1 quarantined)",
                    "project_task_ledger_summary": "active: Runtime auto-start guarantee.; open(1); pending_return(1); recently_closed(0); archive_candidates(0); excluded_legacy(2: 1 deprecated, 1 quarantined)",
                    "task_graph_projection_validation": {
                        "status": "valid",
                        "validation_state": "valid",
                        "projection_source": "graph_first_sql_validated",
                        "truth_claim": false,
                        "projection_excluded_sql_nodes_count": 2,
                        "deprecated_sql_nodes_count": 1,
                        "quarantined_sql_nodes_count": 1
                    }
                }
            },
            "latest_memory_task_matrix": {
                "memory_task_matrix": {
                    "statistics": {
                        "drift_summary": { "status": "measured" }
                    },
                    "promotion_law": { "state": "candidate_ready_for_measured_approval" },
                    "measured_approval": { "state": "approved"   }
                }
            },
            "latest_mcp_task_matrix": {
                "mcp_task_matrix": {
                    "statistics": {
                        "drift_summary": { "status": "measured" }
                    },
                    "promotion_law": { "state": "blocked_benchmark_gates" },
                    "measured_approval": { "state": "not_applicable" }
                }
            },
            "governance_surface": {
                "lifecycle_risk_summary": {
                    "status": "advisory",
                    "project_code": "amai",
                    "namespace_code": "continuity",
                    "top_expected_next_state": "pending_review",
                    "max_pending_review_risk_7d": 0.42,
                    "max_archive_risk_30d": 0.19,
                    "max_prune_risk_30d": 0.03,
                    "lifecycle_policy_review_summary": {
                        "status": "advisory",
                        "review_packet_state": "review_packet_ready",
                        "approval_state": "pending_human_review",
                        "measured_improvement_state": "not_measured_requires_holdout_or_post_action_outcomes"
                    }
                }
            }
        });

        let summary = observe_snapshot_summary(&snapshot);
        let result = tool_result(
            super::observe_snapshot_summary_text(&summary),
            json!({
                "snapshot": snapshot,
                "observe_snapshot_summary": super::observe_snapshot_summary_json(&summary)
            }),
        );

        assert_eq!(
            result["content"][0]["text"],
            json!(
                "observe snapshot :: pass=7 alert=1 critical=0 unknown=2 compatibility=vscode:ok continuity=4/4:pass included=exact_documents (1) — Exact layer matched. excluded=semantic_chunks — Semantic layer abstained. task_graph=validated graph-first projection • excluded_legacy(2: 1 deprecated, 1 quarantined) memory_matrix=compare=measured promotion=candidate_ready_for_measured_approval approval=approved mcp_matrix=compare=measured promotion=blocked_benchmark_gates approval=not_applicable lifecycle_risk=scope=amai/continuity next=pending_review pending_review_7d=42.00% archive_30d=19.00% prune_30d=3.00% review_packet=review_packet_ready approval=pending_human_review measured=not_measured_requires_holdout_or_post_action_outcomes"
            )
        );
        assert_eq!(
            result["structuredContent"]["observe_snapshot_summary"]["compatibility_profile"],
            json!("vscode")
        );
        assert_eq!(
            result["structuredContent"]["observe_snapshot_summary"]["latest_memory_task_matrix_summary"],
            json!(
                "compare=measured promotion=candidate_ready_for_measured_approval approval=approved"
            )
        );
        assert_eq!(
            result["structuredContent"]["observe_snapshot_summary"]["lifecycle_risk_summary"],
            json!(
                "scope=amai/continuity next=pending_review pending_review_7d=42.00% archive_30d=19.00% prune_30d=3.00% review_packet=review_packet_ready approval=pending_human_review measured=not_measured_requires_holdout_or_post_action_outcomes"
            )
        );
        assert_eq!(
            result["structuredContent"]["observe_snapshot_summary"]["task_graph_projection_operator_summary"],
            json!(
                "validated graph-first projection • excluded_legacy(2: 1 deprecated, 1 quarantined)"
            )
        );
        assert_eq!(
            result["structuredContent"]["observe_snapshot_summary"]["project_task_tree_summary"],
            json!(
                "active: Runtime auto-start guarantee.; pending_return(1); excluded_legacy(2: 1 deprecated, 1 quarantined)"
            )
        );
        assert_eq!(
            result["structuredContent"]["observe_snapshot_summary"]["task_graph_projection_validation"]
                ["projection_source"],
            json!("graph_first_sql_validated")
        );
        assert_eq!(
            result["structuredContent"]["observe_snapshot_summary"]["lifecycle_policy_review_summary"],
            json!({
                "status": "advisory",
                "review_packet_state": "review_packet_ready",
                "approval_state": "pending_human_review",
                "measured_improvement_state": "not_measured_requires_holdout_or_post_action_outcomes"
            })
        );
    }

    #[test]
    fn observe_snapshot_tool_result_surfaces_fallback_without_tree_or_ledger_summary() {
        let snapshot = json!({
            "sla": {
                "summary": {
                    "pass": 3,
                    "alert": 1,
                    "critical": 0,
                    "unknown": 0
                }
            },
            "continuity_correctness_model": {
                "summary": {
                    "status": "pass",
                    "verified_probes": 2,
                    "probe_count": 2
                }
            },
            "compatibility": {
                "profile": "vscode",
                "compatible": true
            },
            "latest_repo_working_state_restore": {
                "working_state_restore": {
                    "project_task_tree_summary": "stale tree summary that should not be trusted",
                    "project_task_ledger_summary": "stale ledger summary that should not be trusted",
                    "task_graph_projection_validation": {
                        "status": "fallback_to_execctl_ledger",
                        "validation_state": "fallback_to_execctl_ledger",
                        "projection_source": "execctl_ledger_fallback",
                        "truth_claim": false,
                        "reason": "legacy_hot_historical_nodes_present"
                    }
                }
            }
        });

        let summary = observe_snapshot_summary(&snapshot);
        let result = tool_result(
            super::observe_snapshot_summary_text(&summary),
            json!({
                "snapshot": snapshot,
                "observe_snapshot_summary": super::observe_snapshot_summary_json(&summary)
            }),
        );

        assert_eq!(
            result["content"][0]["text"],
            json!(
                "observe snapshot :: pass=3 alert=1 critical=0 unknown=0 compatibility=vscode:ok continuity=2/2:pass task_graph=fallback_to_execctl_ledger • Legacy Hot Historical Nodes Present"
            )
        );
        assert_eq!(
            result["structuredContent"]["observe_snapshot_summary"]["task_graph_projection_validation"]
                ["projection_source"],
            json!("execctl_ledger_fallback")
        );
        assert_eq!(
            result["structuredContent"]["observe_snapshot_summary"]["task_graph_projection_operator_summary"],
            json!("fallback_to_execctl_ledger • Legacy Hot Historical Nodes Present")
        );
        assert!(
            result["structuredContent"]["observe_snapshot_summary"]["project_task_tree_summary"]
                .is_null()
        );
        assert!(
            result["structuredContent"]["observe_snapshot_summary"]["project_task_ledger_summary"]
                .is_null()
        );
    }

    #[test]
    fn observe_snapshot_summary_omits_policy_review_when_missing() {
        let snapshot = json!({
            "sla": { "summary": { "pass": 1, "alert": 0, "critical": 0, "unknown": 0 } },
            "continuity_correctness_model": {
                "summary": {
                    "status": "pass",
                    "verified_probes": 1,
                    "probe_count": 1
                }
            },
            "compatibility": { "profile": "vscode", "compatible": true },
            "governance_surface": {
                "lifecycle_risk_summary": {
                    "status": "advisory",
                    "project_code": "amai",
                    "namespace_code": "continuity",
                    "top_expected_next_state": "pending_review",
                    "max_pending_review_risk_7d": 0.42,
                    "max_archive_risk_30d": 0.19,
                    "max_prune_risk_30d": 0.03
                }
            }
        });

        let summary = observe_snapshot_summary(&snapshot);
        assert!(summary.lifecycle_policy_review_summary.is_none());
        assert_eq!(
            summary.lifecycle_risk_summary.as_deref(),
            Some(
                "scope=amai/continuity next=pending_review pending_review_7d=42.00% archive_30d=19.00% prune_30d=3.00%"
            )
        );
    }

    #[test]
    fn attach_continuity_startup_tool_runtime_reconcile_inserts_metadata() {
        let payload = json!({
            "continuity_startup": {
                "project": { "code": "bug_bounty" }
            }
        });
        let attached = super::attach_continuity_startup_tool_runtime_reconcile(
            payload,
            json!({
                "applied": true,
                "classification": "stale_embedded_mcp_session"
            }),
        );
        assert_eq!(
            attached["tool_runtime_reconcile"]["classification"],
            json!("stale_embedded_mcp_session")
        );
        assert_eq!(attached["tool_runtime_reconcile"]["applied"], json!(true));
    }

    #[test]
    fn continuity_startup_workspace_contract_requires_runtime_reconcile_on_sha_mismatch() {
        let temp_root = std::env::temp_dir().join(format!("amai-mcp-contract-{}", Uuid::new_v4()));
        let onboarding_dir = temp_root.join(".amai/onboarding");
        fs::create_dir_all(&onboarding_dir).expect("create onboarding dir");
        let mut contract = super::project_chat_startup_contract();
        contract["tool_runtime_reconcile"]["local_cli"]["command"] = json!("changed-local-cli");
        let contract_sha = super::sha256_hex(
            &serde_json::to_vec(&contract).expect("serialize mutated startup contract"),
        );
        fs::write(
            onboarding_dir.join("project-chat-startup-contract.json"),
            serde_json::to_vec_pretty(&json!({
                "startup_contract": contract,
                "startup_contract_sha256": contract_sha
            }))
            .expect("encode contract"),
        )
        .expect("write contract");

        assert!(
            super::continuity_startup_workspace_contract_requires_runtime_reconcile_for_repo_root(
                &temp_root
            )
            .expect("workspace contract precheck")
        );

        fs::remove_dir_all(&temp_root).expect("cleanup temp root");
    }

    #[tokio::test]
    async fn continuity_startup_workspace_contract_precheck_resolves_project_only_repo_root() {
        load_env_for_postgres_test();
        let cfg = AppConfig::from_env().expect("config");
        let db = postgres::connect_admin(&cfg).await.expect("postgres");
        postgres::bootstrap_schema(&db, &cfg).await.expect("schema");

        let suffix = Uuid::new_v4();
        let workspace_code = format!("mcp_startup_contract_ws_{suffix}");
        let project_code = format!("mcp_startup_contract_project_{suffix}");
        let project_root =
            std::env::temp_dir().join(format!("amai-mcp-startup-contract-root-{suffix}"));
        let onboarding_dir = project_root.join(".amai/onboarding");
        fs::create_dir_all(&onboarding_dir).expect("create onboarding dir");

        postgres::ensure_workspace(&db, &workspace_code, "MCP Startup Contract", "active")
            .await
            .expect("workspace");
        postgres::upsert_project(
            &db,
            &project_code,
            "MCP Startup Contract Project",
            &project_root.display().to_string(),
            Some("main"),
            &workspace_code,
            "project_shared",
            "local_strict",
        )
        .await
        .expect("project");

        let mut contract = super::project_chat_startup_contract();
        contract["tool_runtime_reconcile"]["local_cli_success_classification"] =
            json!("workspace-contract-drift");
        let contract_sha = super::sha256_hex(
            &serde_json::to_vec(&contract).expect("serialize mutated startup contract"),
        );
        fs::write(
            onboarding_dir.join("project-chat-startup-contract.json"),
            serde_json::to_vec_pretty(&json!({
                "startup_contract": contract,
                "startup_contract_sha256": contract_sha
            }))
            .expect("encode contract"),
        )
        .expect("write contract");

        let args = ContinuityStartupToolArgs {
            project: Some(project_code),
            repo_root: None,
            namespace: "continuity".to_string(),
            delivery_source_kind: "proof".to_string(),
        };

        let canonical_repo_root =
            super::continuity_startup_canonical_project_repo_root(&cfg, &args)
                .await
                .expect("canonical project repo root");
        assert_eq!(canonical_repo_root, Some(project_root.clone()));
        assert!(
            super::continuity_startup_workspace_contract_requires_runtime_reconcile(
                canonical_repo_root.as_deref()
            )
            .expect("workspace contract precheck")
        );

        fs::remove_dir_all(&project_root).expect("cleanup project root");
    }

    #[test]
    fn force_stale_startup_test_hook_corrupts_payload_lineage_for_in_memory_audit() {
        let temp_root = std::env::temp_dir().join(format!("amai-mcp-payload-{}", Uuid::new_v4()));
        fs::create_dir_all(temp_root.join(".amai/continuity")).expect("create startup dir");
        unsafe {
            std::env::set_var(
                super::CONTINUITY_STARTUP_STALE_RUNTIME_ARTIFACT_FORCE_ENV,
                "true",
            );
        }

        let args = ContinuityStartupToolArgs {
            project: Some("amai".to_string()),
            repo_root: Some(temp_root.display().to_string()),
            namespace: "continuity".to_string(),
            delivery_source_kind: "proof".to_string(),
        };
        let payload = json!({
            "continuity_startup": {
                "project": {
                    "repo_root": temp_root.display().to_string()
                }
            },
            "chat_start_restore": {
                "execctl_active_lease": {
                    "source_event_id": "evt_1"
                }
            },
            "continuity_startup_summary": {
                "execctl_active_lease": {
                    "source_event_id": "evt_1"
                }
            },
            "working_state_restore": {
                "state_lineage": {
                    "authoritative_event_id": "evt_1"
                }
            }
        });

        let mutated =
            super::force_continuity_startup_stale_runtime_artifact_after_success_for_test(
                &args, &payload,
            )
            .expect("mutated payload");

        assert!(
            mutated["working_state_restore"]["state_lineage"]["authoritative_event_id"].is_null()
        );
        assert!(mutated["chat_start_restore"]["execctl_active_lease"]["source_event_id"].is_null());
        assert!(
            mutated["continuity_startup_summary"]["execctl_active_lease"]["source_event_id"]
                .is_null()
        );
        assert_eq!(
            mutated["chat_start_restore"]["headline"],
            json!("STALE PREVIEW HEADLINE MUST NOT LEAK")
        );
        assert_eq!(
            mutated["chat_start_restore"]["next_step"],
            json!("STALE PREVIEW NEXT STEP MUST NOT LEAK")
        );
        assert_eq!(
            mutated["continuity_startup_summary"]["headline"],
            json!("STALE PREVIEW HEADLINE MUST NOT LEAK")
        );
        assert_eq!(
            mutated["continuity_startup_summary"]["next_step"],
            json!("STALE PREVIEW NEXT STEP MUST NOT LEAK")
        );

        unsafe {
            std::env::remove_var(super::CONTINUITY_STARTUP_STALE_RUNTIME_ARTIFACT_FORCE_ENV);
        }
        fs::remove_dir_all(&temp_root).expect("cleanup temp root");
    }

    #[test]
    fn tool_call_request_accepts_meta_field_from_client() {
        let request: super::ToolCallRequest = serde_json::from_value(json!({
            "name": "amai_continuity_startup",
            "arguments": {
                "project": "bug_bounty"
            },
            "_meta": {
                "client": "codex"
            }
        }))
        .expect("decode tool call request with _meta");
        assert_eq!(request.name, "amai_continuity_startup");
        assert_eq!(request.arguments.unwrap()["project"], json!("bug_bounty"));
        assert_eq!(request._meta.unwrap()["client"], json!("codex"));
    }

    #[test]
    fn embedded_mcp_reconnect_helper_surface_uses_explicit_client_env() {
        unsafe {
            std::env::set_var("AMAI_CLIENT_KEY", "codex");
        }
        let surface = super::build_embedded_mcp_reconnect_helper_surface(Path::new("/tmp/amai"));
        unsafe {
            std::env::remove_var("AMAI_CLIENT_KEY");
        }
        assert_eq!(surface["preferred_client_key"], json!("codex"));
        assert_eq!(surface["preferred_client_display_name"], json!("Codex"));
        assert_eq!(
            surface["shell_helper_command"],
            json!("./scripts/reconnect_local.sh --client codex")
        );
        assert_eq!(
            surface["bootstrap_command"],
            json!("./scripts/amai_exec.sh bootstrap reconnect --client codex --yes")
        );
    }

    #[test]
    fn continuity_startup_preview_namespace_error_uses_authoritative_retry() {
        let error = anyhow::anyhow!("continuity namespace not found: continuity");
        assert!(super::continuity_startup_preview_requires_authoritative_retry(&error));
    }

    #[test]
    fn continuity_startup_preview_import_miss_does_not_use_authoritative_retry() {
        let error = anyhow::anyhow!(
            "{} stale import",
            super::CONTINUITY_STARTUP_TOOL_RUNTIME_RECONCILE_DETAIL
        );
        assert!(!super::continuity_startup_preview_requires_authoritative_retry(&error));
    }

    #[test]
    fn continuity_startup_summary_fallback_gate_follows_blocking_rotate_action() {
        let payload = json!({
            "continuity_startup": {
                "project": { "code": "amai" },
                "namespace": { "code": "continuity" }
            },
            "chat_start_restore": {
                "headline": "Rotate into a new clean work surface",
                "next_step": "Open a new clean work surface.",
                "restore_confidence": "high",
                "thread_count": 1,
                "prompt_text": "CHAT_START_RESTORE\nRotate now",
                "execctl_resume_state": "return_required",
                "execctl_resume_obligation": {
                    "resume_state": "return_required",
                    "no_silent_drop": true,
                    "pending_return_count": 1
                },
                "startup_next_action": {
                    "action_kind": "rotate_chat_for_client_budget",
                    "blocking": true,
                    "headline": "Клиентский лимит: сожми текущий чат сейчас",
                    "next_step": "сначала сожми текущий чат; continuity startup используй только как fallback"
                },
                "execctl_active_lease": {
                    "lease_owner_state": "same_session_owner"
                },
                "required_return_task": {
                    "headline": "MCP context pack now replaces verified legacy tool-overhead with truthful structured-content tokens",
                    "next_step": "Continue the >90% Burn guard line from a new clean work surface."
                }
            }
        });

        let summary = continuity_startup_summary(&payload);
        assert_eq!(
            summary.startup_execution_gate["action_kind"],
            json!("rotate_chat_for_client_budget")
        );
        assert_eq!(summary.startup_execution_gate["blocking"], json!(true));
        assert_eq!(
            summary.startup_execution_gate["must_follow_startup_next_action"],
            json!(true)
        );
        assert_eq!(
            summary.startup_execution_gate["unrelated_work_allowed"],
            json!(false)
        );
    }

    #[test]
    fn continuity_startup_summary_fallback_gate_follows_clear_active_action() {
        let payload = json!({
            "continuity_startup": {
                "project": { "code": "amai" },
                "namespace": { "code": "continuity" }
            },
            "chat_start_restore": {
                "headline": "Fix workflow guard execution-trace enforcement",
                "next_step": "Continue the active workline.",
                "restore_confidence": "high",
                "thread_count": 1,
                "prompt_text": "CHAT_START_RESTORE\nFix workflow guard execution-trace enforcement",
                "execctl_resume_state": "clear",
                "execctl_resume_obligation": {
                    "resume_state": "clear",
                    "no_silent_drop": true,
                    "pending_return_count": 0
                },
                "startup_next_action": {
                    "action_kind": "continue_active_workline",
                    "blocking": false,
                    "headline": "Fix workflow guard execution-trace enforcement",
                    "next_step": "Continue the active workline."
                },
                "execctl_active_lease": {
                    "lease_owner_state": "same_session_owner"
                },
                "required_return_task": null,
                "required_task_set": []
            }
        });

        let summary = continuity_startup_summary(&payload);
        assert_eq!(
            summary.startup_execution_gate["action_kind"],
            json!("continue_active_workline")
        );
        assert_eq!(summary.startup_execution_gate["blocking"], json!(false));
        assert_eq!(
            summary.startup_execution_gate["must_follow_startup_next_action"],
            json!(true)
        );
        assert_eq!(
            summary.startup_execution_gate["unrelated_work_allowed"],
            json!(false)
        );
    }

    #[test]
    fn startup_contract_disables_client_budget_blocked_replies() {
        let contract = super::project_chat_startup_contract();
        let enforcement = &contract["live_client_budget_enforcement"];
        assert_eq!(enforcement["reply_blocking_removed"], json!(true));
        assert_eq!(enforcement["tool_turn_blocking_removed"], json!(true));
        let blocking_action_kinds = enforcement["blocking_action_kinds"]
            .as_array()
            .expect("blocking action kinds");
        assert!(blocking_action_kinds.is_empty());

        let allowed_response_kinds = enforcement["blocking_reply_allowed_response_kinds"]
            .as_array()
            .expect("allowed response kinds");
        assert!(allowed_response_kinds.is_empty());

        let allowed_templates = enforcement["blocking_reply_allowed_templates"]
            .as_array()
            .expect("allowed templates");
        assert!(allowed_templates.is_empty());
        assert!(enforcement["blocking_reply_template"].is_null());
        assert!(enforcement["blocking_reply_response_kind"].is_null());
        assert_eq!(enforcement["blocking_reply_max_sentences"], json!(0));
        assert_eq!(
            enforcement["rotate_status_labels"],
            json!(super::CLIENT_TURN_PRESSURE_ROTATE_STATUS_LABELS)
        );
    }

    #[test]
    fn tool_error_result_carries_machine_readable_taxonomy() {
        let result = mcp_tool_error_result(&McpError::tool_not_found("missing_tool"));
        assert_eq!(result["isError"].as_bool(), Some(true));
        assert_eq!(
            result["structuredContent"]["error_taxonomy"]["amai_error_code"].as_str(),
            Some("tool_not_found")
        );
        assert_eq!(
            result["structuredContent"]["error_taxonomy"]["amai_error_class"].as_str(),
            Some("tool_dispatch")
        );
    }

    #[test]
    fn semantic_recall_candidates_are_not_starved_by_a_full_lexical_page() {
        let lexical = (0..8).map(|_| Uuid::new_v4()).collect::<Vec<_>>();
        let semantic = (0..8).map(|_| Uuid::new_v4()).collect::<Vec<_>>();
        let (merged, semantic_ids) =
            super::merge_recall_candidates(lexical, semantic, 8, 0.33, |id| *id);
        assert_eq!(merged.len(), 8);
        assert_eq!(
            semantic_ids.len(),
            3,
            "one third of a full page is reserved for semantic-only hits"
        );
        assert!(merged.iter().any(|id| semantic_ids.contains(id)));
        assert_eq!(
            merged
                .iter()
                .collect::<std::collections::HashSet<_>>()
                .len(),
            8
        );
    }

    #[test]
    fn semantic_recall_fills_sparse_lexical_pages_and_keeps_lexical_fallback() {
        let lexical = vec![Uuid::new_v4()];
        let semantic = (0..4).map(|_| Uuid::new_v4()).collect::<Vec<_>>();
        let (merged, semantic_ids) =
            super::merge_recall_candidates(lexical.clone(), semantic, 5, 0.33, |id| *id);
        assert_eq!(merged.len(), 5);
        assert_eq!(semantic_ids.len(), 4);
        let (fallback, fallback_semantic) =
            super::merge_recall_candidates(lexical.clone(), Vec::new(), 5, 0.33, |id| *id);
        assert_eq!(fallback, lexical);
        assert!(fallback_semantic.is_empty());
    }

    #[test]
    fn skill_mcp_tools_require_explicit_project_and_namespace_scope() {
        let tools = super::tool_definitions();
        for (name, required_fields) in [
            (
                "amai_skill_record_trigger",
                vec!["project", "namespace", "skill_card_id"],
            ),
            (
                "amai_skill_record_outcome",
                vec!["project", "namespace", "skill_card_id"],
            ),
            (
                "amai_skill_review",
                vec!["project", "namespace", "skill_card_id"],
            ),
        ] {
            let tool = tools
                .iter()
                .find(|tool| tool["name"] == name)
                .expect("tool exists");
            let required = tool["inputSchema"]["required"]
                .as_array()
                .expect("required array");
            for field in required_fields {
                assert!(
                    required.iter().any(|value| value == field),
                    "{name} must require {field}"
                );
            }
        }
    }

    #[test]
    fn summarize_codes_limits_preview() {
        assert_eq!(summarize_codes(&[]), "none");
        assert_eq!(summarize_codes(&["art", "amai"]), "art, amai");
        assert_eq!(
            summarize_codes(&["art", "amai", "alpha", "beta"]),
            "art, amai, alpha +1 more"
        );
    }

    #[test]
    fn summarize_namespace_modes_shows_mode_preview() {
        assert_eq!(summarize_namespace_modes(&[]), "none");
        assert_eq!(
            summarize_namespace_modes(&[
                ("continuity", "local_strict"),
                ("review", "local_plus_related")
            ]),
            "continuity=local_strict, review=local_plus_related"
        );
    }

    #[test]
    fn rejects_explicit_command_when_remote_ssh_is_requested() {
        let error = match resolve_launcher(
            Path::new("/tmp/amai"),
            "linux",
            Some("/custom/mcp"),
            Some("art@host"),
            Some(Path::new("/srv/amai")),
        ) {
            Ok(_) => panic!("explicit command and remote SSH must be rejected together"),
            Err(error) => error,
        };
        assert!(
            error
                .to_string()
                .contains("--command cannot be combined with --ssh-destination")
        );
    }

    #[test]
    fn ordinary_mcp_retrieval_mode_fails_closed_on_cross_project_modes() {
        let mut local = Some(json!({"retrieval_mode": "local_strict"}));
        assert!(force_local_strict_retrieval_mode(&mut local, "amai_context_pack", false).is_ok());
        assert_eq!(
            local
                .as_ref()
                .and_then(|value| value.get("retrieval_mode"))
                .and_then(Value::as_str),
            Some("local_strict")
        );

        let mut inherited = Some(json!({}));
        assert!(
            force_local_strict_retrieval_mode(&mut inherited, "amai_context_pack", false).is_ok()
        );
        assert_eq!(
            inherited
                .as_ref()
                .and_then(|value| value.get("retrieval_mode"))
                .and_then(Value::as_str),
            Some("local_strict")
        );

        let mut related = Some(json!({"retrieval_mode": "local_plus_related"}));
        assert!(
            force_local_strict_retrieval_mode(&mut related, "amai_context_pack", false).is_err(),
            "ordinary MCP retrieval must not opt into cross-project modes"
        );
    }
}
