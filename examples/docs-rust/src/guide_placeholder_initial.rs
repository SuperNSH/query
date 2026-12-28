use std::time::Duration;

use nsh_core::platform::HttpRequest;
use nsh_core::prelude::*;
use nsh_query::{QueryKey, QueryOptions, use_query_by};
use serde::Deserialize;

#[derive(Clone, Deserialize)]
struct Article {
    title: String,
}

pub fn article_view(id: Signal<String>) -> impl IntoElement {
    let article = use_query_by::<Article, String, _, _, _>(
        move || QueryKey::new(["article".to_owned(), id.get()]),
        QueryOptions::new()
            .stale_time(Duration::from_secs(60))
            .keep_previous_data(),
        |ctx| async move {
            let url = format!("https://api.example.com/articles/{}", ctx.key.parts()[1]);
            let response = fetch(HttpRequest::new("GET", url)).await?;
            if !(200..300).contains(&response.status()) {
                return Err(format!("HTTP {}", response.status()));
            }
            serde_json::from_slice(&response.body).map_err(|err| err.to_string())
        },
    );

    view()
        .child(text(move || {
            article
                .data()
                .map_or_else(|| "Loading...".to_owned(), |a| a.title)
        }))
        .child(text(move || {
            if article.is_placeholder_data() {
                "Previous page"
            } else {
                "Current"
            }
        }))
}
