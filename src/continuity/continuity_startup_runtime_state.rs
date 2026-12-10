use crate::mcp;
use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

use super::{
    ContinuityStartupStateArgs, StartupRuntimeStateAudit, canonical_path,
    compact_project_task_ledger_for_startup, compact_project_task_tree_for_startup,
    compact_startup_runtime_execctl_active_lease,
    compact_startup_runtime_execctl_resume_obligation,
    compact_startup_runtime_required_return_task, compact_startup_runtime_startup_next_action,
    compact_startup_runtime_summary_startup_execution_gate,
    compact_startup_state_cli_required_return_task,
    compact_startup_state_cli_startup_execution_gate,
    compact_startup_state_cli_startup_next_action, copy_if_present, hex_sha256, now_epoch_ms,
    prune_startup_runtime_summary,
};

pub(crate) const STARTUP_RUNTIME_STATE_ARTIFACT_VERSION: &str =
    "workspace-startup-runtime-state-v4";

pub(crate) fn startup_runtime_state_artifact_path(repo_root: &Path) -> PathBuf {
    repo_root.join(".amai/continuity/project-chat-startup-state.json")
}

pub(super) fn load_startup_runtime_state_artifact(repo_root: &Path) -> Result<Option<Value>> {
    let output_path = startup_runtime_state_artifact_path(repo_root);
    if !output_path.is_file() {
        return Ok(None);
    }
    let content = std::fs::read_to_string(&output_path)
        .with_context(|| format!("failed to read {}", output_path.display()))?;
    let payload: Value = serde_json::from_str(&content)
        .with_context(|| format!("failed to parse {}", output_path.display()))?;
    Ok(Some(payload))
}

fn normalized_optional_text_json(value: Option<&str>) -> Value {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| json!(value))
        .unwrap_or(Value::Null)
}

fn format_text_for_human(value: &str) -> &str {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        "ещё нет данных"
    } else {
        trimmed
    }
}

fn evaluate_startup_execution_gate_consistency(
    summary: &Value,
    startup_execution_gate: &Value,
    prompt_text_present: Option<bool>,
    gate_contract: &Value,
) -> Option<bool> {
    let action_kind = summary["startup_next_action"]["action_kind"].as_str();
    let gate_action_kind = startup_execution_gate["action_kind"].as_str();
    let lease_owner_state = summary["execctl_active_lease"]["lease_owner_state"].as_str();
    let required_return_task_field_present = Some(
        summary
            .as_object()
            .is_some_and(|object| object.contains_key("required_return_task")),
    );
    let must_follow_startup_next_action =
        startup_execution_gate["must_follow_startup_next_action"].as_bool();
    let unrelated_work_allowed = startup_execution_gate["unrelated_work_allowed"].as_bool();
    let must_read_prompt_text_before_reply =
        startup_execution_gate["must_read_prompt_text_before_reply"].as_bool();
    let required_action_kind_when_resume_required =
        startup_execution_gate["required_action_kind_when_resume_required"].as_str();
    let no_silent_drop = startup_execution_gate["no_silent_drop"].as_bool();
    let gate_required_return_task_present =
        startup_execution_gate["required_return_task_present"].as_bool();
    let gate_required_return_task_headline =
        startup_execution_gate["required_return_task_headline"].as_str();
    let gate_required_return_task_next_step =
        startup_execution_gate["required_return_task_next_step"].as_str();
    let gate_required_task_set_count = startup_execution_gate["required_task_set_count"].as_u64();
    let gate_required_task_set_present =
        startup_execution_gate["required_task_set_present"].as_bool();
    let gate_must_preserve_required_task_set =
        startup_execution_gate["must_preserve_required_task_set"].as_bool();
    let required_task_set_count = summary["required_task_set"]
        .as_array()
        .map(|items| items.len() as u64);
    let required_task_refs_count = summary["required_task_refs_summary"]["count"].as_u64();
    let gate_required_task_refs_count = startup_execution_gate["required_task_refs_count"].as_u64();
    let gate_required_task_refs_present =
        startup_execution_gate["required_task_refs_present"].as_bool();
    let gate_must_preserve_required_task_refs =
        startup_execution_gate["must_preserve_required_task_refs"].as_bool();
    let required_task_refs_integrity_status =
        summary["required_task_refs_summary"]["integrity_status"].as_str();
    let required_task_refs_graph_status =
        summary["required_task_refs_summary"]["graph_validation_status"].as_str();
    let required_task_refs_valid = required_task_refs_count.is_some_and(|count| count > 0)
        && required_task_refs_integrity_status == Some("resolved")
        && required_task_refs_graph_status == Some("valid");
    let required_return_worklist_nonempty =
        required_task_set_count.is_some_and(|count| count > 0) || required_task_refs_valid;
    let gate_required_task_refs_integrity_status =
        startup_execution_gate["required_task_refs_integrity_status"].as_str();
    let gate_required_task_refs_graph_validation_status =
        startup_execution_gate["required_task_refs_graph_validation_status"].as_str();
    let gate_required_return_worklist_nonempty =
        startup_execution_gate["required_return_worklist_nonempty"].as_bool();
    let blocking = startup_execution_gate["blocking"].as_bool();
    let required_return_task_headline = summary["required_return_task"]["headline"].as_str();
    let required_return_task_next_step = summary["required_return_task"]["next_step"].as_str();
    let gate_enforcement = &gate_contract["startup_execution_gate_enforcement"];
    let resume_enforcement = &gate_contract["resume_enforcement"];
    let previous_session_owner_value = resume_enforcement["previous_session_owner_value"]
        .as_str()
        .unwrap_or("previous_session_owner");

    match (
        must_follow_startup_next_action,
        unrelated_work_allowed,
        must_read_prompt_text_before_reply,
        required_action_kind_when_resume_required,
        no_silent_drop,
        action_kind,
        gate_required_return_task_present,
        blocking,
    ) {
        (
            Some(must_follow),
            Some(unrelated_allowed),
            Some(must_read_prompt),
            Some(required_action_kind),
            Some(no_silent_drop_value),
            Some(startup_action_kind),
            Some(gate_required_return_present),
            Some(blocking_value),
        ) => {
            let mut ok = true;
            if gate_action_kind != Some(startup_action_kind) {
                ok = false;
            }
            if gate_enforcement["blocking_true_requires_must_follow"].as_bool() == Some(true)
                && blocking_value
                && !must_follow
            {
                ok = false;
            }
            if gate_enforcement["blocking_true_blocks_unrelated_work"].as_bool() == Some(true)
                && blocking_value
                && unrelated_allowed
            {
                ok = false;
            }
            if gate_enforcement["must_follow_true_blocks_unrelated_work"].as_bool() == Some(true)
                && must_follow
                && unrelated_allowed
            {
                ok = false;
            }
            if gate_enforcement["must_read_prompt_text_true_requires_prompt_before_reply"].as_bool()
                == Some(true)
                && must_read_prompt
                && prompt_text_present != Some(true)
            {
                ok = false;
            }
            if gate_enforcement["required_action_kind_resume_required_value"]
                .as_str()
                .is_some_and(|expected| expected != required_action_kind)
            {
                ok = false;
            }
            if gate_enforcement["no_silent_drop_must_be_true"].as_bool() == Some(true)
                && !no_silent_drop_value
            {
                ok = false;
            }
            if required_task_set_count.is_none()
                || gate_required_task_set_count != required_task_set_count
            {
                ok = false;
            }
            if required_task_set_count.is_none()
                || gate_required_task_set_present != required_task_set_count.map(|count| count > 0)
            {
                ok = false;
            }
            if required_task_set_count.is_none()
                || gate_must_preserve_required_task_set
                    != required_task_set_count.map(|count| count > 0)
            {
                ok = false;
            }
            if required_task_refs_count.is_none()
                || required_task_refs_integrity_status.is_none()
                || required_task_refs_graph_status.is_none()
                || gate_required_task_refs_count != required_task_refs_count
                || gate_required_task_refs_present
                    != required_task_refs_count.map(|count| count > 0)
                || gate_must_preserve_required_task_refs
                    != required_task_refs_count.map(|count| count > 0)
                || gate_required_task_refs_integrity_status != required_task_refs_integrity_status
                || gate_required_task_refs_graph_validation_status
                    != required_task_refs_graph_status
                || gate_required_return_worklist_nonempty != Some(required_return_worklist_nonempty)
            {
                ok = false;
            }
            if required_task_refs_integrity_status == Some("blocked")
                || (required_task_refs_count.is_some_and(|count| count > 0)
                    && !required_task_refs_valid)
            {
                ok = false;
            }
            if startup_action_kind == required_action_kind
                && (required_return_task_field_present != Some(true)
                    || !gate_required_return_present
                    || required_return_task_headline.is_none()
                    || required_return_task_next_step.is_none()
                    || gate_required_return_task_headline != required_return_task_headline
                    || gate_required_return_task_next_step != required_return_task_next_step
                    || !blocking_value)
            {
                ok = false;
            }
            if startup_action_kind == required_action_kind && !required_return_worklist_nonempty {
                // A consistent count=0/present=false tuple is still an invalid return contract:
                // the mandatory work list or structured task references must not silently disappear.
                ok = false;
            }
            if lease_owner_state == Some(previous_session_owner_value)
                && resume_enforcement["previous_session_owner_must_follow_startup_next_action"]
                    .as_bool()
                    == Some(true)
                && !must_follow
            {
                ok = false;
            }
            Some(ok)
        }
        _ => None,
    }
}

