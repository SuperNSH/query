use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{QueryConfig, QueryOptions, RetryPolicy, use_query_config};

pub fn resilient_profile(id: String) -> impl IntoElement {
    let config =
        QueryConfig::<String, String>::from(QueryOptions::new().retry(RetryPolicy::new(3)))
            .retry_if(|failure_count, error: &String| error != "not-found" && failure_count < 3)
            .retry_delay(|attempt, _error: &String| {
                let ms = (1_000_u64.saturating_mul(1_u64 << attempt.min(4))).min(10_000);
                Duration::from_millis(ms)
            });

    let attempts = Rc::new(Cell::new(0_u32));
    let profile =
        use_query_config::<String, String, _, _>(["profile", id.as_str()], config, move |_ctx| {
            attempts.set(attempts.get() + 1);
            let attempt = attempts.get();
            async move {
                if attempt <= 2 {
                    Err("busy".to_owned())
                } else {
                    Ok("Ada".to_owned())
                }
            }
        });

    text(move || match profile.error() {
        Some(err) => err,
        None => profile
            .data()
            .unwrap_or_else(|| format!("Attempt {}", profile.failure_count() + 1)),
    })
}

#[component]
pub fn ProfileScreen() -> impl IntoElement {
    resilient_profile("1".to_owned())
}
