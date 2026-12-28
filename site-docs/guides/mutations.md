---
title: Create, update, and delete data
summary: Send write requests with mutations, refresh the cache afterward, and roll back failed optimistic updates.
kind: guide
---

## Send a write request

Use a mutation to create, update, or delete data on a server and track its pending, error, and success states. Place this component inside a profile screen.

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
use nsh_core::prelude::*;
use nsh_query::{MutationOptions, use_mutation_with};

pub fn rename_user(id: String) -> impl IntoElement {
    let rename = use_mutation_with::<String, String, String, _, _>(
        MutationOptions::new().scope(format!("user-{id}")),
        |name, _signal| async move { Ok(name) },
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

Mutations do not retry by default. An in-flight write finishes even if you leave the screen, and its settled result stays cached for five minutes. Add a scope ID so concurrent writes for the same resource run one at a time in order. If you start a second write before the first finishes, the handle reflects only the latest call and runs per-call callbacks only while mounted.

:::tsx
Wrap your app root in `<QueryClientProvider client={queryClient}>`. Generic arguments are ordered `<Data, Error, Variables, Context>`. `mutate` never rejects because errors stay on the mutation state; call `mutateAsync` when you need a promise to await or catch. Pass per-call `{ onSuccess, onError, onSettled }` as the second argument to `mutate`, and pass `scope: { id }` to serialize writes; `onMutate` runs when `mutate` is called, while the call is still queued. For full TanStack mutation option behavior, check the TanStack Query 5.x docs alongside the [TSX API reference](/query/latest/docs/api/tsx/).
:::

:::rust
Generic arguments on `use_mutation_with` are ordered `<Variables, Data, Error, _, _>`. `mutate` spawns on the mutation's owner, `mutate_by_ref` borrows and clones once, and `mutate_async` returns `Option<Result<T, E>>`. Pass per-call callbacks with `mutate_with` and `MutateOptions`. With `.scope(...)`, `on_mutate` runs when `mutate` is called, and queued calls report pending and paused until their turn. Calling `reset()` flips each running call's `QuerySignal`; the future keeps running unless your mutator checks that signal, and `MutationOptions` callbacks still run when it finishes. See the [Rust API reference](/query/latest/docs/api/rust/).
:::

## Update the cache after a write

Write the server response straight into the cache and invalidate matching keys so related screens stay current. Place this component inside a todo list screen.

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
use nsh_core::prelude::*;
use nsh_query::{MutationOptions, query_client, use_mutation_with};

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
        |title, _signal| async move { Ok(title) },
    );

    text("Add").on_press(move || add.mutate("Write docs".to_owned()))
}
```

Pressing **Add** sends `"Write docs"`, updates the `todos` cache entry, and marks matching `todos` queries stale so active views refetch.

Invalidation matches keys by prefix by default. Enable exact matching or filter by status and observer activity when you want fewer refetches. Entries created by direct cache writes without active observers start their five-minute cleanup timer immediately.

:::tsx
`setQueryData` creates the entry if missing. Use `client.setQueryData` for one entry or `client.setQueriesData` across filtered entries, and `client.invalidateQueries` with `{ queryKey, exact, type, stale, refetchType }`. Read cached values with `getQueryData` or `getQueriesData`. Invalidation does not cancel an initial load that has no data yet.
:::

:::rust
In the sample above, `update_query_data` is a no-op when no `todos` query entry exists yet (it returns `false` if absent). Use `client.set_query_data` to replace or create an entry, `client.update_query_data` to edit an existing entry, and `client.invalidate` or `client.invalidate_queries` with `QueryFilters`. Unlike TSX, invalidation in Rust replaces an in-flight initial load with the fresh request. On mutations, `.invalidates(...)` runs only on `Ok`; use `.on_settled(...)` to invalidate after both success and failure.
:::

## Show optimistic updates and roll back

Update the cache before the server responds, then restore the previous value if the request fails. Place this component inside a list row or detail screen.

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
use nsh_core::prelude::*;
use nsh_query::{MutationOptions, query_client, use_mutation_with, use_query};

#[component]
pub fn LikeButton() -> impl IntoElement {
    let liked = use_query::<bool, String, _, _>("liked", |_ctx| async { Ok(false) });

    let toggle = use_mutation_with::<bool, bool, String, _, _>(
        MutationOptions::new()
            .on_mutate(move |next: &bool| {
                query_client().cancel("liked");
                liked.set_data(*next);
            })
            .on_error(move |_err: &String, _next: &bool| {
                liked.rollback();
            })
            .on_settled(|_| query_client().invalidate("liked")),
        |_next, _signal| async { Err("offline".to_owned()) },
    );

    text(move || {
        if liked.data().unwrap_or(false) {
            "Liked"
        } else {
            "Like"
        }
    })
    .on_press(move || toggle.mutate(!liked.data().unwrap_or(false)))
}
```

Pressing the control flips its label at once while cancelling in-flight reads for that key. When the request fails, the label reverts to its previous state, and the query invalidates once settled to match the server.

Follow four steps for optimistic writes:

1. Cancel in-flight reads so a slow response cannot overwrite your optimistic value.
2. Snapshot the previous value and write the optimistic update.
3. Restore the snapshot if the request errors.
4. Invalidate the key when settled so the cache stays accurate.

:::tsx
`ToggleTodo` requires a parent component mounted inside `QueryClientProvider` that runs the `["todos"]` query and passes each `todo` down as a prop; do not add a second `skipToken` query on the same key inside the row, or it overwrites `queryFn` and breaks invalidation. Return `{ previous }` from `onMutate` and restore it in `onError` with `client.setQueryData`. Call `client.invalidateQueries` inside `onSettled` to re-sync after either outcome.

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
`liked.rollback()` restores the single previous slot saved by that query, and every successful write or fetch overwrites it. Even with `.scope(...)`, a refetch landing between `on_mutate` and `on_error` overwrites that slot. For reliable rollback, capture a per-call snapshot in `on_mutate`, pass the options to `use_mutation_with_context`, and restore it inside `on_error_ctx` (see the [Todo app example](/query/latest/docs/examples/basic/)). Every call runs its own `on_mutate`, `on_error`, `on_settled`, and `.invalidates(...)` callbacks. Use `.on_settled(...)` instead of `.invalidates(...)` when you want to re-sync on errors too.

> [!NOTE]
> Call `on_mutate` before `on_success_ctx`, `on_error_ctx`, or `on_settled_ctx` on `MutationOptions`. Calling `on_mutate` afterward clears those context hooks.
:::

## Next steps

- [Keep data fresh](/query/latest/docs/guides/keep-data-fresh/) — tune stale times, polling, and focus refetches.
- [Handle offline mode and persistence](/query/latest/docs/guides/persistence/) — pause writes offline and keep cached reads across restarts.
- [Todo app example](/query/latest/docs/examples/basic/) — see create, update, and delete mutations in one screen.
- [TSX API reference](/query/latest/docs/api/tsx/) and [Rust API reference](/query/latest/docs/api/rust/) — exported mutation and cache API names and signatures.