pub(crate) fn inspect_startup_runtime_state(repo_root: &Path) -> Result<StartupRuntimeStateAudit> {
    let output_path = startup_runtime_state_artifact_path(repo_root);
    let Some(payload) = load_startup_runtime_state_artifact(repo_root)? else {
        return Ok(StartupRuntimeStateAudit {
            status: "not_materialized".to_string(),
            output_path,
            artifact_exists: false,
            startup_contract_sha_matches_current_contract: None,
            source_summary_field_matches: None,
            agent_workflow_guard_present: None,
            workflow_promotion_state_present: None,
            workflow_promotion_headline_consistent: None,
            workflow_promotion_source_kind_consistent: None,
            workflow_promotion_source_event_consistent: None,
            workflow_promotion_event_id_present: None,
            workflow_promotion_missing_or_mismatch_blocks_report: None,
            prompt_text_present: None,
            startup_next_action_present: None,
            startup_execution_gate_present: None,
            required_return_task_field_present: None,
            required_task_set_field_present: None,
            required_task_set_summary_field_present: None,
            execctl_active_lease_field_present: None,
            execctl_active_lease_source_event_id_present: None,
            working_state_restore_lineage_event_present: None,
            project_task_tree_field_present: None,
            project_task_tree_summary_field_present: None,
            project_task_ledger_field_present: None,
            project_task_ledger_summary_field_present: None,
            resume_state: None,
            action_kind: None,
            lease_owner_state: None,
            must_follow_startup_next_action: None,
            unrelated_work_allowed: None,
            must_read_prompt_text_before_reply: None,
            required_task_set_count_consistent: None,
            required_task_set_presence_consistent: None,
            must_preserve_required_task_set_consistent: None,
            required_task_set_nonempty_when_resume_required: None,
            gate_action_kind_matches_summary: None,
            required_action_kind_when_resume_required: None,
            no_silent_drop: None,
            artifact_gate_semantics_consistent_present: None,
            artifact_gate_semantics_consistent_matches_recomputed: None,
            gate_semantics_consistent: None,
        });
    };
    inspect_startup_runtime_state_artifact_payload(repo_root, output_path, &payload)
}

