use std::sync::Mutex;

use nsh_core::prelude::*;
use nsh_query::{MutationOptions, query_client, use_mutation_with, use_query};

static SERVER: Mutex<Vec<String>> = Mutex::new(Vec::new());

async fn create_todo(title: String) -> Result<String, String> {
    let mut server = SERVER.lock().map_err(|error| error.to_string())?;
    server.insert(0, title.clone());
    Ok(title)
}

async fn list_todos() -> Result<Vec<String>, String> {
    let mut todos = SERVER.lock().map_err(|error| error.to_string())?.clone();
    todos.push("Existing".to_owned());
    Ok(todos)
}

#[component]
pub fn AddAndPatchTodo() -> impl IntoElement {
    let client = query_client();
    let add = use_mutation_with::<String, String, String, _, _>(
        MutationOptions::new()
            .on_success(move |created: &String, _| {
                let created = created.clone();
                client.update_query_data::<Vec<String>, String>("todos", |old| {
                    let mut next = old.cloned().unwrap_or_default();
                    next.insert(0, created);
                    Some(next)
                });
            })
            .invalidates("todos"),
        |title, _signal| create_todo(title),
    );

    text("Add").on_press(move || add.mutate("Write docs".to_owned()))
}

#[component]
pub fn TodoScreen() -> impl IntoElement {
    let todos = use_query::<Vec<String>, String, _, _>("todos", |_ctx| list_todos());

    view()
        .gap_2()
        .p_4()
        .child(add_and_patch_todo())
        .child(text(move || {
            todos.with(|list| list.map_or(String::new(), |items| items.join(", ")))
        }))
}
