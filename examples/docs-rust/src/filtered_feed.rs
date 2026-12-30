use nsh_core::prelude::*;
use nsh_query::{InfiniteQueryOptions, QueryKey, use_infinite_query};

use crate::paged_feed::FeedPage;

fn feed_for(topic: String) -> impl IntoElement {
    let feed = use_infinite_query::<u32, FeedPage, String, _, _>(
        QueryKey::from(["feed", topic.as_str()]),
        InfiniteQueryOptions::new(1_u32, |page: &FeedPage| page.next_cursor),
        move |page, _ctx| {
            let url = format!("https://api.example.com/feed?topic={topic}&page={page}");
            async move {
                let res = fetch(url).await?;
                if !res.ok() {
                    return Err(format!("HTTP {}", res.status()));
                }
                serde_json::from_slice(&res.body).map_err(|err| err.to_string())
            }
        },
    );
    text(move || {
        let pages = feed.pages();
        let items: Vec<_> = pages.iter().flat_map(|page| page.items.clone()).collect();
        items.join(", ")
    })
}

#[component]
pub fn FilteredFeed() -> impl IntoElement {
    let topic = signal("news".to_owned());
    view()
        .child(text("Show sports").on_press(move || topic.set("sports".to_owned())))
        .child(dynamic(move || {
            let topic = topic.get();
            untracked(|| feed_for(topic))
        }))
}
