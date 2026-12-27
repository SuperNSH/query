use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{QueryOptions, RefetchTrigger, use_query_with};

#[component]
pub fn LiveMetrics() -> impl IntoElement {
    let samples = Rc::new(Cell::new(0_u32));
    let metrics = use_query_with::<u32, String, _, _>(
        "metrics",
        QueryOptions::new()
            .stale_time(Duration::from_secs(30))
            .gc_time(Duration::from_secs(300))
            .refetch_on_window_focus(RefetchTrigger::IfStale)
            .refetch_on_reconnect(RefetchTrigger::IfStale)
            .refetch_interval(Duration::from_secs(15))
            .refetch_interval_in_background(false),
        move |_ctx| {
            samples.set(samples.get() + 1);
            let active = samples.get();
            async move { Ok(active) }
        },
    );

    text(move || format!("{} active", metrics.data().unwrap_or(0)))
}
