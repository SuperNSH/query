use nsh_core::prelude::*;
use nsh_query::{MutationOptions, query_client, use_mutation_with};

use crate::todo_api::{Todo, send_new};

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
        |title, _signal| send_new(title),
    );

    text("Add").on_press(move || add.mutate("Write docs".to_owned()))
}
