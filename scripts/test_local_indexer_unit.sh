#!/usr/bin/env bash
# Owner-authorized local-only unit checks for indexer, continuity chunks, Edge Cache and retrieval helpers.
# This is NOT an integration/proof runner and must never be used for DB/service tests.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OWNER_HOME="${HOME:?HOME must identify the invoking OS user}"
CARGO_HOME_DIR="${CARGO_HOME:-$OWNER_HOME/.cargo}"
RUSTUP_HOME_DIR="${RUSTUP_HOME:-$OWNER_HOME/.rustup}"
CARGO="$CARGO_HOME_DIR/bin/cargo"
RUSTUP="$CARGO_HOME_DIR/bin/rustup"
SYSTEMD_RUN="$(command -v systemd-run || true)"
ENV_BIN="$(command -v env || true)"
SED_BIN="$(command -v sed || true)"
AWK_BIN="$(command -v awk || true)"

[[ -x "$CARGO" && -x "$RUSTUP" ]] || { echo "BLOCKED: pinned Cargo/Rustup executables are missing" >&2; exit 78; }
[[ -n "$SYSTEMD_RUN" && -n "$ENV_BIN" && -n "$SED_BIN" && -n "$AWK_BIN" ]] || {
  echo "BLOCKED: systemd-run/env/sed are required for local resource and environment isolation" >&2
  exit 78
}

