---
title: Invalidation and Updating the Cache
summary: Keep cached lists and detail screens synchronized after mutations succeed.
---

<!-- sample-pair: examples/docs-tsx/src/guide_invalidation.tsx | examples/docs-rust/src/guide_invalidation.rs -->
```tsx
import { mount, Text, View } from "nsh";
import {
  createMutation,
  createQuery,
  QueryClient,
  QueryClientProvider,
  useQueryClient,
} from "nsh-query";

const client = new QueryClient();

interface Todo {
  id: string;
  title: string;
}

function AddAndPatchTodo() {
  const client = useQueryClient();

  const add = createMutation<Todo, Error, string>(() => ({
    mutationFn: (title) =>
      fetch("https://api.example.com/todos", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ title }),
      }).then((r) => r.json() as Promise<Todo>),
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

function TodoScreen() {
  const todos = createQuery<Todo[]>(() => ({
    queryKey: ["todos"],
    queryFn: ({ signal }) =>
      fetch("https://api.example.com/todos", { signal }).then((r) => r.json() as Promise<Todo[]>),
  }));

  return (
    <View class="gap-2 p-4">
      <AddAndPatchTodo />
      {todos.data?.map((todo) => (
        <Text>{todo.title}</Text>
      ))}
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <TodoScreen />
  </QueryClientProvider>
));
```
```rust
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
```

## Invalidating queries

Invalidation marks matching queries stale and refetches observed ones:

- **TSX**: `queryClient.invalidateQueries({ queryKey: ["todos"], exact, type, stale, predicate, refetchType })`.
- **Rust**: `query_client().invalidate("todos")` (shorthand for prefix) or `query_client().invalidate_queries(QueryFilters { ... })`. On a mutation, `MutationOptions::new().invalidates("todos")` invalidates that prefix automatically after `on_success`.

`QueryFilters` supports:
- `query_key` / `queryKey`
- `exact` (`true` for exact match, `false` for prefix match)
- `query_type` / `type` (`All`, `Active`, `Inactive`)
- `stale` (`Some(true)` / `Some(false)`)
- `fetch_status` / `fetchStatus`
- `predicate`

Note on in-flight loads: in TSX (`query-core`), `invalidateQueries` does not cancel a first load that has no data yet. In Rust, `invalidate_queries` temporarily switches the entry to `RequestPolicy::LatestWins` and replaces the in-flight load.

## Direct cache writes

Skip a round trip when the mutation response already contains the updated item:

- **TSX**: `queryClient.setQueryData(key, updater)` (single entry) or `queryClient.setQueriesData(filters, updater)` (multiple entries). Returning `undefined` leaves the entry unchanged.
- **Rust**: `client.set_query_data(key, value)` / `set_data(key, value)` (replaces), `client.update_query_data::<T, E>(key, |opt| Option<T>)` (returns `false` when missing or updater returns `None`), and `client.set_queries_data::<T, E>(filters, updater)`.

Remember that in Rust, cache entries created by `set_data` / `set_query_data` with no observers start their `gc_time` timer immediately and are removed after 5 minutes unless observed. Also, `set_data` skips reconfiguring existing entries, and subsequent configuration preserves existing `persist`, `retry_if`, `retry_delay`, `equal`, and `meta` settings.

## Reading cache entries

- **TSX**: `getQueryData(key)`, `getQueriesData(filters)`, `getQueryState(key)`.
- **Rust**: `get_query_data::<T, E>(key)` / `data::<T, E>(key)` / `data_of::<T>(key)`, `get_queries_data::<T, E>(filters)`, `with_query_data::<T, E, R>(key, |&T| R)` (no `Clone` needed), `get_query_state(key)`.

## Next steps

- [Optimistic updates with rollback](/query/latest/docs/guides/optimistic-updates/)
- [Query keys](/query/latest/docs/guides/query-keys/)
- [Todo app example](/query/latest/docs/examples/basic/)