fn inspect_startup_runtime_state_artifact_payload(
    repo_root: &Path,
    output_path: PathBuf,
    payload: &Value,
) -> Result<StartupRuntimeStateAudit> {
    let contract_resolution =
        mcp::project_chat_startup_contract_resolution_for_repo_root(repo_root)?;
    let expected_contract_sha = contract_resolution.startup_contract_sha256.clone();
    let summary = &payload["continuity_startup_summary"];
    let startup_contract_sha_matches_current_contract =
        Some(payload["startup_contract_sha256"].as_str() == Some(expected_contract_sha.as_str()));
    let source_summary_field_matches =
        Some(payload["source_summary_field"].as_str() == Some("continuity_startup_summary"));
    let agent_workflow_guard_present = Some(payload["agent_workflow_guard"].is_object());
    let workflow_promotion_state_present = Some(payload["workflow_promotion_state"].is_object());
    // The persisted artifact audit must use the same public prompt projection
    // as artifact creation. A raw `Карточка:`-only prompt is not an admitted
    // startup prompt, even if its source string is non-empty.
    let prompt_text_present = Some(public_startup_prompt_text_present(payload));
    let startup_next_action_present = Some(summary["startup_next_action"].is_object());
    let startup_execution_gate_present = Some(payload["startup_execution_gate"].is_object());
    let required_return_task_field_present = Some(
        summary
            .as_object()
            .is_some_and(|object| object.contains_key("required_return_task")),
    );
    let required_task_set_field_present = Some(
        summary
            .as_object()
            .is_some_and(|object| object.contains_key("required_task_set")),
    );
    let required_task_set_summary_field_present = Some(
        summary
            .as_object()
            .is_some_and(|object| object.contains_key("required_task_set_summary")),
    );
    let execctl_active_lease_field_present = Some(
        summary
            .as_object()
            .is_some_and(|object| object.contains_key("execctl_active_lease")),
    );
    let execctl_active_lease_source_event_id_present = Some(
        summary["execctl_active_lease"]["source_event_id"]
            .as_str()
            .is_some_and(|value| !value.trim().is_empty()),
    );
    let working_state_restore_lineage_event_present = Some(
        payload["working_state_restore_lineage"]["authoritative_event_id"]
            .as_str()
            .is_some_and(|value| !value.trim().is_empty()),
    );
    let project_task_tree_field_present = Some(
        summary
            .as_object()
            .is_some_and(|object| object.contains_key("project_task_tree")),
    );
    let project_task_tree_summary_field_present = Some(
        summary
            .as_object()
            .is_some_and(|object| object.contains_key("project_task_tree_summary")),
    );
    let project_task_ledger_field_present = Some(
        summary
            .as_object()
            .is_some_and(|object| object.contains_key("project_task_ledger")),
    );
    let project_task_ledger_summary_field_present = Some(
        summary
            .as_object()
            .is_some_and(|object| object.contains_key("project_task_ledger_summary")),
    );
    let resume_state = summary["execctl_resume_state"]
        .as_str()
        .map(ToOwned::to_owned);
    let action_kind = summary["startup_next_action"]["action_kind"]
        .as_str()
        .map(ToOwned::to_owned);
    let lease_owner_state = summary["execctl_active_lease"]["lease_owner_state"]
        .as_str()
        .map(ToOwned::to_owned);
    let workflow_promotion_headline_consistent = match (
        payload["workflow_promotion_state"]["headline_match"].as_bool(),
        payload["workflow_promotion_state"]["active_workline_headline"].as_str(),
        payload["workflow_promotion_state"]["active_lease_headline"].as_str(),
        summary["headline"].as_str(),
        summary["execctl_active_lease"]["headline"].as_str(),
    ) {
        (
            Some(headline_match),
            Some(active_workline_headline),
            Some(active_lease_headline),
            Some(summary_headline),
            Some(summary_lease_headline),
        ) => Some(
            headline_match
                && active_workline_headline == active_lease_headline
                && active_workline_headline == summary_headline
                && active_workline_headline == summary_lease_headline,
        ),
        _ => Some(false),
    };
    let workflow_promotion_source_kind_consistent = match (
        payload["workflow_promotion_state"]["source_kind_match"].as_bool(),
        payload["workflow_promotion_state"]["active_workline_source_kind"].as_str(),
        payload["workflow_promotion_state"]["active_lease_source_kind"].as_str(),
        summary["execctl_active_lease"]["source_kind"].as_str(),
    ) {
        (
            Some(source_kind_match),
            Some(active_workline_source_kind),
            Some(active_lease_source_kind),
            Some(summary_lease_source_kind),
        ) => Some(
            source_kind_match
                && active_workline_source_kind == active_lease_source_kind
                && active_workline_source_kind == summary_lease_source_kind,
        ),
        _ => Some(false),
    };
    let workflow_promotion_source_event_consistent =
        Some(payload["workflow_promotion_state"]["source_event_match"].as_bool() == Some(true));
    let workflow_promotion_event_id_present = Some(
        payload["workflow_promotion_state"]["workflow_promotion_event_id"]
            .as_str()
            .is_some_and(|value| !value.trim().is_empty()),
    );
    let workflow_promotion_missing_or_mismatch_blocks_report = Some(
        payload["workflow_promotion_state"]["missing_or_mismatch_blocks_report"].as_bool()
            == Some(true),
    );
    let must_follow_startup_next_action =
        payload["startup_execution_gate"]["must_follow_startup_next_action"].as_bool();
    let unrelated_work_allowed =
        payload["startup_execution_gate"]["unrelated_work_allowed"].as_bool();
    let must_read_prompt_text_before_reply =
        payload["startup_execution_gate"]["must_read_prompt_text_before_reply"].as_bool();
    let required_task_set_count = summary["required_task_set"]
        .as_array()
        .map(|items| items.len() as u64);
    let required_task_set_count_consistent = Some(
        required_task_set_count.is_some()
            && payload["startup_execution_gate"]["required_task_set_count"].as_u64()
                == required_task_set_count,
    );
    let required_task_set_presence_consistent = Some(
        required_task_set_count.is_some()
            && payload["startup_execution_gate"]["required_task_set_present"].as_bool()
                == required_task_set_count.map(|count| count > 0),
    );
    let must_preserve_required_task_set_consistent = Some(
        required_task_set_count.is_some()
            && payload["startup_execution_gate"]["must_preserve_required_task_set"].as_bool()
                == required_task_set_count.map(|count| count > 0),
    );
    let required_action_kind_when_resume_required =
        payload["startup_execution_gate"]["required_action_kind_when_resume_required"]
            .as_str()
            .map(ToOwned::to_owned);
    let required_task_set_nonempty_when_resume_required = match (
        action_kind.as_deref(),
        required_action_kind_when_resume_required.as_deref(),
        required_task_set_count,
    ) {
        (Some(action), Some(required_action), Some(count)) if action == required_action => {
            Some(count > 0)
        }
        (Some(_), Some(_), Some(_)) => Some(true),
        _ => Some(false),
    };
    let gate_action_kind_matches_summary = match (
        action_kind.as_deref(),
        payload["startup_execution_gate"]["action_kind"].as_str(),
    ) {
        (Some(summary_action), Some(gate_action)) => Some(summary_action == gate_action),
        _ => Some(false),
    };
    let no_silent_drop = payload["startup_execution_gate"]["no_silent_drop"].as_bool();
    let gate_semantics_consistent = evaluate_startup_execution_gate_consistency(
        summary,
        &payload["startup_execution_gate"],
        prompt_text_present,
        &contract_resolution.contract,
    );
    let artifact_gate_semantics_consistent = payload["gate_semantics_consistent"].as_bool();
    let artifact_gate_semantics_consistent_present =
        Some(artifact_gate_semantics_consistent.is_some());
    let artifact_gate_semantics_consistent_matches_recomputed = match (
        artifact_gate_semantics_consistent,
        gate_semantics_consistent,
    ) {
        (Some(observed), Some(recomputed)) => Some(observed == recomputed),
        _ => None,
    };

    let status = if payload["artifact_version"].as_str()
        != Some(STARTUP_RUNTIME_STATE_ARTIFACT_VERSION)
        || payload["source_tool"].as_str() != Some("amai_continuity_startup")
        || startup_contract_sha_matches_current_contract != Some(true)
        || source_summary_field_matches != Some(true)
        || agent_workflow_guard_present != Some(true)
        || workflow_promotion_state_present != Some(true)
        || workflow_promotion_headline_consistent != Some(true)
        || workflow_promotion_source_kind_consistent != Some(true)
        || workflow_promotion_source_event_consistent != Some(true)
        || workflow_promotion_event_id_present != Some(true)
        || workflow_promotion_missing_or_mismatch_blocks_report != Some(true)
        || prompt_text_present != Some(true)
        || startup_next_action_present != Some(true)
        || startup_execution_gate_present != Some(true)
        || required_return_task_field_present != Some(true)
        || required_task_set_field_present != Some(true)
        || required_task_set_summary_field_present != Some(true)
        || execctl_active_lease_field_present != Some(true)
        || execctl_active_lease_source_event_id_present != Some(true)
        || working_state_restore_lineage_event_present != Some(true)
        || project_task_tree_field_present != Some(true)
        || project_task_tree_summary_field_present != Some(true)
        || project_task_ledger_field_present != Some(true)
        || project_task_ledger_summary_field_present != Some(true)
        || must_follow_startup_next_action.is_none()
        || unrelated_work_allowed.is_none()
        || must_read_prompt_text_before_reply.is_none()
        || required_task_set_count_consistent != Some(true)
        || required_task_set_presence_consistent != Some(true)
        || must_preserve_required_task_set_consistent != Some(true)
        || required_task_set_nonempty_when_resume_required != Some(true)
        || gate_action_kind_matches_summary != Some(true)
        || required_action_kind_when_resume_required.is_none()
        || no_silent_drop.is_none()
        || artifact_gate_semantics_consistent_present != Some(true)
        || artifact_gate_semantics_consistent_matches_recomputed != Some(true)
        || gate_semantics_consistent != Some(true)
    {
        "startup_runtime_state_drift".to_string()
    } else {
        "ok".to_string()
    };

    Ok(StartupRuntimeStateAudit {
        status,
        output_path,
        artifact_exists: true,
        startup_contract_sha_matches_current_contract,
        source_summary_field_matches,
        agent_workflow_guard_present,
        workflow_promotion_state_present,
        workflow_promotion_headline_consistent,
        workflow_promotion_source_kind_consistent,
        workflow_promotion_source_event_consistent,
        workflow_promotion_event_id_present,
        workflow_promotion_missing_or_mismatch_blocks_report,
        prompt_text_present,
        startup_next_action_present,
        startup_execution_gate_present,
        required_return_task_field_present,
        required_task_set_field_present,
        required_task_set_summary_field_present,
        execctl_active_lease_field_present,
        execctl_active_lease_source_event_id_present,
        working_state_restore_lineage_event_present,
        project_task_tree_field_present,
        project_task_tree_summary_field_present,
        project_task_ledger_field_present,
        project_task_ledger_summary_field_present,
        resume_state,
        action_kind,
        lease_owner_state,
        must_follow_startup_next_action,
        unrelated_work_allowed,
        must_read_prompt_text_before_reply,
        required_task_set_count_consistent,
        required_task_set_presence_consistent,
        must_preserve_required_task_set_consistent,
        required_task_set_nonempty_when_resume_required,
        gate_action_kind_matches_summary,
        required_action_kind_when_resume_required,
        no_silent_drop,
        artifact_gate_semantics_consistent_present,
        artifact_gate_semantics_consistent_matches_recomputed,
        gate_semantics_consistent,
    })
}

