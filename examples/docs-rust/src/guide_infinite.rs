use nsh_core::prelude::*;
use nsh_query::{InfiniteQueryOptions, use_infinite_query};

#[derive(Clone)]
pub struct FeedPage {
    pub items: Vec<String>,
    pub next_cursor: Option<u32>,
}

#[component]
pub fn PagedFeed() -> impl IntoElement {
    let feed = use_infinite_query::<u32, FeedPage, String, _, _>(
        "feed",
        InfiniteQueryOptions::new(1_u32, |page: &FeedPage| page.next_cursor).max_pages(5),
        |page, _ctx| async move {
            Ok(FeedPage {
                items: vec![format!("Item {page}")],
                next_cursor: (page < 3).then_some(page + 1),
            })
        },
    );

    view()
        .gap_2()
        .child(text(move || {
            feed.pages()
                .iter()
                .flat_map(|page| page.items.clone())
                .collect::<Vec<_>>()
                .join(", ")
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
            .on_press(move || {
                if feed.has_next_page() && !feed.is_fetching_next_page() {
                    feed.fetch_next_page();
                }
            }),
        )
}
