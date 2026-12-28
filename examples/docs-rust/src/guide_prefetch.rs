use std::time::Duration;

use nsh_core::platform::HttpRequest;
use nsh_core::prelude::*;
use nsh_query::{QueryKey, QueryOptions, query_client, use_prefetch_query, use_query_with};
use serde::Deserialize;
use serde::de::DeserializeOwned;

#[derive(Clone, Deserialize)]
struct Article {
    #[allow(dead_code)]
    id: String,
    title: String,
}

async fn fetch_json<T: DeserializeOwned>(url: String) -> Result<T, String> {
    let res = fetch(HttpRequest::new("GET", &url)).await?;
    if !(200..300).contains(&res.status()) {
        return Err(format!("HTTP {}", res.status()));
    }
    serde_json::from_slice(&res.body).map_err(|e| e.to_string())
}

pub fn article_list_item(id: String) -> impl IntoElement {
    let key = QueryKey::new(["article".to_owned(), id.clone()]);
    let detail_key = QueryKey::new(["article-detail".to_owned(), id.clone()]);
    let comments_key = QueryKey::new(["article-comments".to_owned(), id.clone()]);
    let article_id = id.clone();
    let detail_id = id.clone();

    let article = use_query_with::<Article, String, _, _>(
        key,
        QueryOptions::new().stale_time(Duration::from_secs(60)),
        move |_ctx| {
            let id = article_id.clone();
            async move { fetch_json(format!("https://api.example.com/articles/{id}")).await }
        },
    );

    use_prefetch_query(
        detail_key,
        QueryOptions::new().stale_time(Duration::from_secs(60)),
        move |_ctx| {
            let id = detail_id.clone();
            async move {
                fetch_json::<Article>(format!("https://api.example.com/articles/{id}/detail")).await
            }
        },
    );

    text(move || {
        article
            .data()
            .map_or_else(|| "Loading...".to_owned(), |a| a.title)
    })
    .on_press(move || {
        let id = id.clone();
        query_client().prefetch(comments_key.clone(), QueryOptions::new(), move |_ctx| {
            let id = id.clone();
            async move {
                fetch_json::<Vec<String>>(format!("https://api.example.com/articles/{id}/comments"))
                    .await
            }
        });
    })
}