pub(crate) fn inspect_startup_runtime_state_payload(
    repo_root: &Path,
    payload: &Value,
) -> Result<StartupRuntimeStateAudit> {
    let artifact = build_startup_runtime_state_artifact(repo_root, payload, now_epoch_ms()?)?;
    inspect_startup_runtime_state_artifact_payload(
        repo_root,
        startup_runtime_state_artifact_path(repo_root),
        &artifact,
    )
}

pub(crate) fn print_startup_runtime_state(args: &ContinuityStartupStateArgs) -> Result<()> {
    let repo_root = canonical_path(&args.repo_root)?;
    let audit = inspect_startup_runtime_state(&repo_root)?;
    let artifact_payload = load_startup_runtime_state_artifact(&repo_root)?;
    if args.json {
        println!(
            "{}",
            serde_json::to_string(&build_startup_runtime_state_cli_json(
                &audit,
                artifact_payload.as_ref(),
            ))?
        );
        return Ok(());
    }
    println!("Amai continuity startup runtime state");
    println!("Workspace repo root: {}", repo_root.display());
    println!("Artifact path: {}", audit.output_path.display());
    println!("Status: {}", audit.status);
    println!("Artifact present: {}", audit.artifact_exists);
    println!(
        "Contract hash matches current startup contract: {}",
        format_optional_bool(audit.startup_contract_sha_matches_current_contract)
    );
    println!(
        "Source summary field matches continuity_startup_summary: {}",
        format_optional_bool(audit.source_summary_field_matches)
    );
    println!(
        "Prompt text present: {}",
        format_optional_bool(audit.prompt_text_present)
    );
    println!(
        "startup_next_action present: {}",
        format_optional_bool(audit.startup_next_action_present)
    );
    println!(
        "startup_execution_gate present: {}",
        format_optional_bool(audit.startup_execution_gate_present)
    );
    println!(
        "required_return_task field present: {}",
        format_optional_bool(audit.required_return_task_field_present)
    );
    println!(
        "required_task_set field present: {}",
        format_optional_bool(audit.required_task_set_field_present)
    );
    println!(
        "required_task_set summary field present: {}",
        format_optional_bool(audit.required_task_set_summary_field_present)
    );
    println!(
        "execctl_active_lease field present: {}",
        format_optional_bool(audit.execctl_active_lease_field_present)
    );
    println!(
        "project_task_tree field present: {}",
        format_optional_bool(audit.project_task_tree_field_present)
    );
    println!(
        "project_task_tree summary field present: {}",
        format_optional_bool(audit.project_task_tree_summary_field_present)
    );
    println!(
        "project_task_ledger field present: {}",
        format_optional_bool(audit.project_task_ledger_field_present)
    );
    println!(
        "project_task_ledger summary field present: {}",
        format_optional_bool(audit.project_task_ledger_summary_field_present)
    );
    println!(
        "resume_state: {}",
        audit
            .resume_state
            .as_deref()
            .map(format_text_for_human)
            .unwrap_or("ещё нет данных")
    );
    println!(
        "action_kind: {}",
        audit
            .action_kind
            .as_deref()
            .map(format_text_for_human)
            .unwrap_or("ещё нет данных")
    );
    println!(
        "lease_owner_state: {}",
        audit
            .lease_owner_state
            .as_deref()
            .map(format_text_for_human)
            .unwrap_or("ещё нет данных")
    );
    println!(
        "must_follow_startup_next_action: {}",
        format_optional_bool(audit.must_follow_startup_next_action)
    );
    println!(
        "unrelated_work_allowed: {}",
        format_optional_bool(audit.unrelated_work_allowed)
    );
    println!(
        "must_read_prompt_text_before_reply: {}",
        format_optional_bool(audit.must_read_prompt_text_before_reply)
    );
    println!(
        "required_task_set_count_consistent: {}",
        format_optional_bool(audit.required_task_set_count_consistent)
    );
    println!(
        "required_task_set_presence_consistent: {}",
        format_optional_bool(audit.required_task_set_presence_consistent)
    );
    println!(
        "must_preserve_required_task_set_consistent: {}",
        format_optional_bool(audit.must_preserve_required_task_set_consistent)
    );
    println!(
        "required_task_set_nonempty_when_resume_required: {}",
        format_optional_bool(audit.required_task_set_nonempty_when_resume_required)
    );
    println!(
        "gate_action_kind_matches_summary: {}",
        format_optional_bool(audit.gate_action_kind_matches_summary)
    );
    println!(
        "required_action_kind_when_resume_required: {}",
        audit
            .required_action_kind_when_resume_required
            .as_deref()
            .map(format_text_for_human)
            .unwrap_or("ещё нет данных")
    );
    println!(
        "no_silent_drop: {}",
        format_optional_bool(audit.no_silent_drop)
    );
    println!(
        "artifact_gate_semantics_consistent_present: {}",
        format_optional_bool(audit.artifact_gate_semantics_consistent_present)
    );
    println!(
        "artifact_gate_semantics_consistent_matches_recomputed: {}",
        format_optional_bool(audit.artifact_gate_semantics_consistent_matches_recomputed)
    );
    println!(
        "gate_semantics_consistent: {}",
        format_optional_bool(audit.gate_semantics_consistent)
    );
    Ok(())
}

fn format_optional_bool(value: Option<bool>) -> &'static str {
    match value {
        Some(true) => "true",
        Some(false) => "false",
        None => "n/a",
    }
}

