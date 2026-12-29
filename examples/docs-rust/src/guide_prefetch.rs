use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{QueryKey, QueryOptions, query_client, use_query_with};
use serde::Deserialize;

#[derive(Clone, Deserialize)]
struct Article {
    title: String,
}

async fn fetch_article(id: String) -> Result<Article, String> {
    let res = fetch(format!("https://api.example.com/articles/{id}")).await?;
    if !res.ok() {
        return Err(format!("HTTP {}", res.status()));
    }
    serde_json::from_slice(&res.body).map_err(|err| err.to_string())
}

fn article_options() -> QueryOptions {
    QueryOptions::new().stale_time(Duration::from_secs(60))
}

pub fn article_row(id: String) -> impl IntoElement {
    text("Read the article").on_press(move || {
        let key = QueryKey::from(["article", id.as_str()]);
        let id = id.clone();
        query_client().prefetch(key, article_options(), move |_ctx| {
            fetch_article(id.clone())
        });
    })
}

pub fn article_screen(id: String) -> impl IntoElement {
    let key = QueryKey::from(["article", id.as_str()]);
    let article = use_query_with(key, article_options(), move |_ctx| {
        fetch_article(id.clone())
    });

    text(move || {
        article
            .data()
            .map_or_else(|| "Loading...".to_owned(), |article| article.title)
    })
}
