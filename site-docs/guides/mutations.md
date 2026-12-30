---
title: Create, update, and delete data
summary: Send changes to a server, update the screens that show the data, and undo a change that fails.
kind: guide
---

A **mutation** sends a change to your server, such as a new name or a deleted item. It tells you when the change is running, saved, or failed.

## Send a change

Create a mutation with the function that sends the request. Then call `mutate` with the new value.

Put this sample in `src/rename_user.tsx` or `src/rename_user.rs`.

<!-- sample-pair: examples/docs-tsx/src/guide_mutations.tsx | examples/docs-rust/src/guide_mutations.rs -->
```tsx
import { Text, View } from "nsh";
import { createMutation } from "nsh-query";

export function RenameUser(props: { id: string }) {
  const rename = createMutation<{ name: string }, Error, string>(() => ({
    mutationFn: (name) =>
      fetch(`https://api.example.com/users/${props.id}`, {
        method: "PATCH",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ name }),
      }).then((r) => {
        if (!r.ok) throw new Error(`HTTP ${r.status}`);
        return r.json() as Promise<{ name: string }>;
      }),
    scope: { id: `user-${props.id}` },
  }));

  return (
    <View class="gap-2">
      <Text role="button" onPress={() => rename.mutate("Ada")}>
        {rename.isPending ? "Saving..." : "Rename"}
      </Text>
      <Text>{rename.isError ? rename.error.message : (rename.data?.name ?? "")}</Text>
    </View>
  );
}
```

```rust
use nsh_core::platform::HttpRequest;
use nsh_core::prelude::*;
use nsh_query::{MutationOptions, use_mutation_with};
use serde::Deserialize;

#[derive(Deserialize)]
struct UserName {
    name: String,
}

pub fn rename_user(id: String) -> impl IntoElement {
    let fetch_id = id.clone();
    let rename = use_mutation_with::<String, String, String, _, _>(
        MutationOptions::new().scope(format!("user-{id}")),
        move |name, _signal| {
            let id = fetch_id.clone();
            async move {
                let body = serde_json::json!({ "name": name }).to_string();
                let url = format!("https://api.example.com/users/{id}");
                let res = fetch(
                    HttpRequest::new("PATCH", url)
                        .header("content-type", "application/json")
                        .body(body),
                )
                .await?;
                if !res.ok() {
                    return Err(format!("HTTP {}", res.status()));
                }
                let updated: UserName =
                    serde_json::from_slice(&res.body).map_err(|e| e.to_string())?;
                Ok(updated.name)
            }
        },
    );

    view()
        .gap_2()
        .child(
            text(move || {
                if rename.is_pending() {
                    "Saving..."
                } else {
                    "Rename"
                }
            })
            .on_press(move || rename.mutate("Ada".to_owned())),
        )
        .child(text(move || match rename.error() {
            Some(err) => err,
            None => rename.data().unwrap_or_default(),
        }))
}
```

**Rename** shows `Saving...` while the request runs. Then the screen shows `Ada` or the error.

A failed change does not try again by itself, because sending it twice could do harm. If the user leaves the screen, the request still finishes.

If you start a second change before the first ends, the mutation shows only the second one. The sample gives both changes the same **scope**, so they run one after the other. Without a scope, they run at the same time.

:::tsx
`mutate` never throws. Read `rename.error` to see what went wrong. To wait for the result, use `await rename.mutateAsync("Ada")`, which throws on failure.

Call `rename.reset()` to clear the result.
:::

:::rust
The first three types of `use_mutation_with` are the input, the result, and the error. To wait for the result, call `rename.mutate_async(...).await` inside `spawn(async move { ... })`. It returns `Some(Ok(data))` or `Some(Err(error))`.

Call `rename.reset()` to clear the result. It does not stop a request that is already running. It only sets the cancel signal, the second argument of your function, so your code can stop between steps.
:::

You can also pass callbacks to a single call, for example to close a form:

:::tsx
Use `rename.mutate("Ada", { onSuccess: () => close() })`, where `close` is your own function.
:::

:::rust
Use `rename.mutate_with("Ada".to_owned(), MutateOptions::new().on_success(move |_, _| close()))`, where `close` is your own function.
:::

These callbacks run only if the screen is still open and no newer call has started. Put work that must always happen in the mutation's own options.

## Update your screens after a change

The cache still holds the old list after a change. There are two ways to fix that, and this sample uses both:

- Add the server's answer to the saved list, so it appears at once.
- **Invalidate** the key. This marks the list as out of date, and open screens load it again.

First, put the requests in `src/todo_api.tsx` or `src/todo_api.rs`:

<!-- sample-pair: examples/docs-tsx/src/todo_api.tsx | examples/docs-rust/src/todo_api.rs -->
```tsx
export interface Todo {
  id: string;
  title: string;
  done: boolean;
}

