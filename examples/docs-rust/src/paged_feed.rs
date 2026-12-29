use nsh_core::prelude::*;
use nsh_query::{InfiniteQuery, InfiniteQueryOptions, use_infinite_query};
use serde::Deserialize;

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeedPage {
    pub items: Vec<String>,
    pub next_cursor: Option<u32>,
}

pub fn use_feed() -> InfiniteQuery<u32, FeedPage, String> {
    use_infinite_query(
        "feed",
        InfiniteQueryOptions::new(1_u32, |page: &FeedPage| page.next_cursor).max_pages(5),
        |page, _ctx| async move {
            let res = fetch(format!("https://api.example.com/feed?page={page}")).await?;
            if !res.ok() {
                return Err(format!("HTTP {}", res.status()));
            }
            serde_json::from_slice(&res.body).map_err(|err| err.to_string())
        },
    )
}

#[component]
pub fn PagedFeed() -> impl IntoElement {
    let feed = use_feed();
    view()
        .child(text(move || {
            let pages = feed.pages();
            let items: Vec<_> = pages.iter().flat_map(|page| page.items.clone()).collect();
            items.join(", ")
        }))
        .child(
            text(move || {
                if feed.is_fetching_next_page() {
                    "Loading more..."
                } else if feed.has_next_page() {
                    "Load more"
                } else {
                    "End"
                }
            })
            .on_press(move || feed.fetch_next_page()),
        )
}
