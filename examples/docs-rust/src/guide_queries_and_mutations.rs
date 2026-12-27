use std::sync::Mutex;

use nsh_core::prelude::*;
use nsh_query::{Mutation, MutationOptions, use_mutation_with, use_query};

static SERVER: Mutex<Vec<String>> = Mutex::new(Vec::new());

async fn save_todo(title: String) -> Result<(), String> {
    SERVER
        .lock()
        .map_err(|error| error.to_string())?
        .push(title);
    Ok(())
}

async fn list_todos() -> Result<Vec<String>, String> {
    let mut todos = vec!["Existing".to_owned()];
    todos.extend(SERVER.lock().map_err(|error| error.to_string())?.clone());
    Ok(todos)
}

pub fn add_todo_mutation() -> Mutation<String, (), String> {
    use_mutation_with(
        MutationOptions::new().invalidates("todos"),
        |title: String, _signal| save_todo(title),
    )
}

#[component]
pub fn TodoScreen() -> impl IntoElement {
    let todos = use_query::<Vec<String>, String, _, _>("todos", |_ctx| list_todos());
    let add = add_todo_mutation();

    view()
        .gap_2()
        .p_4()
        .child(
            text(move || {
                if add.is_pending() {
                    "Saving..."
                } else {
                    "Add todo"
                }
            })
            .on_press(move || add.mutate("Ship docs".to_owned())),
        )
        .child(text(move || {
            todos.with(|list| list.map_or(String::new(), |items| items.join(", ")))
        }))
}