pub(super) fn startup_runtime_state_audit_json(
    audit: &StartupRuntimeStateAudit,
    artifact_payload: Option<&Value>,
) -> Value {
    json!({
        "status": audit.status,
        "output_path": audit.output_path.display().to_string(),
        "artifact_exists": audit.artifact_exists,
        "startup_contract_sha_matches_current_contract": audit.startup_contract_sha_matches_current_contract,
        "source_summary_field_matches": audit.source_summary_field_matches,
        "agent_workflow_guard_present": audit.agent_workflow_guard_present,
        "workflow_promotion_state_present": audit.workflow_promotion_state_present,
        "workflow_promotion_headline_consistent": audit.workflow_promotion_headline_consistent,
        "workflow_promotion_source_kind_consistent": audit.workflow_promotion_source_kind_consistent,
        "workflow_promotion_source_event_consistent": audit.workflow_promotion_source_event_consistent,
        "workflow_promotion_event_id_present": audit.workflow_promotion_event_id_present,
        "workflow_promotion_missing_or_mismatch_blocks_report": audit.workflow_promotion_missing_or_mismatch_blocks_report,
        "prompt_text_present": audit.prompt_text_present,
        "startup_next_action_present": audit.startup_next_action_present,
        "startup_execution_gate_present": audit.startup_execution_gate_present,
        "required_return_task_field_present": audit.required_return_task_field_present,
        "required_task_set_field_present": audit.required_task_set_field_present,
        "required_task_set_summary_field_present": audit.required_task_set_summary_field_present,
        "execctl_active_lease_field_present": audit.execctl_active_lease_field_present,
        "execctl_active_lease_source_event_id_present": audit.execctl_active_lease_source_event_id_present,
        "working_state_restore_lineage_event_present": audit.working_state_restore_lineage_event_present,
        "project_task_tree_field_present": audit.project_task_tree_field_present,
        "project_task_tree_summary_field_present": audit.project_task_tree_summary_field_present,
        "project_task_ledger_field_present": audit.project_task_ledger_field_present,
        "project_task_ledger_summary_field_present": audit.project_task_ledger_summary_field_present,
        "resume_state": audit.resume_state,
        "action_kind": audit.action_kind,
        "lease_owner_state": audit.lease_owner_state,
        "must_follow_startup_next_action": audit.must_follow_startup_next_action,
        "unrelated_work_allowed": audit.unrelated_work_allowed,
        "must_read_prompt_text_before_reply": audit.must_read_prompt_text_before_reply,
        "required_task_set_count_consistent": audit.required_task_set_count_consistent,
        "required_task_set_presence_consistent": audit.required_task_set_presence_consistent,
        "must_preserve_required_task_set_consistent": audit.must_preserve_required_task_set_consistent,
        "required_task_set_nonempty_when_resume_required": audit.required_task_set_nonempty_when_resume_required,
        "gate_action_kind_matches_summary": audit.gate_action_kind_matches_summary,
        "required_action_kind_when_resume_required": audit.required_action_kind_when_resume_required,
        "no_silent_drop": audit.no_silent_drop,
        "artifact_gate_semantics_consistent_present": audit.artifact_gate_semantics_consistent_present,
        "artifact_gate_semantics_consistent_matches_recomputed": audit.artifact_gate_semantics_consistent_matches_recomputed,
        "gate_semantics_consistent": audit.gate_semantics_consistent,
        "client_budget_guard": Value::Null,
        "reply_execution_gate": Value::Null,
        "blocking_reply_contract": Value::Null,
        "agent_workflow_guard": artifact_payload
            .map(|payload| payload["agent_workflow_guard"].clone())
            .unwrap_or(Value::Null),
        "workflow_promotion_state": artifact_payload
            .map(|payload| payload["workflow_promotion_state"].clone())
            .unwrap_or(Value::Null),
        "startup_execution_gate": artifact_payload
            .map(|payload| {
                compact_startup_state_cli_startup_execution_gate(
                    &payload["startup_execution_gate"],
                )
            })
            .unwrap_or(Value::Null),
        "startup_next_action": artifact_payload
            .map(|payload| {
                compact_startup_state_cli_startup_next_action(
                    &payload["continuity_startup_summary"]["startup_next_action"],
                )
            })
            .unwrap_or(Value::Null),
        "required_return_task": artifact_payload
            .map(|payload| {
                compact_startup_state_cli_required_return_task(
                    &payload["continuity_startup_summary"]["required_return_task"],
                )
            })
            .unwrap_or(Value::Null),
        "required_task_set": artifact_payload
            .map(|payload| payload["continuity_startup_summary"]["required_task_set"].clone())
            .unwrap_or(Value::Null),
        "required_task_set_summary": artifact_payload
            .map(|payload| payload["continuity_startup_summary"]["required_task_set_summary"].clone())
            .unwrap_or(Value::Null),
        "execctl_active_lease": artifact_payload
            .map(|payload| {
                let authoritative_event_id = payload["working_state_restore_lineage"]
                    ["authoritative_event_id"]
                    .as_str()
                    .filter(|value| !value.trim().is_empty());
                compact_startup_runtime_execctl_active_lease(
                    &payload["continuity_startup_summary"]["execctl_active_lease"],
                    authoritative_event_id,
                )
            })
            .unwrap_or(Value::Null),
        "project_task_tree": artifact_payload.map(|payload| payload["continuity_startup_summary"]["project_task_tree"].clone()).unwrap_or(Value::Null),
        "project_task_ledger": artifact_payload.map(|payload| payload["continuity_startup_summary"]["project_task_ledger"].clone()).unwrap_or(Value::Null),
    })
}

pub(super) fn build_startup_runtime_state_cli_json(
    audit: &StartupRuntimeStateAudit,
    artifact_payload: Option<&Value>,
) -> Value {
    let runtime_state = startup_runtime_state_audit_json(audit, artifact_payload);
    let startup_runtime_state_audit = json!({
        "status": runtime_state["status"].clone(),
        "action_kind": runtime_state["action_kind"].clone(),
        "lease_owner_state": runtime_state["lease_owner_state"].clone(),
        "gate_semantics_consistent": runtime_state["gate_semantics_consistent"].clone(),
        "required_task_set_field_present": runtime_state["required_task_set_field_present"].clone(),
        "required_task_set_summary_field_present": runtime_state["required_task_set_summary_field_present"].clone(),
        "required_task_set_count_consistent": runtime_state["required_task_set_count_consistent"].clone(),
        "required_task_set_presence_consistent": runtime_state["required_task_set_presence_consistent"].clone(),
        "must_preserve_required_task_set_consistent": runtime_state["must_preserve_required_task_set_consistent"].clone(),
        "required_task_set_nonempty_when_resume_required": runtime_state["required_task_set_nonempty_when_resume_required"].clone(),
        "gate_action_kind_matches_summary": runtime_state["gate_action_kind_matches_summary"].clone(),
    });
    json!({
        "startup_runtime_state": runtime_state,
        "startup_runtime_state_audit": startup_runtime_state_audit,
    })
}

