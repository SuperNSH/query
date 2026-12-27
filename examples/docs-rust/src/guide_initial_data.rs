use std::time::Duration;

use nsh_core::prelude::*;
use nsh_core::time::unix_ms;
use nsh_query::{QueryConfig, QueryKey, QueryOptions, use_query_by_config};

pub fn article_initial_data_view(id: Signal<String>, seeded_at_ms: u64) -> impl IntoElement {
    let config = QueryConfig::<String, String>::from(
        QueryOptions::new()
            .stale_time(Duration::from_secs(60))
            .initial_data_updated_at(seeded_at_ms),
    )
    .initial_data(|| "Draft title".to_owned());

    let article = use_query_by_config::<String, String, _, _, _>(
        move || QueryKey::new(["article".to_owned(), id.get()]),
        config,
        |ctx| async move { Ok(format!("Article {}", ctx.key.parts()[1])) },
    );

    view()
        .child(text(move || article.data().unwrap_or_default()))
        .child(text(
            move || {
                if article.is_stale() { "Stale" } else { "Fresh" }
            },
        ))
}

#[component]
pub fn ArticleScreen() -> impl IntoElement {
    let id = signal("1".to_owned());

    article_initial_data_view(id, unix_ms() as u64)
}
