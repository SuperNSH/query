---
title: Create, update, and delete data
summary: Send write requests with mutations, refresh the cache afterward, and roll back failed optimistic updates.
kind: guide
---

## Send a write request

Use a mutation to create, update, or delete data on a server. It tracks pending, error, and success states. Place this component inside a profile screen.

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
      <Text role="button" onPress={() => rename.reset()}>
        Reset
      </Text>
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
                let body = serde_json::to_vec(&serde_json::json!({ "name": name }))
                    .map_err(|e| e.to_string())?;
                let url = format!("https://api.example.com/users/{id}");
                let res = fetch(
                    HttpRequest::new("PATCH", &url)
                        .header("content-type", "application/json")
                        .body(body),
                )
                .await?;
                if !(200..300).contains(&res.status()) {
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
        .child(text("Reset").on_press(move || rename.reset()))
}
```

Pressing **Rename** changes the button label to `Saving...` while the request runs. When it finishes, the screen displays `Ada` or the error message. Pressing **Reset** clears the result back to idle.

Mutations do not retry by default. A running write finishes even if you leave the screen, and its final result stays cached for five minutes. Add a scope ID so concurrent writes for the same resource run one at a time. Starting a second write before the first finishes updates the handle with only the latest call. Per-call callbacks run only while the screen stays mounted.

:::tsx
Wrap your app root in `<QueryClientProvider client={queryClient}>`. Generic parameters are ordered `<Data, Error, Variables, Context>`.

- `mutate` stores errors on mutation state and never rejects.
- `mutateAsync` returns a promise you can await or catch.
- Pass `{ onSuccess, onError, onSettled }` as the second argument to `mutate` for per-call callbacks.
- Pass `scope: { id }` to run writes for one resource in order; `onMutate` runs immediately when `mutate` is called.

See the [TSX API](/query/latest/docs/api/tsx/) for full option signatures.
:::

:::rust
Generic parameters on `use_mutation_with` are ordered `<Variables, Data, Error, _, _>`.

- `mutate` spawns the request on the mutation's owner.
- `mutate_by_ref` borrows the input and clones it once.
- `mutate_async` returns `Option<Result<T, E>>`.
- `mutate_with` accepts `MutateOptions` for per-call callbacks.
- `.scope(...)` queues writes in order; `on_mutate` runs right away, and queued calls stay pending until their turn.
- `reset()` flips each running call's `QuerySignal`, but the future keeps running unless your mutator checks it.

See the [Rust API](/query/latest/docs/api/rust/) for full option signatures.
:::

## Update the cache after a write

Write the server response into the cache and mark matching keys stale so active screens reload. Place this component inside a todo list screen.

<!-- sample-pair: examples/docs-tsx/src/guide_invalidation.tsx | examples/docs-rust/src/guide_invalidation.rs -->
```tsx
import { Text } from "nsh";
import { createMutation, useQueryClient } from "nsh-query";

interface Todo {
  id: string;
  title: string;
}

export function AddAndPatchTodo() {
  const client = useQueryClient();

  const add = createMutation<Todo, Error, string>(() => ({
    mutationFn: (title) =>
      fetch("https://api.example.com/todos", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ title }),
      }).then((r) => {
        if (!r.ok) throw new Error(`HTTP ${r.status}`);
        return r.json() as Promise<Todo>;
      }),
    onSuccess: (created) => {
      client.setQueryData<Todo[]>(["todos"], (old) => (old ? [created, ...old] : [created]));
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
                    let mut next = old.cloned().unwrap_or_default();
                    next.insert(0, created);
                    Some(next)
                });
            })
            .invalidates("todos"),
        |title, _signal| async move {
            let body = serde_json::to_vec(&serde_json::json!({ "title": title }))
                .map_err(|e| e.to_string())?;
            let res = fetch(
                HttpRequest::new("POST", "https://api.example.com/todos")
                    .header("content-type", "application/json")
                    .body(body),
            )
            .await?;
            if !(200..300).contains(&res.status()) {
                return Err(format!("HTTP {}", res.status()));
            }
            serde_json::from_slice(&res.body).map_err(|e| e.to_string())
        },
    );

    text("Add").on_press(move || add.mutate("Write docs".to_owned()))
}
```

Pressing **Add** sends `"Write docs"`, prepends the response to the `todos` cache entry, and marks matching `todos` queries stale so active screens reload.

Invalidation matches keys by prefix by default. Use exact matching or filter by status to trigger fewer reloads. Cache entries created with direct writes and no mounted screen start their five-minute cleanup timer right away.

:::tsx
- `client.setQueryData` creates or updates one entry.
- `client.setQueriesData` updates every entry matching a filter.
- `client.invalidateQueries` accepts `{ queryKey, exact, type, stale, refetchType }`.
- `getQueryData` and `getQueriesData` read cached values.

Invalidation does not cancel an initial load that has no data yet. See the [TSX API](/query/latest/docs/api/tsx/).
:::

:::rust
- `client.set_query_data` creates or replaces an entry.
- `client.update_query_data` edits an existing entry and returns `false` if absent.
- `client.invalidate` and `client.invalidate_queries` take `QueryFilters`.
- `.invalidates(...)` runs only on `Ok`; use `.on_settled(...)` to invalidate after errors too.

Unlike TSX, invalidation in Rust replaces a running initial load with a fresh request. See the [Rust API](/query/latest/docs/api/rust/).
:::

## Show optimistic updates and roll back

Update the cache before the server responds. Restore the previous value if the request fails. Place this component inside a list row or detail screen.

<!-- sample-pair: examples/docs-tsx/src/guide_optimistic.tsx | examples/docs-rust/src/guide_optimistic.rs -->
```tsx
import { Text } from "nsh";
import { createMutation, useQueryClient } from "nsh-query";

