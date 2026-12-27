use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{QueryKey, QueryOptions, use_query_by};

pub fn article_view(id: Signal<String>) -> impl IntoElement {
    let article = use_query_by::<String, String, _, _, _>(
        move || QueryKey::new(["article".to_owned(), id.get()]),
        QueryOptions::new()
            .stale_time(Duration::from_secs(60))
            .keep_previous_data(),
        |ctx| async move {
            timer(Duration::from_secs(1)).await;
            Ok(format!("Article {}", ctx.key.parts()[1]))
        },
    );

    view()
        .child(text(move || article.data().unwrap_or_default()))
        .child(text(move || {
            if article.is_placeholder_data() {
                "Previous page"
            } else {
                "Current"
            }
        }))
}

#[component]
pub fn ArticleScreen() -> impl IntoElement {
    let id = signal("1".to_owned());

    view()
        .gap_2()
        .p_4()
        .child(article_view(id))
        .child(text("Next article").on_press(move || id.set("2".to_owned())))
}
