use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{QueryConfig, QueryKey, QueryOptions, use_query_by_config};

pub fn article_view(id: Signal<String>, seeded_at_ms: u64) -> impl IntoElement {
    let config = QueryConfig::<String, String>::from(
        QueryOptions::new()
            .stale_time(Duration::from_secs(60))
            .initial_data_updated_at(seeded_at_ms)
            .keep_previous_data(),
    )
    .initial_data(|| "Draft title".to_owned());

    let article = use_query_by_config::<String, String, _, _, _>(
        move || QueryKey::new(["article".to_owned(), id.get()]),
        config,
        |ctx| async move { Ok(format!("Article {}", ctx.key.parts()[1])) },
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
