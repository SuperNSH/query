use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{InfiniteQueryOptions, use_infinite_query};

#[derive(Clone)]
pub struct Post {
    pub id: String,
    pub title: String,
}

#[derive(Clone)]
pub struct FeedPage {
    pub items: Vec<Post>,
    pub next_cursor: Option<u32>,
}

async fn load_feed_page(page: u32) -> Result<FeedPage, String> {
    timer(Duration::from_millis(20)).await;
    Ok(FeedPage {
        items: vec![Post {
            id: page.to_string(),
            title: format!("Post {page}"),
        }],
        next_cursor: (page < 3).then_some(page + 1),
    })
}

#[component]
pub fn InfiniteFeed() -> impl IntoElement {
    let feed = use_infinite_query::<u32, FeedPage, String, _, _>(
        "feed",
        InfiniteQueryOptions::new(1_u32, |page: &FeedPage| page.next_cursor).max_pages(5),
        |page, _ctx| load_feed_page(page),
    );

    view()
        .gap_3()
        .p_4()
        .child(text("Refresh").on_press(move || feed.refetch()))
        .child(text(move || {
            if feed.is_pending() {
                "Loading feed...".to_owned()
            } else {
                feed.pages()
                    .iter()
                    .flat_map(|page| page.items.iter().map(|post| post.title.clone()))
                    .collect::<Vec<_>>()
                    .join(", ")
            }
        }))
        .child(text(move || match feed.error() {
            Some(err) if feed.is_fetch_next_page_error() => {
                format!("Next page failed: {err}")
            }
            Some(err) => format!("Refresh failed: {err}"),
            None => String::new(),
        }))
        .child(
            text(move || {
                if feed.is_fetching_next_page() {
                    "Loading more..."
                } else if feed.has_next_page() {
                    "Load more"
                } else {
                    "End of feed"
                }
            })
            .on_press(move || {
                if feed.has_next_page() && !feed.is_fetching_next_page() {
                    feed.fetch_next_page();
                }
            }),
        )
}