pub(super) fn build_startup_runtime_state_artifact(
    repo_root: &Path,
    payload: &Value,
    generated_at_epoch_ms: u64,
) -> Result<Value> {
    let contract_resolution =
        mcp::project_chat_startup_contract_resolution_for_repo_root(repo_root)?;
    let startup_contract_sha256 = contract_resolution.startup_contract_sha256.clone();
    let startup_execution_gate =
        build_startup_execution_gate(payload, &contract_resolution.contract);
    let mut continuity_startup_summary = mcp::continuity_startup_runtime_summary_json(payload);
    let authoritative_event_id =
        payload["working_state_restore"]["state_lineage"]["authoritative_event_id"]
            .as_str()
            .filter(|value| !value.trim().is_empty());
    if let Some(summary) = continuity_startup_summary.as_object_mut() {
        summary.insert(
            "startup_execution_gate".to_string(),
            compact_startup_runtime_summary_startup_execution_gate(&startup_execution_gate),
        );
        summary.insert(
            "startup_next_action".to_string(),
            compact_startup_runtime_startup_next_action(
                summary.get("startup_next_action").unwrap_or(&Value::Null),
            ),
        );
        summary.insert(
            "required_return_task".to_string(),
            compact_startup_runtime_required_return_task(
                summary.get("required_return_task").unwrap_or(&Value::Null),
            ),
        );
        summary.insert(
            "execctl_resume_obligation".to_string(),
            compact_startup_runtime_execctl_resume_obligation(
                summary
                    .get("execctl_resume_obligation")
                    .unwrap_or(&Value::Null),
            ),
        );
        // Use only the sanitized private summary projection. Never fall back to the
        // raw restore lease object, which may carry owner session/thread IDs or extra data.
        let execctl_active_lease_source = summary
            .get("execctl_active_lease")
            .cloned()
            .unwrap_or(Value::Null);
        summary.insert(
            "execctl_active_lease".to_string(),
            compact_startup_runtime_execctl_active_lease(
                &execctl_active_lease_source,
                authoritative_event_id,
            ),
        );
        summary.insert(
            "project_task_tree".to_string(),
            compact_project_task_tree_for_startup(
                summary.get("project_task_tree").unwrap_or(&Value::Null),
            ),
        );
        summary.insert(
            "project_task_ledger".to_string(),
            compact_project_task_ledger_for_startup(
                summary.get("project_task_ledger").unwrap_or(&Value::Null),
            ),
        );
        prune_startup_runtime_summary(summary);
    }
    let prompt_text_present = Some(public_startup_prompt_text_present(payload));
    let startup_gate_semantics_consistent = evaluate_startup_execution_gate_consistency(
        &continuity_startup_summary,
        &startup_execution_gate,
        prompt_text_present,
        &contract_resolution.contract,
    );
    // Provider-budget state is not part of the generic startup runtime
    // artifact. Keep explicit null compatibility fields so older readers can
    // decode the artifact without treating a stale guard as current.
    let client_budget_guard = Value::Null;
    let reply_execution_gate = Value::Null;
    let blocking_reply_contract = Value::Null;
    let agent_workflow_guard = contract_resolution.contract["agent_workflow_guard"].clone();
    let workflow_promotion_state = build_workflow_promotion_state(
        &continuity_startup_summary,
        &payload["working_state_restore"]["state_lineage"],
        generated_at_epoch_ms,
    );
    let gate_semantics_consistent = startup_gate_semantics_consistent.map(|legacy_ok| {
        legacy_ok
            && workflow_promotion_state["source_event_match"].as_bool() == Some(true)
            && workflow_promotion_state["workflow_promotion_event_id"]
                .as_str()
                .is_some_and(|value| !value.trim().is_empty())
            && workflow_promotion_state["missing_or_mismatch_blocks_report"].as_bool() == Some(true)
    });
    let execctl_resume_state = continuity_startup_summary["execctl_resume_state"].clone();
    let execctl_resume_contract_summary =
        continuity_startup_summary["execctl_resume_contract_summary"].clone();
    let execctl_resume_obligation = continuity_startup_summary["execctl_resume_obligation"].clone();
    let startup_next_action = continuity_startup_summary["startup_next_action"].clone();
    let execctl_active_lease = continuity_startup_summary["execctl_active_lease"].clone();
    let required_return_task = continuity_startup_summary["required_return_task"].clone();
    let required_task_set = continuity_startup_summary["required_task_set"].clone();
    let required_task_set_summary = continuity_startup_summary["required_task_set_summary"].clone();
    Ok(json!({
        "artifact_version": STARTUP_RUNTIME_STATE_ARTIFACT_VERSION,
        "repo_root": repo_root.display().to_string(),
        "generated_at_epoch_ms": generated_at_epoch_ms,
        "source_tool": "amai_continuity_startup",
        "source_summary_field": "continuity_startup_summary",
        "startup_contract_sha256": startup_contract_sha256,
        "continuity_startup_summary": continuity_startup_summary,
        "startup_execution_gate": startup_execution_gate,
        "execctl_resume_state": execctl_resume_state,
        "execctl_resume_contract_summary": execctl_resume_contract_summary,
        "execctl_resume_obligation": execctl_resume_obligation,
        "startup_next_action": startup_next_action,
        "execctl_active_lease": execctl_active_lease,
        "required_return_task": required_return_task,
        "required_task_set": required_task_set,
        "required_task_set_summary": required_task_set_summary,
        "gate_semantics_consistent": gate_semantics_consistent,
        "client_budget_guard": client_budget_guard,
        "reply_execution_gate": reply_execution_gate,
        "blocking_reply_contract": blocking_reply_contract,
        "agent_workflow_guard": agent_workflow_guard,
        "workflow_promotion_state": workflow_promotion_state,
        "chat_start_restore": {
            "headline": normalized_optional_text_json(
                payload["chat_start_restore"]["headline"].as_str(),
            ),
            "next_step": normalized_optional_text_json(
                payload["chat_start_restore"]["next_step"].as_str(),
            ),
            "restore_confidence": payload["chat_start_restore"]["restore_confidence"].clone(),
            "prompt_text": super::compact_start_restore_for_startup_output(
                &payload["chat_start_restore"],
            )["prompt_text"].clone(),
        },
        "working_state_restore_lineage": if payload["working_state_restore"]["state_lineage"].is_object() {
            compact_startup_runtime_state_lineage(&payload["working_state_restore"]["state_lineage"])
        } else {
            Value::Null
        }
    }))
}

pub(super) fn compact_startup_runtime_state_lineage(lineage: &Value) -> Value {
    let Some(source) = lineage.as_object() else {
        return Value::Null;
    };
    let mut compact = serde_json::Map::new();
    copy_if_present(
        &mut compact,
        lineage,
        &[
            "authoritative_event_id",
            "authoritative_event_kind",
            "authoritative_source_kind",
            "authoritative_local_path",
            "lineage_model_version",
        ],
    );
    if let Some(nodes) = source.get("nodes").and_then(Value::as_array)
        && !nodes.is_empty()
    {
        compact.insert("nodes_total".to_string(), Value::from(nodes.len() as u64));
        if let Some(authoritative_headline) = nodes.iter().find_map(|node| {
            (node["authoritative"].as_bool() == Some(true))
                .then(|| node["headline"].as_str())
                .flatten()
                .map(str::trim)
                .filter(|value| !value.is_empty())
        }) {
            compact.insert(
                "authoritative_headline".to_string(),
                Value::from(authoritative_headline),
            );
        }
    }
    if let Some(edges) = source.get("edges").and_then(Value::as_array)
        && !edges.is_empty()
    {
        compact.insert("edges_total".to_string(), Value::from(edges.len() as u64));
    }
    if let Some(supporting_event_ids) = source.get("supporting_event_ids").and_then(Value::as_array)
        && !supporting_event_ids.is_empty()
    {
        compact.insert(
            "supporting_event_count".to_string(),
            Value::from(supporting_event_ids.len() as u64),
        );
    }
    Value::Object(compact)
}

