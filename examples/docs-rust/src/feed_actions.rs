use nsh_core::prelude::*;

use crate::paged_feed::use_feed;

#[component]
pub fn FeedActions() -> impl IntoElement {
    let feed = use_feed();
    view()
        .child(text("Reload").on_press(move || feed.refetch()))
        .child(text("Start over").on_press(move || feed.reset()))
        .child(when(
            move || feed.is_fetch_next_page_error(),
            move || text("Page failed. Try again").on_press(move || feed.fetch_next_page()),
        ))
}
