use nsh_core::prelude::*;
use nsh_query::{QueryKey, QueryOptions, query_client, use_query_with};

pub fn todo_key(filter: &str) -> QueryKey {
    QueryKey::from(["todos", filter])
}

#[component]
pub fn OpenTodoCount() -> impl IntoElement {
    let client = query_client();
    let todos = use_query_with::<Vec<String>, String, _, _>(
        todo_key("open"),
        QueryOptions::new(),
        |_ctx| async { Ok(vec!["Write docs".to_owned()]) },
    );

    text(move || format!("{} open", todos.with(|list| list.map_or(0, Vec::len))))
        .on_press(move || client.invalidate("todos"))
}
