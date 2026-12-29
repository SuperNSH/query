use nsh_core::platform::HttpRequest;
use nsh_core::prelude::*;
use nsh_query::{MutationOptions, query_client, use_mutation_with};
use serde::Deserialize;

#[derive(Clone, Deserialize)]
pub struct Todo {
    pub id: String,
    pub title: String,
}

#[component]
pub fn AddAndPatchTodo() -> impl IntoElement {
    let client = query_client();
    let add = use_mutation_with::<String, Todo, String, _, _>(
        MutationOptions::new()
            .on_success(move |created: &Todo, _| {
                let created = created.clone();
                client.update_query_data::<Vec<Todo>, String>("todos", |old| {
                    let mut next = old?.clone();
                    next.insert(0, created);
                    Some(next)
                });
            })
            .invalidates("todos"),
        |title, _signal| async move {
            let body = serde_json::json!({ "title": title }).to_string();
            let res = fetch(
                HttpRequest::post("https://api.example.com/todos", body)
                    .header("content-type", "application/json"),
            )
            .await?;
            if !res.ok() {
                return Err(format!("HTTP {}", res.status()));
            }
            serde_json::from_slice(&res.body).map_err(|e| e.to_string())
        },
    );

    text("Add").on_press(move || add.mutate("Write docs".to_owned()))
}