export async function fetchTodos(signal: AbortSignal): Promise<Todo[]> {
  const res = await fetch("https://api.example.com/todos", { signal });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.json() as Promise<Todo[]>;
}

export async function sendNew(title: string): Promise<Todo> {
  const res = await fetch("https://api.example.com/todos", {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify({ title }),
  });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.json() as Promise<Todo>;
}

export async function sendToggle(id: string): Promise<void> {
  const res = await fetch(`https://api.example.com/todos/${id}/toggle`, { method: "POST" });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
}
```

```rust
use nsh_core::platform::HttpRequest;
use nsh_core::prelude::*;
use serde::Deserialize;

#[derive(Clone, Deserialize)]
pub struct Todo {
    pub id: String,
    pub title: String,
    pub done: bool,
}

pub async fn fetch_todos() -> Result<Vec<Todo>, String> {
    let res = fetch("https://api.example.com/todos").await?;
    if !res.ok() {
        return Err(format!("HTTP {}", res.status()));
    }
    serde_json::from_slice(&res.body).map_err(|err| err.to_string())
}

pub async fn send_new(title: String) -> Result<Todo, String> {
    let body = serde_json::json!({ "title": title }).to_string();
    let request = HttpRequest::post("https://api.example.com/todos", body)
        .header("content-type", "application/json");
    let res = fetch(request).await?;
    if !res.ok() {
        return Err(format!("HTTP {}", res.status()));
    }
    serde_json::from_slice(&res.body).map_err(|err| err.to_string())
}

pub async fn send_toggle(id: String) -> Result<(), String> {
    let url = format!("https://api.example.com/todos/{id}/toggle");
    let res = fetch(HttpRequest::new("POST", url)).await?;
    if res.ok() {
        Ok(())
    } else {
        Err(format!("HTTP {}", res.status()))
    }
}
```

Then put `AddAndPatchTodo` in `src/add_todo.tsx` or `src/add_todo.rs`. It works with a list under the key `todos` that gets its `Todo` items from `todo_api`:

<!-- sample-pair: examples/docs-tsx/src/guide_invalidation.tsx | examples/docs-rust/src/guide_invalidation.rs -->
```tsx
import { Text } from "nsh";
import { createMutation, useQueryClient } from "nsh-query";
import { sendNew, type Todo } from "./todo_api";

