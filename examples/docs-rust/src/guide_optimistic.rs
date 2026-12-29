use nsh_core::prelude::*;
use nsh_query::{MutationOptions, query_client, use_mutation_with_context, use_query};

use crate::todo_api::{Todo, fetch_todos, send_toggle};

pub fn toggle_todo(id: String) -> impl IntoElement {
    let todos = use_query::<Vec<Todo>, String, _, _>("todos", |_ctx| fetch_todos());

    let toggle = use_mutation_with_context::<String, (), String, Option<Vec<Todo>>, _, _>(
        MutationOptions::new()
            .on_mutate(move |id: &String| {
                query_client().cancel("todos");
                let previous = todos.data();
                query_client().update_query_data::<Vec<Todo>, String>("todos", |old| {
                    let mut next = old?.clone();
                    let todo = next.iter_mut().find(|todo| todo.id == *id)?;
                    todo.done = !todo.done;
                    Some(next)
                });
                previous
            })
            .on_error_ctx(move |_err, _id, previous| {
                if let Some(previous) = previous {
                    todos.set_data(previous.clone());
                }
            })
            .on_settled(|_id| query_client().invalidate("todos")),
        |id, _signal| send_toggle(id),
    );

    let press_id = id.clone();
    text(move || {
        let list = todos.data().unwrap_or_default();
        match list.iter().find(|todo| todo.id == id) {
            Some(todo) if todo.done => "Done",
            Some(_) => "Open",
            None => "Loading...",
        }
    })
    .on_press(move || toggle.mutate(press_id.clone()))
}
