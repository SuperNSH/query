use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{QueryOptions, use_query_with};

#[component]
pub fn Todos() -> impl IntoElement {
    let todos = use_query_with::<Vec<String>, String, _, _>(
        "todos",
        QueryOptions::default().stale_time(Duration::from_secs(30)),
        |_ctx| async { Ok(vec!["Ship multi-repo docs".to_owned()]) },
    );

    text(move || format!("{} todos", todos.with(|list| list.map_or(0, Vec::len))))
}
