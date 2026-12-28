use std::time::Duration;

use nsh_core::platform::HttpRequest;
use nsh_core::prelude::*;
use nsh_query::{QueryOptions, RefetchTrigger, Status, use_query_with};
use serde::Deserialize;

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Metrics {
    active_users: u32,
}

#[component]
pub fn LiveMetrics() -> impl IntoElement {
    let metrics = use_query_with::<Metrics, String, _, _>(
        "metrics",
        QueryOptions::new()
            .stale_time(Duration::from_secs(30))
            .gc_time(Duration::from_secs(300))
            .refetch_on_window_focus(RefetchTrigger::IfStale)
            .refetch_on_reconnect(RefetchTrigger::IfStale)
            .refetch_interval(Duration::from_secs(15))
            .refetch_interval_in_background(false),
        |_ctx| async {
            let response =
                fetch(HttpRequest::new("GET", "https://api.example.com/metrics")).await?;
            if !(200..300).contains(&response.status()) {
                return Err(format!("HTTP {}", response.status()));
            }
            serde_json::from_slice(&response.body).map_err(|err| err.to_string())
        },
    );

    text(move || match metrics.status_v5() {
        Status::Pending => "Loading...".to_owned(),
        Status::Error => match metrics.error() {
            Some(err) if !err.is_empty() => format!("Error: {err}"),
            _ => "Request failed".to_owned(),
        },
        Status::Success => metrics
            .data()
            .map_or_else(String::new, |m| format!("{} active", m.active_users)),
    })
}
