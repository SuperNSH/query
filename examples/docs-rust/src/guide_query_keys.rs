use nsh_core::platform::HttpRequest;
use nsh_core::prelude::*;
use nsh_query::{QueryKey, QueryOptions, Status, query_client, use_query_with};

pub fn todo_key(filter: &str) -> QueryKey {
    QueryKey::from(["todos", filter])
}

#[component]
pub fn OpenTodoCount() -> impl IntoElement {
    let client = query_client();
    let todos = use_query_with::<Vec<String>, String, _, _>(
        todo_key("open"),
        QueryOptions::new(),
        |_ctx| async {
            let url = "https://api.example.com/todos?filter=open";
            let response = fetch(HttpRequest::new("GET", url)).await?;
            if !(200..300).contains(&response.status()) {
                return Err(format!("HTTP {}", response.status()));
            }
            serde_json::from_slice(&response.body).map_err(|err| err.to_string())
        },
    );

    text(move || match todos.status_v5() {
        Status::Pending => "Loading...".to_owned(),
        Status::Error => match todos.error() {
            Some(err) if !err.is_empty() => format!("Error: {err}"),
            _ => "Request failed".to_owned(),
        },
        Status::Success => format!("{} open", todos.with(|list| list.map_or(0, Vec::len))),
    })
    .on_press(move || client.invalidate("todos"))
}
