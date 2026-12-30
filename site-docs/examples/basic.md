---
title: Todo app with optimistic updates
summary: A complete todo app that adds, checks, renames, and deletes items, and undoes a change that fails.
kind: example
---

This app shows a list of todos. Every change appears at once. If the change fails, the app puts the old list back and shows why.

The "server" is a list in memory, so the app runs without a backend. Like a real server, it can refuse a change. Two todos cannot have the same title, and you cannot delete a todo that is not done.

## Run it

Start from the project in [Quick start](/query/latest/docs/get-started/quick-start/). Save the sample as `src/todo_app.tsx` or `src/todo_app.rs`.

:::tsx
In `App.tsx`, import `TodoApp` from `"./src/todo_app"` and use it in place of `TodoList`. Then start the app with `nsh run`.
:::

:::rust
In `src/main.rs`, replace `mod todos;` with `mod todo_app;`, and replace `todos::todo_list` with `todo_app::todo_app`. Then pass `todo_app` to `content`, and start the app with `cargo run`.
:::

<!-- sample-pair: examples/docs-tsx/src/todo_app.tsx | examples/docs-rust/src/todo_app.rs -->
```tsx
import { List, signal, type Signal, Text, View } from "nsh";
import { Input } from "nsh/base";
import { createMutation, createQuery, useQueryClient } from "nsh-query";

interface Todo {
  id: number;
  title: string;
  done: boolean;
}

let saved: Todo[] = [{ id: 1, title: "Read the docs", done: false }];

function replaceTodo(todos: Todo[], changed: Todo): Todo[] {
  return todos.map((todo) => (todo.id === changed.id ? changed : todo));
}

function checkTitle(id: number, title: string) {
  if (saved.some((todo) => todo.id !== id && todo.title === title)) {
    throw new Error(`${title} is already on the list`);
  }
}

async function saveNew(title: string): Promise<void> {
  checkTitle(0, title);
  const id = Math.max(0, ...saved.map((todo) => todo.id)) + 1;
  saved = [{ id, title, done: false }, ...saved];
}

async function saveChange(changed: Todo): Promise<void> {
  checkTitle(changed.id, changed.title);
  saved = replaceTodo(saved, changed);
}

async function saveRemoval(id: number): Promise<void> {
  const open = saved.find((todo) => todo.id === id && !todo.done);
  if (open) throw new Error(`Finish ${open.title} before you delete it`);
  saved = saved.filter((todo) => todo.id !== id);
}

function createTodoMutation<V>(
  save: (value: V) => Promise<void>,
  apply: (todos: Todo[], value: V) => Todo[],
) {
  const client = useQueryClient();
  return createMutation<void, Error, V, { previous?: Todo[] }>(() => ({
    mutationFn: save,
    onMutate: async (value) => {
      await client.cancelQueries({ queryKey: ["todos"] });
      const previous = client.getQueryData<Todo[]>(["todos"]);
      client.setQueryData<Todo[]>(["todos"], (old) => old && apply(old, value));
      return { previous };
    },
    onError: (_error, _value, onMutateResult) => {
      if (onMutateResult?.previous) client.setQueryData(["todos"], onMutateResult.previous);
    },
    onSettled: () => client.invalidateQueries({ queryKey: ["todos"] }),
  }));
}

function TodoRow(props: {
  todo: () => Todo;
  editingId: Signal<number | null>;
  editDraft: Signal<string>;
  onChange: (changed: Todo) => void;
  onDelete: (id: number) => void;
}) {
  const startEditing = () => {
    props.editDraft.set(props.todo().title);
    props.editingId.set(props.todo().id);
  };
  const rename = () => {
    const title = props.editDraft().trim();
    if (!title) return;
    props.onChange({ ...props.todo(), title });
    props.editingId.set(null);
  };

  return (
    <View class="flex-row gap-2">
      <Text
        role="button"
        testID={`toggle-${props.todo().id}`}
        onPress={() => props.onChange({ ...props.todo(), done: !props.todo().done })}
      >
        {props.todo().done ? "[x]" : "[ ]"}
      </Text>
      {props.editingId() === props.todo().id ? (
        <View class="flex-row gap-2">
          <Input
            testID={`title-${props.todo().id}`}
            accessibilityLabel="Title"
            value={props.editDraft()}
            onChange={(event) => props.editDraft.set(event.value)}
          />
          <Text role="button" onPress={rename}>
            Save
          </Text>
        </View>
      ) : (
        <Text role="button" onPress={startEditing}>
          {props.todo().title}
        </Text>
      )}
      <Text
        role="button"
        testID={`delete-${props.todo().id}`}
        onPress={() => props.onDelete(props.todo().id)}
      >
        Delete
      </Text>
    </View>
  );
}

export function TodoApp() {
  const draft = signal("");
  const editingId = signal<number | null>(null);
  const editDraft = signal("");

  const todos = createQuery<Todo[]>(() => ({
    queryKey: ["todos"],
    queryFn: async () => saved,
  }));
  const add = createTodoMutation(saveNew, (list, title: string) => [
    { id: 0, title, done: false },
    ...list,
  ]);
  const change = createTodoMutation(saveChange, replaceTodo);
  const remove = createTodoMutation(saveRemoval, (list, id: number) =>
    list.filter((todo) => todo.id !== id),
  );

  const problems = () =>
    [add.error, change.error, remove.error].flatMap((error) => (error ? [error.message] : []));

  const submit = () => {
    const title = draft().trim();
    if (title) add.mutate(title, { onSuccess: () => draft.set("") });
  };

  return (
    <View class="flex-1 gap-3 p-4">
      <View class="flex-row gap-2">
        <Input
          testID="new-todo"
          accessibilityLabel="New todo"
          placeholder="Add a todo"
          value={draft()}
          onChange={(event) => draft.set(event.value)}
        />
        <Text role="button" onPress={submit}>
          Add
        </Text>
      </View>
      <Text>{problems().join(". ")}</Text>
      <Text>
        {todos.isPending
          ? "Loading todos..."
          : todos.isError
            ? `Failed: ${todos.error.message}`
            : `Todos: ${todos.data.length}`}
      </Text>
      <List class="flex-1" each={todos.data ?? []} keyExtractor={(todo) => String(todo.id)}>
        {(todo) => (
          <TodoRow
            todo={todo}
            editingId={editingId}
            editDraft={editDraft}
            onChange={(changed) => change.mutate(changed)}
            onDelete={(id) => remove.mutate(id)}
          />
        )}
      </List>
    </View>
  );
}
```

