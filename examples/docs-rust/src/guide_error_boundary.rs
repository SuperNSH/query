use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{
    QueryConfig, QueryOptions, RetryPolicy, use_query_config, use_query_error_reset_boundary,
};

#[component]
pub fn ProfileWithBoundary() -> impl IntoElement {
    let attempts = signal(0_u32);
    let profile = use_query_config::<String, String, _, _>(
        "profile",
        QueryConfig::<String, String>::from(QueryOptions::new().retry(RetryPolicy::no_retries()))
            .throw_on_error(),
        move |_ctx| async move {
            timer(Duration::from_millis(10)).await;
            let attempt = attempts.get_untracked() + 1;
            attempts.set(attempt);
            if attempt <= 2 {
                Err(format!("attempt {attempt}"))
            } else {
                Ok("Ada".to_owned())
            }
        },
    );
    let boundary = use_query_error_reset_boundary();

    catch_error(
        move || text(move || profile.data().unwrap_or_else(|| "Loading...".to_owned())),
        move |error, reset| {
            view()
                .gap_2()
                .child(text(move || format!("Failed: {}", error.message)))
                .child(text("Try again").on_press(move || {
                    boundary.reset();
                    reset.reset();
                }))
        },
    )
}
