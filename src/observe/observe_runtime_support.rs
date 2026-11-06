use super::*;

pub(super) async fn with_postgres_advisory_lock<T, F, Fut>(
    db: &Client,
    key: i64,
    acquire_error: &'static str,
    release_error: &'static str,
    f: F,
) -> Result<T>
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = Result<T>>,
{
    crate::postgres::with_postgres_advisory_lock(db, key, acquire_error, release_error, f).await
}

pub(super) fn observe_refresh_profile_enabled() -> bool {
    std::env::var("AMAI_PROFILE_OBSERVE_REFRESH")
        .map(|value| {
            let normalized = value.trim().to_ascii_lowercase();
            !normalized.is_empty() && normalized != "0" && normalized != "false"
        })
        .unwrap_or(false)
}

pub(super) fn observe_refresh_read_only_mode_enabled() -> bool {
    std::env::var("AMAI_OBSERVE_REFRESH_READ_ONLY")
        .map(|value| value.trim() == "1")
        .unwrap_or(false)
}

pub(super) fn observe_refresh_profile_event(stage: &str, phase: &str) {
    if observe_refresh_profile_enabled() {
        eprintln!("[amai-observe-refresh] stage={stage} phase={phase}");
    }
}

pub(super) async fn timed_future<T, F>(
    timings: &mut serde_json::Map<String, Value>,
    label: &str,
    future: F,
) -> T
where
    F: Future<Output = T>,
{
    let started = Instant::now();
    observe_refresh_profile_event(label, "started");
    let value = future.await;
    let elapsed_ms = started.elapsed().as_millis() as u64;
    timings.insert(label.to_string(), Value::from(elapsed_ms));
    if observe_refresh_profile_enabled() {
        eprintln!("[amai-observe-refresh] stage={label} phase=completed elapsed_ms={elapsed_ms}");
    }
    value
}
