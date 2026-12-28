use std::time::Duration;

use nsh_core::platform::HttpRequest;
use nsh_core::prelude::*;
use nsh_query::{QueryConfig, QueryOptions, RetryPolicy, use_query_config};
use serde::Deserialize;

#[derive(Clone, PartialEq, Deserialize)]
struct Profile {
    name: String,
}

pub fn resilient_profile(id: String) -> impl IntoElement {
    let config =
        QueryConfig::<Profile, String>::from(QueryOptions::new().retry(RetryPolicy::new(3)))
            .retry_if(|failure_count, error: &String| error != "HTTP 404" && failure_count < 3)
            .retry_delay(|attempt, _error: &String| {
                let ms = (1_000_u64.saturating_mul(1_u64 << attempt.min(4))).min(10_000);
                Duration::from_millis(ms)
            });

    let url = format!("https://api.example.com/users/{id}");
    let profile = use_query_config::<Profile, String, _, _>(
        ["profile", id.as_str()],
        config,
        move |_ctx| {
            let url = url.clone();
            async move {
                let res = fetch(HttpRequest::new("GET", url.as_str())).await?;
                if !(200..300).contains(&res.status()) {
                    return Err(format!("HTTP {}", res.status()));
                }
                serde_json::from_slice::<Profile>(&res.body).map_err(|err| err.to_string())
            }
        },
    );

    text(move || match profile.error() {
        Some(err) => err,
        None => profile
            .data()
            .map_or_else(|| format!("Attempt {}", profile.failure_count() + 1), |p| p.name),
    })
}