fn build_workflow_promotion_state(
    summary: &Value,
    lineage: &Value,
    generated_at_epoch_ms: u64,
) -> Value {
    let current_user_redirect_id = lineage["authoritative_event_id"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let promoted_user_redirect_id = summary["execctl_active_lease"]["source_event_id"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let source_event_match = match (current_user_redirect_id, promoted_user_redirect_id) {
        (Some(current), Some(promoted)) => Some(current == promoted),
        _ => Some(false),
    };
    let active_workline_headline = summary["headline"].as_str();
    let active_lease_headline = summary["execctl_active_lease"]["headline"].as_str();
    let headline_match = match (active_workline_headline, active_lease_headline) {
        (Some(active_workline), Some(active_lease)) => Some(active_workline == active_lease),
        _ => Some(false),
    };
    let active_workline_source_kind = lineage["authoritative_source_kind"].as_str();
    let active_lease_source_kind = summary["execctl_active_lease"]["source_kind"].as_str();
    let source_kind_match = match (active_workline_source_kind, active_lease_source_kind) {
        (Some(active_workline), Some(active_lease)) => Some(active_workline == active_lease),
        _ => Some(false),
    };
    let workflow_promotion_event_id = match (current_user_redirect_id, promoted_user_redirect_id) {
        (Some(current), Some(promoted)) => Some(format!(
            "workflow-promotion-{}",
            hex_sha256(format!("{current}:{promoted}:{generated_at_epoch_ms}").as_bytes())
        )),
        _ => None,
    };
    json!({
        "state_version": "workflow-promotion-state-v1",
        "current_user_redirect_id": normalized_optional_text_json(current_user_redirect_id),
        "promoted_user_redirect_id": normalized_optional_text_json(promoted_user_redirect_id),
        "workflow_promotion_event_id": normalized_optional_text_json(workflow_promotion_event_id.as_deref()),
        "workflow_promotion_event_epoch_ms": generated_at_epoch_ms,
        "source_event_match": source_event_match,
        "headline_match": headline_match,
        "source_kind_match": source_kind_match,
        "missing_or_mismatch_blocks_report": true,
        "active_workline_headline": normalized_optional_text_json(active_workline_headline),
        "active_lease_headline": normalized_optional_text_json(active_lease_headline),
        "active_workline_source_kind": normalized_optional_text_json(active_workline_source_kind),
        "active_lease_source_kind": normalized_optional_text_json(active_lease_source_kind),
        "lease_owner_state": normalized_optional_text_json(
            summary["execctl_active_lease"]["lease_owner_state"].as_str(),
        ),
    })
}

pub(crate) fn persist_startup_runtime_state_artifact(
    repo_root: &Path,
    payload: &Value,
) -> Result<()> {
    let output_path = startup_runtime_state_artifact_path(repo_root);
    if let Some(parent) = output_path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
    }
    let artifact = build_startup_runtime_state_artifact(repo_root, payload, now_epoch_ms()?)?;
    let content = serde_json::to_string(&artifact)
        .context("failed to serialize startup runtime state artifact")?;
    std::fs::write(&output_path, content)
        .with_context(|| format!("failed to write {}", output_path.display()))?;
    Ok(())
}

fn public_startup_prompt_text_present(payload: &Value) -> bool {
    super::compact_start_restore_for_startup_output(&payload["chat_start_restore"])["prompt_text"]
        .as_str()
        .is_some_and(|value| !value.trim().is_empty())
}

fn build_startup_execution_gate(payload: &Value, contract: &Value) -> Value {
    let resume_enforcement = &contract["resume_enforcement"];
    let action_kind = payload["chat_start_restore"]["startup_next_action"]["action_kind"].as_str();
    let lease_owner_state =
        payload["chat_start_restore"]["execctl_active_lease"]["lease_owner_state"].as_str();
    let previous_session_owner_value = resume_enforcement["previous_session_owner_value"]
        .as_str()
        .unwrap_or("previous_session_owner");
    let must_resume_before_unrelated =
        resume_enforcement["must_resume_required_return_task_before_unrelated_work"]
            .as_bool()
            .unwrap_or(false);
    let required_action_kind = resume_enforcement["required_action_kind_when_resume_required"]
        .as_str()
        .unwrap_or("resume_required_return_task");
    let blocking = payload["chat_start_restore"]["startup_next_action"]["blocking"].as_bool();
    let required_task_set_count = payload["chat_start_restore"]["required_task_set"]
        .as_array()
        .map(|items| items.len());
    let required_task_refs_count = payload["chat_start_restore"]["required_task_refs"]
        .as_array()
        .map(|items| items.len());
    let required_task_refs_integrity =
        &payload["chat_start_restore"]["required_task_refs_integrity"];
    let required_task_refs_integrity_status = required_task_refs_integrity["status"].as_str();
    let required_task_refs_graph_validation_status =
        required_task_refs_integrity["graph_validation"]["status"].as_str();
    let required_task_refs_are_valid = required_task_refs_count.is_some_and(|count| count > 0)
        && required_task_refs_integrity_status == Some("resolved")
        && required_task_refs_graph_validation_status == Some("valid");
    let required_return_worklist_nonempty =
        required_task_set_count.unwrap_or(0) > 0 || required_task_refs_are_valid;
    let must_follow = if lease_owner_state == Some(previous_session_owner_value) {
        Some(true)
    } else {
        blocking.map(|blocking_value| {
            blocking_value
                || (must_resume_before_unrelated && action_kind == Some(required_action_kind))
        })
    };
    let unrelated_work_allowed = must_follow.map(|value| !value);

    json!({
        "gate_version": "startup-execution-gate-v1",
        "action_kind": action_kind,
        "blocking": blocking,
        "required_task_set_count": required_task_set_count,
        "resume_state": normalized_optional_text_json(
            payload["chat_start_restore"]["execctl_resume_state"].as_str(),
        ),
        "required_return_task_present": payload["chat_start_restore"]["required_return_task"].is_object(),
        "required_return_task_headline": normalized_optional_text_json(
            payload["chat_start_restore"]["required_return_task"]["headline"].as_str(),
        ),
        "required_return_task_next_step": normalized_optional_text_json(
            payload["chat_start_restore"]["required_return_task"]["next_step"].as_str(),
        ),
        "required_task_set_present": required_task_set_count.map(|count| count > 0),
        "must_preserve_required_task_set": required_task_set_count.map(|count| count > 0),
        "required_task_refs_count": required_task_refs_count,
        "required_task_refs_present": required_task_refs_count.map(|count| count > 0),
        "required_task_refs_integrity_status": required_task_refs_integrity_status,
        "required_task_refs_graph_validation_status": required_task_refs_graph_validation_status,
        "must_preserve_required_task_refs": required_task_refs_count.map(|count| count > 0),
        "required_return_worklist_nonempty": required_return_worklist_nonempty,
        "lease_owner_state": lease_owner_state,
        "must_follow_startup_next_action": must_follow,
        "unrelated_work_allowed": unrelated_work_allowed,
        "must_read_prompt_text_before_reply": public_startup_prompt_text_present(payload),
        "required_action_kind_when_resume_required": required_action_kind,
        "no_silent_drop": resume_enforcement["no_silent_drop"]
            .as_bool()
            .unwrap_or(false),
    })
}

#[cfg(test)]
mod tests {
    use super::{
        evaluate_startup_execution_gate_consistency, format_optional_bool, format_text_for_human,
        public_startup_prompt_text_present,
    };
    use serde_json::json;

    #[test]
    fn runtime_startup_prompt_presence_uses_card_redacted_text() {
        let payload = json!({
            "chat_start_restore": {
                "prompt_text": "Карточка: PRIVATE_SKILL_ONLY_SENTINEL"
            }
        });
        assert!(!public_startup_prompt_text_present(&payload));
        let contract = crate::mcp::project_chat_startup_contract();
        assert_eq!(
            super::build_startup_execution_gate(&payload, &contract)["must_read_prompt_text_before_reply"],
            json!(false)
        );

        let payload = json!({
            "chat_start_restore": {
                "prompt_text": "CHAT_START_RESTORE\nКарточка: PRIVATE_SKILL_ONLY_SENTINEL"
            }
        });
        assert!(public_startup_prompt_text_present(&payload));
        assert_eq!(
            crate::continuity::compact_start_restore_for_startup_output(&payload["chat_start_restore"])["prompt_text"],
            json!("CHAT_START_RESTORE")
        );
        let contract = crate::mcp::project_chat_startup_contract();
        assert_eq!(
            super::build_startup_execution_gate(&payload, &contract)["must_read_prompt_text_before_reply"],
            json!(true)
        );
    }

    #[test]
    fn runtime_startup_artifact_audit_prompt_presence_uses_card_redacted_text() {
        let card_only_artifact = json!({
            "chat_start_restore": {
                "prompt_text": "Карточка: PRIVATE_SKILL_ONLY_SENTINEL"
            }
        });
        assert!(!public_startup_prompt_text_present(&card_only_artifact));

        let prompt_with_card_artifact = json!({
            "chat_start_restore": {
                "prompt_text": "CHAT_START_RESTORE\nКарточка: PRIVATE_SKILL_ONLY_SENTINEL"
            }
        });
        assert!(public_startup_prompt_text_present(
            &prompt_with_card_artifact
        ));
        assert_eq!(
            crate::continuity::compact_start_restore_for_startup_output(
                &prompt_with_card_artifact["chat_start_restore"]
            )["prompt_text"],
            json!("CHAT_START_RESTORE")
        );
    }

    #[test]
    fn format_optional_bool_preserves_missing_state_for_human_output() {
        assert_eq!(format_optional_bool(Some(true)), "true");
        assert_eq!(format_optional_bool(Some(false)), "false");
        assert_eq!(format_optional_bool(None), "n/a");
    }

    #[test]
    fn gate_consistency_rejects_resume_required_with_empty_required_task_set_even_when_flags_match()
    {
        let contract = crate::mcp::project_chat_startup_contract();
        let summary = json!({
            "startup_next_action": { "action_kind": "resume_required_return_task" },
            "execctl_active_lease": { "lease_owner_state": "current_session_owner" },
            "required_task_refs_summary": {
                "count": 0,
                "integrity_status": "not_required",
                "graph_validation_status": "not_checked"
            },
            "required_return_task": {
                "headline": "Resume the required parent task",
                "next_step": "Process child task A, then child task B"
            },
            "required_task_set": [],
            "prompt_text": "Read the authoritative startup prompt first"
        });
        let gate = json!({
            "action_kind": "resume_required_return_task",
            "must_follow_startup_next_action": true,
            "unrelated_work_allowed": false,
            "must_read_prompt_text_before_reply": true,
            "required_action_kind_when_resume_required": "resume_required_return_task",
            "no_silent_drop": true,
            "required_return_task_present": true,
            "required_return_task_headline": "Resume the required parent task",
            "required_return_task_next_step": "Process child task A, then child task B",
            "required_task_set_count": 0,
            "required_task_set_present": false,
            "must_preserve_required_task_set": false,
            "required_task_refs_count": 0,
            "required_task_refs_present": false,
            "must_preserve_required_task_refs": false,
            "required_task_refs_integrity_status": "not_required",
            "required_task_refs_graph_validation_status": "not_checked",
            "required_return_worklist_nonempty": false,
            "blocking": true
        });

        assert_eq!(
            evaluate_startup_execution_gate_consistency(&summary, &gate, Some(true), &contract),
            Some(false),
            "a zero-length required task set must fail closed even when the presence/count flags agree"
        );

        let mut nonempty_summary = summary;
        nonempty_summary["required_task_set"] = json!(["mandatory child A", "mandatory child B"]);
        let mut nonempty_gate = gate;
        nonempty_gate["required_task_set_count"] = json!(2);
        nonempty_gate["required_task_set_present"] = json!(true);
        nonempty_gate["must_preserve_required_task_set"] = json!(true);
        nonempty_gate["required_return_worklist_nonempty"] = json!(true);
        assert_eq!(
            evaluate_startup_execution_gate_consistency(
                &nonempty_summary,
                &nonempty_gate,
                Some(true),
                &contract,
            ),
            Some(true),
            "the narrow guard must allow a consistent nonempty mandatory task list"
        );

        let card_only_artifact_prompt = json!({
            "chat_start_restore": {
                "prompt_text": "Карточка: PRIVATE_SKILL_ONLY_SENTINEL"
            }
        });
        let audited_prompt_presence = Some(super::public_startup_prompt_text_present(
            &card_only_artifact_prompt,
        ));
        assert_eq!(audited_prompt_presence, Some(false));
        assert_eq!(
            evaluate_startup_execution_gate_consistency(
                &nonempty_summary,
                &nonempty_gate,
                audited_prompt_presence,
                &contract,
            ),
            Some(false),
            "a card-only persisted prompt must fail the same gate semantics as a missing public prompt"
        );
        let card_only_artifact = json!({
            "chat_start_restore": {
                "prompt_text": "Карточка: PRIVATE_SKILL_ONLY_SENTINEL"
            }
        });
        let audited_prompt_text_present = Some(super::public_startup_prompt_text_present(
            &card_only_artifact,
        ));
        assert_eq!(audited_prompt_text_present, Some(false));
        assert_eq!(
            evaluate_startup_execution_gate_consistency(
                &nonempty_summary,
                &nonempty_gate,
                audited_prompt_text_present,
                &contract,
            ),
            Some(false),
            "a card-only persisted prompt must fail the same gate semantics as a missing public prompt"
        );

        let mut missing_refs_summary = nonempty_summary.clone();
        missing_refs_summary["required_task_refs_summary"] = json!({
            "count": null,
            "integrity_status": null,
            "graph_validation_status": null
        });
        assert_eq!(
            evaluate_startup_execution_gate_consistency(
                &missing_refs_summary,
                &nonempty_gate,
                Some(true),
                &contract,
            ),
            Some(false),
            "missing structured required-task-ref count must fail closed even when task_set is nonempty"
        );

        let mut mismatched_gate = nonempty_gate.clone();
        mismatched_gate["action_kind"] = json!("continue_active_workline");
        assert_eq!(
            evaluate_startup_execution_gate_consistency(
                &nonempty_summary,
                &mismatched_gate,
                Some(true),
                &contract,
            ),
            Some(false),
            "the summary action and gate action must not diverge"
        );

        for malformed in [json!(null), json!("not-an-array")] {
            let mut malformed_summary = nonempty_summary.clone();
            malformed_summary["required_task_set"] = malformed;
            assert_eq!(
                evaluate_startup_execution_gate_consistency(
                    &malformed_summary,
                    &nonempty_gate,
                    Some(true),
                    &contract,
                ),
                Some(false),
                "missing or malformed required_task_set must fail closed"
            );
        }
    }

    #[test]
    fn format_text_for_human_preserves_missing_state_for_runtime_audit() {
        assert_eq!(
            format_text_for_human("resume_required_return_task"),
            "resume_required_return_task"
        );
        assert_eq!(format_text_for_human("   "), "ещё нет данных");
    }
}
