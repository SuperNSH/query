use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{QueryOptions, use_query_with};

#[component]
pub fn TodoList() -> impl IntoElement {
    let todos = use_query_with::<Vec<String>, String, _, _>(
        "todos",
        QueryOptions::new().stale_time(Duration::from_secs(30)),
        |_ctx| async {
            let response = fetch("https://api.example.com/todos").await?;
            if !response.ok() {
                return Err(format!("HTTP {}", response.status()));
            }
            serde_json::from_slice(&response.body).map_err(|err| err.to_string())
        },
    );

    view().gap_2().p_4().child(text(move || {
        if todos.is_pending() {
            "Loading...".to_owned()
        } else if let Some(err) = todos.error() {
            err
        } else {
            todos.with(|list| list.map_or(String::new(), |items| items.join(", ")))
        }
    }))
}
