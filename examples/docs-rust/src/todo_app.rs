use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{
    MutationOptions, QueryOptions, query_client, use_mutation_with_context, use_query_with,
};

#[derive(Clone, PartialEq)]
pub struct Todo {
    pub id: String,
    pub title: String,
    pub done: bool,
}

#[derive(Clone)]
pub enum TodoEdit {
    Toggle(String),
    Rename { id: String, title: String },
}

#[component]
pub fn TodoApp() -> impl IntoElement {
    let store = Rc::new(RefCell::new(vec![Todo {
        id: "1".to_owned(),
        title: "Read the docs".to_owned(),
        done: false,
    }]));
    let next_id = Rc::new(RefCell::new(2_u32));

    let list_store = store.clone();
    let todos = use_query_with::<Vec<Todo>, String, _, _>(
        "todos",
        QueryOptions::new().stale_time(Duration::from_secs(30)),
        move |_ctx| {
            let items = list_store.borrow().clone();
            async move { Ok(items) }
        },
    );

    let add_store = store.clone();
    let add_id = next_id.clone();
    let add = use_mutation_with_context::<String, Todo, String, Option<Vec<Todo>>, _, _>(
        MutationOptions::new()
            .on_mutate(move |title: &String| {
                query_client().cancel("todos");
                let previous = todos.data();
                let optimistic = Todo {
                    id: format!("temp-{title}"),
                    title: title.clone(),
                    done: false,
                };
                todos.set_data({
                    let mut list = previous.clone().unwrap_or_default();
                    list.insert(0, optimistic);
                    list
                });
                previous
            })
            .on_error_ctx(
                move |_err: &String, _title: &String, previous: &Option<Vec<Todo>>| {
                    if let Some(previous) = previous {
                        todos.set_data(previous.clone());
                    }
                },
            )
            .on_settled(|_| query_client().invalidate("todos")),
        move |title, _signal| {
            let store = add_store.clone();
            let id_counter = add_id.clone();
            async move {
                let id = {
                    let mut current = id_counter.borrow_mut();
                    let out = current.to_string();
                    *current += 1;
                    out
                };
                let todo = Todo {
                    id,
                    title,
                    done: false,
                };
                store.borrow_mut().insert(0, todo.clone());
                Ok(todo)
            }
        },
    );

    let edit_store = store.clone();
    let edit = use_mutation_with_context::<TodoEdit, (), String, Option<Vec<Todo>>, _, _>(
        MutationOptions::new()
            .on_mutate(move |change: &TodoEdit| {
                query_client().cancel("todos");
                let previous = todos.data();
                query_client().update_query_data::<Vec<Todo>, String>("todos", |old| {
                    let mut next = old.cloned()?;
                    match change {
                        TodoEdit::Toggle(id) => {
                            if let Some(item) = next.iter_mut().find(|item| item.id == *id) {
                                item.done = !item.done;
                            }
                        }
                        TodoEdit::Rename { id, title } => {
                            if let Some(item) = next.iter_mut().find(|item| item.id == *id) {
                                item.title = title.clone();
                            }
                        }
                    }
                    Some(next)
                });
                previous
            })
            .on_error_ctx(
                move |_err: &String, _change: &TodoEdit, previous: &Option<Vec<Todo>>| {
                    if let Some(previous) = previous {
                        todos.set_data(previous.clone());
                    }
                },
            )
            .on_settled(|_| query_client().invalidate("todos")),
        move |change, _signal| {
            let store = edit_store.clone();
            async move {
                let mut list = store.borrow_mut();
                match change {
                    TodoEdit::Toggle(id) => {
                        if let Some(item) = list.iter_mut().find(|item| item.id == id) {
                            item.done = !item.done;
                        }
                    }
                    TodoEdit::Rename { id, title } => {
                        if let Some(item) = list.iter_mut().find(|item| item.id == id) {
                            item.title = title;
                        }
                    }
                }
                Ok(())
            }
        },
    );

    let delete_store = store;
    let remove = use_mutation_with_context::<String, (), String, Option<Vec<Todo>>, _, _>(
        MutationOptions::new()
            .on_mutate(move |id: &String| {
                query_client().cancel("todos");
                let previous = todos.data();
                query_client().update_query_data::<Vec<Todo>, String>("todos", |old| {
                    Some(
                        old.cloned()
                            .unwrap_or_default()
                            .into_iter()
                            .filter(|item| item.id != *id)
                            .collect(),
                    )
                });
                previous
            })
            .on_error_ctx(
                move |_err: &String, _id: &String, previous: &Option<Vec<Todo>>| {
                    if let Some(previous) = previous {
                        todos.set_data(previous.clone());
                    }
                },
            )
            .on_settled(|_| query_client().invalidate("todos")),
        move |id, _signal| {
            let store = delete_store.clone();
            async move {
                store.borrow_mut().retain(|item| item.id != id);
                Ok(())
            }
        },
    );

    view()
        .gap_3()
        .p_4()
        .child(text(move || {
            todos.with(|list| match list {
                None => "Loading todos...".to_owned(),
                Some(items) if items.is_empty() => "No todos yet.".to_owned(),
                Some(items) => items
                    .iter()
                    .map(|item| format!("{} {}", if item.done { "[x]" } else { "[ ]" }, item.title))
                    .collect::<Vec<_>>()
                    .join(" | "),
            })
        }))
        .child(text("Add").on_press(move || add.mutate("Write examples".to_owned())))
        .child(text("Toggle first").on_press(move || edit.mutate(TodoEdit::Toggle("1".to_owned()))))
        .child(text("Rename first").on_press(move || {
            edit.mutate(TodoEdit::Rename {
                id: "1".to_owned(),
                title: "Updated".to_owned(),
            });
        }))
        .child(text("Delete first").on_press(move || remove.mutate("1".to_owned())))
}