```rust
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
```

## What you see on screen

- Type a title and press **Add**. The new todo appears at the top.
- Press `[ ]` next to your new todo to mark it as done. Then press **Delete** to remove it.
- Press a title to edit it, then press **Save**.
- Add `Read the docs` a second time. The change is undone, and the screen shows `Read the docs is already on the list`.
- Press **Delete** on `Read the docs` while it is not done. It comes back, and the screen also shows `Finish Read the docs before you delete it`.

The app also shows `Loading todos...` before the first load ends, and `Failed:` with a message if the list cannot load. You will see these when you use a real server.

## How it works

All four changes use the same helper. It does the same steps each time:

1. Cancel any request for the list.
2. Keep a copy of the list, and show the change.
3. If the change fails, put the copy back.
4. Load the list again, so the screen matches the server.

If the list has not loaded yet, step 2 changes nothing.

The copy holds the whole list. So if two changes overlap and one fails, the list can be wrong until it loads again.

The text in the input is cleared only after the todo is saved. If the change fails, the user can fix the title and try again.

:::tsx
The state of the open edit box lives in `TodoApp`, not in the row. `List` reuses its rows for other items, so a row must not keep state of its own.
:::

:::rust
`each` keeps one row for each ID. A row can keep its own state, such as the text in the edit box.

The delete mutation lives in `TodoApp`, not in the row. The row disappears at once, and an error stored in it would disappear too.
:::

## Use a real server

Replace the function that reads the list and the three functions whose names start with `save`. Each one becomes a `fetch` call that returns an error when the request fails. Keep the arguments and return type of each function. The rest of the app stays the same. See [Create, update, and delete data](/query/latest/docs/guides/mutations/) for such calls. The IDs in this app are numbers. If your server uses text IDs, change the ID type everywhere the app uses it.

:::rust
The `save` functions are already `async`, so they can wait for `fetch(...).await`. To read todos from JSON, add `serde::Deserialize` to the `derive` line of `Todo`.
:::

## Next steps

- [Create, update, and delete data](/query/latest/docs/guides/mutations/)
- [Fetch data](/query/latest/docs/guides/fetching-data/)
- [Handle offline mode and persistence](/query/latest/docs/guides/persistence/)
