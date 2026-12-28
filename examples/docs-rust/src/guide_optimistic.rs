use nsh_core::platform::HttpRequest;
use nsh_core::prelude::*;
use nsh_query::{MutationOptions, query_client, use_mutation_with, use_query};
use serde::Deserialize;

#[derive(Clone, Deserialize)]
pub struct Todo {
    pub id: String,
    pub title: String,
    pub done: bool,
}

pub fn toggle_todo(id: String) -> impl IntoElement {
    let press_id = id.clone();
    let todos = use_query::<Vec<Todo>, String, _, _>("todos", |_ctx| async {
        let res = fetch(HttpRequest::new("GET", "https://api.example.com/todos")).await?;
        if !(200..300).contains(&res.status()) {
            return Err(format!("HTTP {}", res.status()));
        }
        serde_json::from_slice(&res.body).map_err(|e| e.to_string())
    });

    let toggle = use_mutation_with::<String, (), String, _, _>(
        MutationOptions::new()
            .on_mutate(move |target: &String| {
                query_client().cancel("todos");
                let mut next = todos.data().unwrap_or_default();
                if let Some(item) = next.iter_mut().find(|item| &item.id == target) {
                    item.done = !item.done;
                }
                todos.set_data(next);
            })
            .on_error(move |_err: &String, _target: &String| {
                todos.rollback();
            })
            .on_settled(|_| query_client().invalidate("todos")),
        |target, _signal| async move {
            let url = format!("https://api.example.com/todos/{target}");
            let res = fetch(HttpRequest::new("PATCH", &url)).await?;
            if !(200..300).contains(&res.status()) {
                return Err(format!("HTTP {}", res.status()));
            }
            Ok(())
        },
    );

    text(move || {
        let done = todos
            .data()
            .and_then(|list| list.into_iter().find(|item| item.id == id))
            .is_some_and(|item| item.done);
        if done { "Done" } else { "Open" }
    })
    .on_press(move || toggle.mutate(press_id.clone()))
}
