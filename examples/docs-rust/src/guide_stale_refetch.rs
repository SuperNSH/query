use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{QueryOptions, RefetchTrigger, use_query_with};

#[component]
pub fn LiveMetrics() -> impl IntoElement {
    let metrics = use_query_with::<u32, String, _, _>(
        "metrics",
        QueryOptions::new()
            .stale_time(Duration::from_secs(30))
            .gc_time(Duration::from_secs(300))
            .refetch_on_window_focus(RefetchTrigger::IfStale)
            .refetch_on_reconnect(RefetchTrigger::IfStale)
            .refetch_interval(Duration::from_secs(15))
            .refetch_interval_in_background(false),
        |_ctx| async { Ok(42) },
    );

    text(move || format!("{} active", metrics.data().unwrap_or(0)))
}
