-- Targeted additive migration for memory-item freshness decay.
-- This is deliberately separate from the full bootstrap because legacy evidence
-- rows may predate current write-time validation and must not be rewritten here.

ALTER TABLE ami.memory_items
    ADD COLUMN IF NOT EXISTS freshness_updated_at TIMESTAMPTZ NOT NULL DEFAULT now();

ALTER TABLE ami.memory_items
    ALTER COLUMN freshness_updated_at SET DEFAULT now(),
    ALTER COLUMN freshness_updated_at SET NOT NULL;

ALTER TABLE ami.forgetting_audit_log
    DROP CONSTRAINT IF EXISTS forgetting_audit_log_action_check;

ALTER TABLE ami.forgetting_audit_log
    ADD CONSTRAINT forgetting_audit_log_action_check CHECK (
        action IN (
            'prune_ttl_expired',
            'prune_low_utility',
            'archive_cold_tier',
            'revalidate_stale',
            'dedup_compacted',
            'freshness_decay'
        )
    );

CREATE OR REPLACE FUNCTION ami.touch_memory_item_envelope()
RETURNS trigger
LANGUAGE plpgsql
AS $$
BEGIN
    IF ROW(
        NEW.item_kind, NEW.identity_key, NEW.title, NEW.summary, NEW.body,
        NEW.truth_state, NEW.trust_state, NEW.verification_state, NEW.lifecycle_state,
        NEW.source_event_ids, NEW.artifact_refs, NEW.message_refs, NEW.evidence_span,
        NEW.observed_at_epoch_ms, NEW.recorded_at_epoch_ms, NEW.valid_from_epoch_ms,
        NEW.valid_to_epoch_ms, NEW.last_verified_at_epoch_ms, NEW.metadata
    ) IS DISTINCT FROM ROW(
        OLD.item_kind, OLD.identity_key, OLD.title, OLD.summary, OLD.body,
        OLD.truth_state, OLD.trust_state, OLD.verification_state, OLD.lifecycle_state,
        OLD.source_event_ids, OLD.artifact_refs, OLD.message_refs, OLD.evidence_span,
        OLD.observed_at_epoch_ms, OLD.recorded_at_epoch_ms, OLD.valid_from_epoch_ms,
        OLD.valid_to_epoch_ms, OLD.last_verified_at_epoch_ms, OLD.metadata
    ) THEN
        NEW.freshness_updated_at = now();
    END IF;
    NEW.updated_at = now();
    NEW.object_version = COALESCE(OLD.object_version, 1) + 1;
    RETURN NEW;
END
$$;

DROP TRIGGER IF EXISTS trg_ami_memory_items_touch_envelope ON ami.memory_items;

CREATE TRIGGER trg_ami_memory_items_touch_envelope
BEFORE UPDATE ON ami.memory_items
FOR EACH ROW
EXECUTE FUNCTION ami.touch_memory_item_envelope();
