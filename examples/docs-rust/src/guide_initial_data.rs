use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{QueryConfig, QueryOptions, use_query_config};
use serde::Deserialize;

#[derive(Clone, Deserialize)]
struct Article {
    title: String,
}

async fn fetch_article(url: String) -> Result<Article, String> {
    let response = fetch(url).await?;
    if !response.ok() {
        return Err(format!("HTTP {}", response.status()));
    }
    serde_json::from_slice(&response.body).map_err(|err| err.to_string())
}

pub fn article_initial_data_view(id: String, title: String, seeded_at_ms: u64) -> impl IntoElement {
    let config = QueryConfig::<Article, String>::from(
        QueryOptions::new()
            .stale_time(Duration::from_secs(60))
            .initial_data_updated_at(seeded_at_ms),
    )
    .initial_data(move || Article {
        title: title.clone(),
    });

    let url = format!("https://api.example.com/articles/{id}");
    let article = use_query_config(["article", id.as_str()], config, move |_ctx| {
        fetch_article(url.clone())
    });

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