interface Todo {
  id: string;
  title: string;
  done: boolean;
}

export function ToggleTodo(props: { todo: Todo }) {
  const client = useQueryClient();

  const toggle = createMutation<void, Error, string, { previous?: Todo[] }>(() => ({
    mutationFn: async (id) => {
      const res = await fetch(`https://api.example.com/todos/${id}`, { method: "PATCH" });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
    },
    onMutate: async (id) => {
      await client.cancelQueries({ queryKey: ["todos"] });
      const previous = client.getQueryData<Todo[]>(["todos"]);
      client.setQueryData<Todo[]>(["todos"], (old) =>
        old?.map((item) => (item.id === id ? { ...item, done: !item.done } : item)),
      );
      return { previous };
    },
    onError: (_error, _id, context) => {
      if (context?.previous) {
        client.setQueryData(["todos"], context.previous);
      }
    },
    onSettled: () => {
      void client.invalidateQueries({ queryKey: ["todos"] });
    },
  }));

  return (
    <Text role="button" onPress={() => toggle.mutate(props.todo.id)}>
      {props.todo.done ? "Done" : "Open"}
    </Text>
  );
}
```
```rust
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
```

Pressing the label flips it immediately while canceling any running reads for `"todos"`. If the request fails, the label reverts. When the request finishes, the query invalidates to match the server.

Follow four steps for optimistic writes:

1. Cancel running reads so a slow response cannot overwrite your change.
2. Save the previous value and write the optimistic value.
3. Restore the saved value if the request fails.
4. Invalidate the key when the request finishes to stay accurate.

:::tsx
Mount `ToggleTodo` inside a parent component under `QueryClientProvider` that fetches `["todos"]` and passes each `todo` as a prop. Do not add a second `skipToken` query for the same key inside the row, or it overwrites `queryFn`.

Return `{ previous }` from `onMutate` and restore it in `onError` with `client.setQueryData`. Call `client.invalidateQueries` in `onSettled` to re-sync.

<!-- sample: examples/docs-tsx/App.tsx#optimistic_list -->
```tsx
function OptimisticTodoList() {
  const todos = createQuery<{ id: string; title: string; done: boolean }[]>(() => ({
    queryKey: ["todos"],
    queryFn: async () => {
      const res = await fetch("https://api.example.com/todos");
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      return res.json();
    },
  }));

  return (
    <View>
      {todos.data?.map((todo) => (
        <ToggleTodo todo={todo} />
      ))}
    </View>
  );
}
```
:::

:::rust
`todos.rollback()` restores the single previous slot saved by that query. Any later write or fetch overwrites that slot.

For reliable rollback, save a per-call snapshot in `on_mutate`, pass the options to `use_mutation_with_context`, and restore it in `on_error_ctx`. See [Todo App with Optimistic Updates](/query/latest/docs/examples/basic/) for that pattern.

> [!NOTE]
> Call `on_mutate` before `on_success_ctx`, `on_error_ctx`, or `on_settled_ctx` on `MutationOptions`. Calling `on_mutate` afterward clears those context hooks.
:::

## Next steps

- [Keep data fresh](/query/latest/docs/guides/keep-data-fresh/) — tune stale times, polling, and focus reloads.
- [Handle offline mode and persistence](/query/latest/docs/guides/persistence/) — pause writes offline and keep cached reads across restarts.
- [Todo App with Optimistic Updates](/query/latest/docs/examples/basic/) — see create, update, and delete mutations in one screen.
- [TSX API](/query/latest/docs/api/tsx/) and [Rust API](/query/latest/docs/api/rust/) — exported mutation and cache signatures.
