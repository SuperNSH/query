use std::cell::RefCell;

use nsh_core::element::input;
use nsh_core::prelude::*;
use nsh_query::{
    MutateOptions, Mutation, MutationOptions, query_client, use_mutation_with_context, use_query,
};

#[derive(Clone, PartialEq)]
struct Todo {
    id: u32,
    title: String,
    done: bool,
}

thread_local! {
    static SAVED: RefCell<Vec<Todo>> = RefCell::new(vec![Todo {
        id: 1,
        title: "Read the docs".to_owned(),
        done: false,
    }]);
}

fn check_title(todos: &[Todo], id: u32, title: &str) -> Result<(), String> {
    if todos
        .iter()
        .any(|todo| todo.id != id && todo.title == title)
    {
        return Err(format!("{title} is already on the list"));
    }
    Ok(())
}

async fn save_new(title: String) -> Result<(), String> {
    SAVED.with_borrow_mut(|todos| {
        check_title(todos, 0, &title)?;
        let id = todos.iter().map(|todo| todo.id).max().unwrap_or(0) + 1;
        let done = false;
        todos.insert(0, Todo { id, title, done });
        Ok(())
    })
}

async fn save_change(changed: Todo) -> Result<(), String> {
    SAVED.with_borrow_mut(|todos| {
        check_title(todos, changed.id, &changed.title)?;
        replace_todo(todos, &changed);
        Ok(())
    })
}

async fn save_removal(id: u32) -> Result<(), String> {
    SAVED.with_borrow_mut(|todos| {
        if let Some(open) = todos.iter().find(|todo| todo.id == id && !todo.done) {
            return Err(format!("Finish {} before you delete it", open.title));
        }
        todos.retain(|todo| todo.id != id);
        Ok(())
    })
}

fn replace_todo(todos: &mut [Todo], changed: &Todo) {
    if let Some(todo) = todos.iter_mut().find(|todo| todo.id == changed.id) {
        *todo = changed.clone();
    }
}

type Snapshot = Option<Vec<Todo>>;

fn use_todo_mutation<V, Fut>(
    save: fn(V) -> Fut,
    apply: fn(&mut Vec<Todo>, &V),
) -> Mutation<V, (), String, Snapshot>
where
    V: Clone + 'static,
    Fut: Future<Output = Result<(), String>> + 'static,
{
    use_mutation_with_context::<V, (), String, Snapshot, _, _>(
        MutationOptions::new()
            .on_mutate(move |value: &V| {
                let client = query_client();
                client.cancel("todos");
                let previous = client.data::<Vec<Todo>, String>("todos");
                client.update_query_data::<Vec<Todo>, String>("todos", |old| {
                    let mut next = old?.clone();
                    apply(&mut next, value);
                    Some(next)
                });
                previous
            })
            .on_error_ctx(|_err, _value, previous| {
                if let Some(previous) = previous {
                    query_client().set_query_data::<Vec<Todo>, String>("todos", previous.clone());
                }
            })
            .on_settled(|_value| query_client().invalidate("todos")),
        move |value, _signal| save(value),
    )
}

fn todo_row(
    todo: ReadSignal<Todo>,
    remove: Mutation<u32, (), String, Snapshot>,
) -> impl IntoElement {
    let id = todo.get_untracked().id;
    let change = use_todo_mutation(save_change, |todos, changed| replace_todo(todos, changed));
    let editing = signal(false);
    let draft = signal(String::new());

    let toggle = move || {
        let mut changed = todo.get_untracked();
        changed.done = !changed.done;
        change.mutate(changed);
    };
    let start_editing = move || {
        draft.set(todo.get_untracked().title);
        editing.set(true);
    };
    let rename = move || {
        let mut changed = todo.get_untracked();
        changed.title = draft.get_untracked().trim().to_owned();
        if !changed.title.is_empty() {
            change.mutate(changed);
            editing.set(false);
        }
    };

    view()
        .flex_row()
        .gap_2()
        .child(
            text(move || if todo.get().done { "[x]" } else { "[ ]" })
                .test_id(&format!("toggle-{id}"))
                .on_press(toggle),
        )
        .child(
            when(
                move || editing.get(),
                move || {
                    view()
                        .flex_row()
                        .gap_2()
                        .child(
                            input()
                                .test_id(&format!("title-{id}"))
                                .value(move || draft.get())
                                .on_change(move |title: &str| draft.set(title.to_owned())),
                        )
                        .child(text("Save").on_press(rename))
                },
            )
            .otherwise(move || text(move || todo.get().title).on_press(start_editing)),
        )
        .child(
            text("Delete")
                .test_id(&format!("delete-{id}"))
                .on_press(move || remove.mutate(id)),
        )
        .child(text(move || change.error().unwrap_or_default()))
}

#[component]
pub fn TodoApp() -> impl IntoElement {
    let todos = use_query::<Vec<Todo>, String, _, _>("todos", |_ctx| async {
        Ok(SAVED.with_borrow(Vec::clone))
    });
    let add = use_todo_mutation(save_new, |todos, title: &String| {
        let title = title.clone();
        let (id, done) = (0, false);
        todos.insert(0, Todo { id, title, done });
    });
    let remove = use_todo_mutation(save_removal, |todos, id| {
        todos.retain(|todo| todo.id != *id);
    });
    let draft = signal(String::new());
    let submit = move || {
        let title = draft.get_untracked().trim().to_owned();
        if !title.is_empty() {
            let clear = MutateOptions::new().on_success(move |_, _| draft.set(String::new()));
            add.mutate_with(title, clear);
        }
    };

    view()
        .gap_3()
        .p_4()
        .child(
            view()
                .flex_row()
                .gap_2()
                .child(
                    input()
                        .test_id("new-todo")
                        .placeholder("Add a todo")
                        .value(move || draft.get())
                        .on_change(move |title: &str| draft.set(title.to_owned()))
                        .on_submit(move |_: &str| submit()),
                )
                .child(text("Add").on_press(submit)),
        )
        .child(text(move || {
            let problems: Vec<_> = [add.error(), remove.error()]
                .into_iter()
                .flatten()
                .collect();
            problems.join(". ")
        }))
        .child(text(move || match (todos.error(), todos.data()) {
            (Some(err), _) => format!("Failed: {err}"),
            (None, None) => "Loading todos...".to_owned(),
            (None, Some(list)) => format!("Todos: {}", list.len()),
        }))
        .child(each(
            move || todos.data().unwrap_or_default(),
            |todo| todo.id,
            move |todo, _index| todo_row(todo, remove),
        ))
}
