use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{QueryKey, QueryOptions, query_client, use_prefetch_query, use_query_with};

pub fn article_list_item(id: String) -> impl IntoElement {
    let key = QueryKey::new(["article".to_owned(), id.clone()]);
    let comments_key = QueryKey::new(["article-comments".to_owned(), id]);
    use_prefetch_query(
        key.clone(),
        QueryOptions::new().stale_time(Duration::from_secs(60)),
        |_ctx| async { Ok::<String, String>("Loaded article".to_owned()) },
    );

    let article = use_query_with::<String, String, _, _>(
        key,
        QueryOptions::new().stale_time(Duration::from_secs(60)),
        |_ctx| async { Ok("Loaded article".to_owned()) },
    );

    text(move || article.data().unwrap_or_else(|| "Loading...".to_owned())).on_press(move || {
        query_client().prefetch(comments_key.clone(), QueryOptions::new(), |_ctx| async {
            Ok::<Vec<String>, String>(vec!["First comment".to_owned()])
        });
    })
}

#[component]
pub fn ArticleList() -> impl IntoElement {
    article_list_item("1".to_owned())
}