RUSTUP_TOOLCHAIN_NAME="$(cd "$ROOT" && "$RUSTUP" show active-toolchain | "$AWK_BIN" 'NR == 1 {print $1}')"
[[ "$RUSTUP_TOOLCHAIN_NAME" =~ ^[A-Za-z0-9._+-]+$ ]] || { echo "BLOCKED: active Rust toolchain name is invalid" >&2; exit 78; }
ORT_REL="$("$SED_BIN" -nE 's/.*ORT_LIB_LOCATION[[:space:]]*=[[:space:]]*\{[[:space:]]*value[[:space:]]*=[[:space:]]*"([^"]+)".*/\1/p' "$ROOT/.cargo/config.toml" | head -n 1)"
[[ "$ORT_REL" == third_party/onnxruntime/* ]] || {
  echo "BLOCKED: Cargo config does not pin the expected in-repository ONNX Runtime path" >&2
  exit 78
}
ORT_LIB="$ROOT/$ORT_REL"
[[ -d "$ORT_LIB" ]] || { echo "BLOCKED: pinned ONNX Runtime directory is missing" >&2; exit 78; }

TMP_HOME="$(mktemp -d /tmp/amai-indexer-unit-home.XXXXXX)"
mkdir -p "$TMP_HOME/tmp"
trap 'rm -rf "$TMP_HOME"' EXIT
cd /tmp

run_cargo_test() {
  "$SYSTEMD_RUN" --user --scope --quiet \
    -p CPUQuota=300% \
    -p MemoryHigh=6442450944 \
    -p MemoryMax=8589934592 \
    -p MemorySwapMax=0 \
    "$ENV_BIN" -i \
      HOME="$TMP_HOME" \
      PATH="$CARGO_HOME_DIR/bin:/usr/bin:/bin" \
      CARGO_HOME="$CARGO_HOME_DIR" \
      RUSTUP_HOME="$RUSTUP_HOME_DIR" \
      RUSTUP_TOOLCHAIN="$RUSTUP_TOOLCHAIN_NAME" \
      CARGO_TARGET_DIR="$ROOT/target" \
      CARGO_BUILD_JOBS=1 \
      CARGO_NET_OFFLINE=true \
      TMPDIR="$TMP_HOME/tmp" \
      ORT_LIB_LOCATION="$ORT_LIB" \
      "$CARGO" \
        --offline \
        --config "source.crates-io.replace-with=\"vendored-sources\"" \
        --config "source.vendored-sources.directory=\"$ROOT/vendor\"" \
        test --quiet --locked --manifest-path "$ROOT/Cargo.toml" --bin amai "$@"
}

# Resolve the allowlist against the actual selected test binary once. A stale
# filter must never turn into a successful zero-test invocation.
TEST_LIST="$TMP_HOME/amai-indexer-test-list.txt"
run_cargo_test -- --list > "$TEST_LIST"

run_filter() {
  local filter="$1"
  local expected actual output
  expected="$("$AWK_BIN" -F ': ' -v filter="$filter" '$2 == "test" && index($1, filter) > 0 { count++ } END { print count + 0 }' "$TEST_LIST")"
  if [[ "$expected" -lt 1 ]]; then
    echo "FAIL: local indexer allowlist filter matched zero tests: $filter" >&2
    return 1
  fi
  if ! output="$(run_cargo_test "$filter" 2>&1)"; then
    printf '%s\n' "$output" >&2
    echo "FAIL: local indexer tests failed for filter: $filter" >&2
    return 1
  fi
  printf '%s\n' "$output"
  actual="$(printf '%s\n' "$output" | "$AWK_BIN" '/^running [0-9]+ tests?/ { print $2; exit }')"
  if [[ -z "$actual" || "$actual" -ne "$expected" ]]; then
    echo "FAIL: filter '$filter' selected $actual tests at runtime; expected $expected from the preflight list" >&2
    return 1
  fi
}

# Fixed allowlist: every selected test is a pure function/temporary-filesystem test.
# No DB, Qdrant, network, project store, or production credentials are available.
run_filter "embedding_thread_budget_tests"
run_filter "syntax::tests"
run_filter "indexer_does_not_publish_lexical_fallback_when_ast_admission_guard_closes"
run_filter "indexer_defers_file_when_preflight_estimate_cannot_fit"
run_filter "detected_language_without_active_tree_sitter_grammar_uses_lexical_fallback"
run_filter "observe_only_indexer_ledger_tracks_the_preflight_working_set"
run_filter "preflight_reservation_survives_observe_only_to_enforced_transition"
run_filter "completed_ast_releases_unused_preflight_reservation_after_peak_reconciliation"
run_filter "parser_progress_cancels_ast_when_governor_enforcement_starts_mid_parse"
run_filter "unprofiled_ast_shape_cancels_if_enforcement_starts_after_preflight"
run_filter "ast_projection_cancels_when_governor_capacity_falls_below_preflight_reservation"
run_filter "budget_drops_immediately_but_recovers_at_a_bounded_rate"
run_filter "parses_process_affinity_from_proc_status"
run_filter "cgroup_snapshot_tolerates_root_control_files_absent_and_inherits_cpuset"
run_filter "cgroup_snapshot_treats_unexposed_child_controllers_as_unlimited"
run_filter "missing_expected_cgroup_controller_files_remain_partial"
run_filter "unlimited_cgroup_without_leaf_cpu_controller_uses_inherited_cpuset"
run_filter "continuity_chunks_keep_exact_source_byte_spans_without_copying_content"
run_filter "code_chunk_content_is_derived_from_document_source_span"
run_filter "advisory_lock_is_exclusive_and_released_on_drop"
run_filter "code_index_workload_lock_serializes_independent_callers"
run_filter "code_index_deployment_lock_serializes_refresh_and_release"
run_filter "maintenance_config_reads_are_bounded_and_no_follow"
run_filter "qdrant_auth_strict_mode_accepts_only_explicit_boolean_values"
run_filter "qdrant_api_key_is_optional_until_strict_mode_is_enabled"
run_filter "postgres_infrastructure_probe_uses_cluster_wide_client_and_lock_views"
run_filter "embedding_batch_budget_uses_measured_working_set_and_padded_token_shape"
run_filter "model_load_permit_survives_worker_and_slot_drop_until_a_later_fresh_sample"
run_filter "stale_governor_publication_does_not_release_model_load_reservation"
run_filter "observe_only_sample_must_also_be_newer_before_releasing_model_load_reservation"
run_filter "stale_infrastructure_gate_does_not_hide_a_fresh_resource_sample"
run_filter "unprofiled_model_load_blocks_new_admission_across_enforcement_transition"
run_filter "only_the_measured_jina_model_has_a_qualified_thread_profile"
run_filter "stale_memory_snapshot_allows_permit_release_but_rejects_growth"
run_filter "cold_first_inference_is_not_mislearned_as_a_steady_state_batch_coefficient"
run_filter "legacy_budget_decision_without_resource_sample_timestamps_deserializes_fail_closed"
run_filter "same_e5_model_shares_one_code_and_memory_session"
run_filter "embedding_model_registry_has_one_canonical_supported_name_mapping"
run_filter "embedding_session_cache_identity_includes_thread_count"
run_filter "fastembed_batch_cardinality_mismatch_returns_an_error"
run_filter "dropped_caller_keeps_embedding_gate_until_worker_finishes"
run_filter "memory_embedding_vector_count_must_match_rows_before_qdrant"
run_filter "process_memory_status_parser_reads_rss_and_high_water_mark"
run_filter "expired_or_closed_resource_budget_blocks_the_next_indexer_boundary"
run_filter "config_loader_accepts_the_canonical_profile_and_rejects_unsafe_values"
run_filter "missing_resource_governor_config_fails_closed"
run_filter "malformed_resource_governor_config_fails_closed"
run_filter "direct_indexer_resource_governor_guard_"
run_filter "fallback_chunks_use_linear_byte_offsets_for_lf_and_crlf"
run_filter "fallback_chunks_bound_oversized_lines_without_breaking_utf8"
run_filter "fallback_chunks_preserve_overlap_for_normal_lines"
run_filter "fallback_chunks_skip_whitespace_only_segments"
run_filter "fallback_chunks_coalesce_short_lines_to_the_byte_budget"
run_filter "fallback_chunks_bound_metadata_for_millions_of_short_lines"
run_filter "fallback_chunk_spans_cover_source_without_gaps_across_line_shapes"
run_filter "embedding_token_budget_splits_chunks_on_utf8_boundaries_and_keeps_source_spans"
run_filter "embedding_byte_budget_splits_large_ast_chunks_before_tokenization"
run_filter "edge_cache::tests"
run_filter "staged_point_ids_"
run_filter "qdrant_staged_point_batches_are_bounded_and_cover_every_point"
run_filter "qdrant_request_clone_reservation_is_capped_to_one_staged_batch"
run_filter "staged_vector_fingerprint_is_repeatable_and_vector_sensitive"
run_filter "staged_payload_bytes_are_canonical_across_object_key_order"
run_filter "qdrant_insert_only_requires_server_version_1_17_or_newer"
run_filter "qdrant_insert_only_requires_majority_write_acknowledgement"
run_filter "qdrant_write_response_requires_explicit_completed_status"
run_filter "qdrant_cleanup_live_point_ids_are_unique_and_request_bounded"
run_filter "document_qdrant_point_id_lookup_rejects_oversized_generation"
run_filter "code_and_memory_qdrant_identity_domains_must_be_disjoint"
run_filter "qdrant_alias_binding_must_match_expected_collection"
run_filter "qdrant_point_id_lock_key_is_stable_and_point_scoped"
run_filter "qdrant_point_id_lock_keys_are_sorted_and_deduplicated"
run_filter "qdrant_orphan_cleanup_marker_persists_exact_scope_and_removes_idempotently"
run_filter "qdrant_cleanup_marker_shape_rejects_invalid_scope_and_path"
run_filter "qdrant_cleanup_replay_selector_rotates_fairly_with_bounded_batches"
run_filter "qdrant_cleanup_queue_lock_is_exclusive_and_released_on_drop"
run_filter "qdrant_cleanup_replay_cursor_is_bounded_and_no_follow"
run_filter "qdrant_cleanup_queue_reads_are_pinned_bounded_and_no_follow"
run_filter "synthetic_point_id_seed_is_repeatable_and_profile_scoped"
run_filter "synthetic_zipf_hot_key_distribution_is_repeatable_and_skewed"
run_filter "point_id_integration_target_guard_rejects_non_isolated_endpoints"
run_filter "semantic_qdrant_candidate_identity_rejects_cross_scope_point_id_collisions"
run_filter "semantic_qdrant_candidate_limit_uses_bounded_geometric_overfetch"
run_filter "unchanged_source_repairs_edge_cache_revision_without_reindexing"
run_filter "source_hash_rejects_files_larger_than_analysis_budget"
run_filter "file_hashing_streams_and_matches_in_memory_sha256"
run_filter "tree_sitter_is_bypassed_for_oversized_files"
run_filter "per_document_embedding_budget_caps_chunk_count_and_vector_bytes"
run_filter "file_memory_reservation_uses_the_larger_analysis_peak_and_exact_vector_bytes"
run_filter "file_memory_reservation_uses_measured_analysis_peak_and_exact_vectors"
run_filter "adaptive_memory_admission_"
run_filter "source_inventory_oracle_tracks_file_lifecycle_and_root_scope"
run_filter "code_index_path_policy_"
run_filter "global_ignore_patterns_are_relative_to_indexed_root"
run_filter "excluded_existing_source_is_stale_for_cleanup_but_included_source_is_preserved"
run_filter "collect_files_prunes_excluded_runtime_trees_before_descending"
run_filter "explicit_paths_cannot_bypass_project_path_policy"
run_filter "explicit_paths_file_is_deterministic_and_ignores_comments"
run_filter "persisted_snapshot_validation_rejects_corrupt_paths_and_revisions"
run_filter "source_inventory_rejects_non_utf8_paths_instead_of_lossy_identity"
run_filter "final_snapshot_revision_check_detects_same_size_change_and_missing_source"
run_filter "analyzed_source_revision_is_rechecked_before_publication"
run_filter "dirty_root_requeue_guard_"
run_filter "filesystem_observer_notifies_only_when_a_root_enters_the_dirty_queue"
run_filter "code_index_worker_wakeup_preempts_interval_and_consumes_one_stored_permit"
run_filter "filesystem_observer_worker_queue_age_100_samples"
run_filter "code_index_document_metadata_matches_root_identity"
run_filter "source_and_registered_root_changes_are_recoverable_and_retry_without_infrastructure_backoff"
run_filter "qdrant_cleanup_worker_uses_progress_deferred_and_infrastructure_backoff"
run_filter "qdrant_cleanup_worker_obeys_shared_governor_admission"
run_filter "qdrant_cleanup_enforced_pressure_transition_drains_only_the_admitted_pass"
run_filter "source_observer_detects_same_size_rewrite_with_restored_mtime"
run_filter "source_change_retry_state_is_not_misreported_as_success_or_infrastructure_failure"
run_filter "final_inventory_revalidation_detects_new_paths_and_respects_ignore_rules"
run_filter "snapshot_inventory_has_a_hard_metadata_budget"
run_filter "atomic_json_state_write_streams_and_syncs_replacements"
run_filter "automatic_maintenance_schedule_loads_validated_defaults"
run_filter "code_index_queue_manifest_is_invalidated_when_path_policy_changes"
run_filter "full_reconciliation_completion_allows_known_unavailable_roots_but_not_blocked_roots"
run_filter "dirty_completed_code_index_queue_is_rebuilt_while_a_blocked_root_keeps_reconciliation_due"
run_filter "project_root_"
run_filter "explicit_path_symlinks_are_rejected_and_stale_cleanup_does_not_follow_them"
run_filter "source_open_rejects_parent_symlink_swapped_after_inventory"
run_filter "source_metadata_rejects_noncanonical_relative_paths"
run_filter "concurrent_parent_symlink_swap_never_reads_outside_source"
run_filter "snapshot_batch_sizing_rejects_symlinked_parent"
run_filter "large_files_receive_a_single_file_batch_before_cursor_persist"
run_filter "code_index_inventory_state_migrates_v2_skipped_roots_into_the_new_schema"
run_filter "code_index_inventory_report_distinguishes_unavailable_roots_from_incomplete_scans"
run_filter "gate_consistency_rejects_resume_required_with_empty_required_task_set_even_when_flags_match"
run_filter "inspect_startup_runtime_state_reports_gate_semantics_consistent"
run_filter "inspect_startup_runtime_state_fails_closed_on_missing_required_task_set"
run_filter "startup_runtime_state_artifact_surfaces_machine_readable_return_fields"
run_filter "card_decay_"
run_filter "forgetting_"
run_filter "cold_tier_stale_epoch_math"
run_filter "purge_"
run_filter "ranking_"
run_filter "truth_ladder_keeps_current_dominant"
run_filter "forgetting_queries_share_protected_predicate_contract"
run_filter "compaction_preserves_protection_and_policy_provenance_boundaries"

echo "PASS: all allowlisted indexer/Edge Cache/retrieval/maintenance/memory-policy pure unit-test filters"
