use nsh_core::platform::HttpRequest;
use nsh_core::prelude::*;
use nsh_query::{
    QueryConfig, QueryOptions, RetryPolicy, use_query_config, use_query_error_reset_boundary,
};
use serde::Deserialize;

#[derive(Clone, PartialEq, Deserialize)]
struct Profile {
    name: String,
}

#[component]
pub fn ProfileWithBoundary() -> impl IntoElement {
    let profile = use_query_config::<Profile, String, _, _>(
        "profile",
        QueryConfig::<Profile, String>::from(QueryOptions::new().retry(RetryPolicy::no_retries()))
            .throw_on_error(),
        |_ctx| async {
            let res = fetch(HttpRequest::new("GET", "https://api.example.com/profile")).await?;
            if !(200..300).contains(&res.status()) {
                return Err(format!("HTTP {}", res.status()));
            }
            serde_json::from_slice::<Profile>(&res.body).map_err(|err| err.to_string())
        },
    );
    let boundary = use_query_error_reset_boundary();

    catch_error(
        move || {
            text(move || {
                profile
                    .data()
                    .map_or_else(|| "Loading...".to_owned(), |p| p.name)
            })
        },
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
