---
title: Query Keys
summary: Structure serializable keys for caching, deduplication, and prefix invalidation.
---

<!-- sample-pair: examples/docs-tsx/src/guide_query_keys.tsx | examples/docs-rust/src/guide_query_keys.rs -->
```tsx
import { mount, Text } from "nsh";
import {
  createQuery,
  QueryClient,
  QueryClientProvider,
  queryOptions,
  useQueryClient,
} from "nsh-query";

const client = new QueryClient();

export const todoListOptions = (filter: "all" | "open") =>
  queryOptions({
    queryKey: ["todos", { filter }] as const,
    queryFn: ({ signal }) =>
      fetch(`https://api.example.com/todos?filter=${filter}`, { signal }).then((r) =>
        r.json() as Promise<string[]>,
      ),
    staleTime: 30_000,
  });

function OpenTodoCount() {
  const client = useQueryClient();
  const todos = createQuery(() => todoListOptions("open"));

  return (
    <Text role="button" onPress={() => client.invalidateQueries({ queryKey: ["todos"] })}>
      {`${todos.data?.length ?? 0} open`}
    </Text>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <OpenTodoCount />
  </QueryClientProvider>
));
```
```rust
use std::cell::Cell;
use std::rc::Rc;

use nsh_core::prelude::*;
use nsh_query::{QueryKey, QueryOptions, query_client, use_query_with};

pub fn todo_key(filter: &str) -> QueryKey {
    QueryKey::from(["todos", filter])
}

#[component]
pub fn OpenTodoCount() -> impl IntoElement {
    let client = query_client();
    let fetches = Rc::new(Cell::new(0_usize));
    let todos = use_query_with::<Vec<String>, String, _, _>(
        todo_key("open"),
        QueryOptions::new(),
        move |_ctx| {
            fetches.set(fetches.get() + 1);
            let count = fetches.get();
            async move { Ok((1..=count).map(|n| format!("Todo {n}")).collect()) }
        },
    );

    text(move || format!("{} open", todos.with(|list| list.map_or(0, Vec::len))))
        .on_press(move || client.invalidate("todos"))
}
```

## How keys match

- **TSX**: keys are readonly arrays of JSON-serializable values (strings, numbers, plain objects). `query-core` hashes them with `hashKey`, sorting object keys so `{ a: 1, b: 2 }` and `{ b: 2, a: 1 }` produce the same entry.
- **Rust**: keys are `QueryKey` values (string parts, implementing `From` for `&str`, `[&str; N]`, `String`, `Vec<&str>`, and `Vec<String>`, or constructed via `QueryKey::new(...)`). Entries are keyed by `(TypeId::of::<(T, E)>(), QueryKey)` inside the client, so two queries with the same key and different `(T, E)` types are separate entries.

## Prefix matching vs exact matching

By default, `invalidateQueries` / `invalidate_queries`, `refetchQueries` / `refetch_queries`, `cancelQueries` / `cancel_queries`, and `removeQueries` / `remove_queries` match by prefix:

- Prefix `["todos"]` matches `["todos"]`, `["todos", "open"]`, and `["todos", { filter: "open" }]`.
- Set `exact: true` in `QueryFilters` (TSX or Rust) to match only the exact key.

## Hashing keys

- **TSX**: `hashKey(queryKey)` returns the canonical JSON hash string used by `QueryCache`. You can pass a custom `queryKeyHashFn` per query or client default.
- **Rust**: `hash_key(&key)` returns a JSON array string such as `["a","b"]` for logs or external storage. Rust cache lookups compare `QueryKey` by value (`Eq`), so there is no `queryKeyHashFn`.

## Reactive keys

When a key depends on a signal or prop:

- **TSX**: wrap options in an accessor `() => ({ queryKey: ["users", id()], ... })`.
- **Rust**: use `use_query_by` or `use_query_by_config` with a closure `move || QueryKey::new(["users".to_owned(), id.get()])`.

## Reuse options with `queryOptions` (TSX)

In TSX, `queryOptions` returns its argument unchanged while preserving TypeScript data and error tags across `useQuery`, `prefetchQuery`, `getQueryData`, and `setQueryData`.

## Next steps

- [Query functions, errors, and cancellation](/query/latest/docs/guides/query-functions/)
- [Invalidation and updating the cache](/query/latest/docs/guides/invalidation-and-updates/)
- [Dependent, conditional, and parallel queries](/query/latest/docs/guides/dependent-and-parallel/)