export function AddAndPatchTodo() {
  const client = useQueryClient();

  const add = createMutation<Todo, Error, string>(() => ({
    mutationFn: sendNew,
    onSuccess: (created) => {
      client.setQueryData<Todo[]>(["todos"], (old) => old && [created, ...old]);
      void client.invalidateQueries({ queryKey: ["todos"], refetchType: "active" });
    },
  }));

  return (
    <Text role="button" onPress={() => add.mutate("Write docs")}>
      Add
    </Text>
  );
}
```

```rust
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
```

**Add** sends `Write docs`. When the server answers, the new item appears first in that list, and the list loads again. To keep the sample short, it does not show errors. Read them from the mutation, as in the first sample.

If the list has not loaded yet, the sample adds nothing to it. A list with only one item would look complete when it is not.

Invalidating `todos` also covers longer keys that start with `todos`. If you are not sure what to do after a change, invalidating the key is enough.

If the list in your app has another key or another item type, change both to match. The list in the quick start holds plain text, so it does not fit this sample.

:::rust
Use the same data and error types as the list. With other types, `update_query_data` changes nothing.

`.invalidates("todos")` runs only when the change succeeds. To load the list again after a failure too, use `.on_settled(|_| query_client().invalidate("todos"))`.
:::

## Show the change before the server answers

You can update the screen at once and undo the change if the server refuses it. This is called an **optimistic update**.

This sample uses the requests from `todo_api` again. Put it in `src/toggle_todo.tsx` or `src/toggle_todo.rs`:

<!-- sample-pair: examples/docs-tsx/src/guide_optimistic.tsx | examples/docs-rust/src/guide_optimistic.rs -->
```tsx
import { Text } from "nsh";
import { createMutation, createQuery, useQueryClient } from "nsh-query";
import { fetchTodos, sendToggle, type Todo } from "./todo_api";

export function ToggleTodo(props: { id: string }) {
  const client = useQueryClient();
  const todos = createQuery<Todo[]>(() => ({
    queryKey: ["todos"],
    queryFn: ({ signal }) => fetchTodos(signal),
  }));

  const toggle = createMutation<void, Error, string, { previous?: Todo[] }>(() => ({
    mutationFn: sendToggle,
    onMutate: async (id) => {
      await client.cancelQueries({ queryKey: ["todos"] });
      const previous = client.getQueryData<Todo[]>(["todos"]);
      client.setQueryData<Todo[]>(["todos"], (old) =>
        old?.map((todo) => (todo.id === id ? { ...todo, done: !todo.done } : todo)),
      );
      return { previous };
    },
    onError: (_error, _id, onMutateResult) => {
      if (onMutateResult?.previous) client.setQueryData(["todos"], onMutateResult.previous);
    },
    onSettled: () => client.invalidateQueries({ queryKey: ["todos"] }),
  }));

  const label = () => {
    const todo = todos.data?.find((item) => item.id === props.id);
    return todo ? (todo.done ? "Done" : "Open") : "Loading...";
  };
  return (
    <Text role="button" onPress={() => toggle.mutate(props.id)}>
      {label()}
    </Text>
  );
}
```

```rust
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
```

Pressing the text switches between `Open` and `Done` at once. If the request fails, the text goes back. The sample does this in four steps:

1. Cancel requests for the list, so a late answer cannot replace your change.
2. Keep a copy of the list, then change the list in the cache.
3. If the request fails, put the copy back.
4. In both cases, load the list again to match the server.

If the list has not loaded yet, steps 2 and 3 change nothing. The request is still sent.

:::tsx
The value that `onMutate` returns is passed to `onError` as `onMutateResult`. Each call has its own copy, so two quick presses do not mix.
:::

:::rust
The value that `on_mutate` returns is passed to `on_error_ctx`. Each call has its own copy, so two quick presses do not mix. Call `on_mutate` before `on_error_ctx`, because it sets the type of that value.

> [!WARNING]
> Do not use `todos.rollback()` for this. It keeps only one old value per query, and any newer write or load replaces it.
:::

See the [TSX API](/query/latest/docs/api/tsx/) and [Rust API](/query/latest/docs/api/rust/) for every mutation option.

## Next steps

- [Todo app with optimistic updates](/query/latest/docs/examples/basic/)
- [Keep data fresh](/query/latest/docs/guides/keep-data-fresh/)
- [Handle offline mode and persistence](/query/latest/docs/guides/persistence/)
- [Troubleshooting](/query/latest/docs/guides/troubleshooting/)
