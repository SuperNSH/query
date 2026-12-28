use std::time::Duration;

use nsh_core::platform::HttpRequest;
use nsh_core::prelude::*;
use nsh_query::{QueryConfig, QueryKey, QueryOptions, use_query_by_config};
use serde::Deserialize;

#[derive(Clone, Deserialize)]
struct Article {
    title: String,
}

pub fn article_initial_data_view(id: Signal<String>, seeded_at_ms: u64) -> impl IntoElement {
    let config = QueryConfig::<Article, String>::from(
        QueryOptions::new()
            .stale_time(Duration::from_secs(60))
            .initial_data_updated_at(seeded_at_ms),
    )
    .initial_data(|| Article {
        title: "Draft title".to_owned(),
    });

    let article = use_query_by_config::<Article, String, _, _, _>(
        move || QueryKey::new(["article".to_owned(), id.get()]),
        config,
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
            article.data().map_or_else(String::new, |a| a.title)
        }))
        .child(text(
            move || {
                if article.is_stale() { "Stale" } else { "Fresh" }
            },
        ))
}
