---
title: Persistence and Hydration
summary: Persist the query cache to NSH Storage, restore it on cold start, and hydrate snapshots.
---

<!-- sample-pair: examples/docs-tsx/src/guide_persistence.tsx | examples/docs-rust/src/guide_persistence.rs -->
```tsx
import { type JSX, mount, Text, View } from "nsh";
import {
  createQuery,
  createStoragePersister,
  PersistQueryClientProvider,
  QueryClient,
} from "nsh-query";

const client = new QueryClient({
  defaultOptions: {
    queries: {
      gcTime: 1000 * 60 * 60 * 24,
    },
  },
});

const persister = createStoragePersister({
  key: "app-query-cache",
  throttleTime: 1000,
});

function PersistedRoot(props: { children?: JSX.Element }) {
  return (
    <PersistQueryClientProvider
      client={client}
      persistOptions={{
        persister,
        maxAge: 1000 * 60 * 60 * 24,
        buster: "v1",
      }}
    >
      {props.children}
    </PersistQueryClientProvider>
  );
}

function CachedTodos() {
  const todos = createQuery<string[]>(() => ({
    queryKey: ["todos"],
    queryFn: ({ signal }) =>
      fetch("https://api.example.com/todos", { signal }).then((r) => r.json() as Promise<string[]>),
    staleTime: 60_000,
  }));

  return (
    <View class="gap-2 p-4">
      {todos.data?.map((title) => (
        <Text>{title}</Text>
      ))}
    </View>
  );
}

mount(() => (
  <PersistedRoot>
    <CachedTodos />
  </PersistedRoot>
));
```
```rust
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{
    HydrateOptions, PersistOptions, Query, QueryConfig, QueryOptions, persist_to_storage_with,
    query_client, restore_from_storage_with, use_query_config,
};

const CACHE_KEY: &str = "app-query-cache";

pub fn todos_query() -> Query<Vec<String>, String> {
    let config = QueryConfig::<Vec<String>, String>::from(QueryOptions::new()).persist();
    use_query_config("todos", config, |_ctx| async {
        timer(Duration::from_secs(1)).await;
        Ok(vec!["Write docs".to_owned()])
    })
}

pub fn restore_cache() -> bool {
    restore_from_storage_with(
        &query_client(),
        CACHE_KEY,
        &PersistOptions::new()
            .max_age(Duration::from_secs(24 * 60 * 60))
            .buster("v1"),
        &HydrateOptions::new(),
    )
}

pub fn save_cache() -> bool {
    persist_to_storage_with(
        &query_client(),
        CACHE_KEY,
        &PersistOptions::new().buster("v1"),
    )
    .is_ok()
}

#[component]
pub fn CachedTodos() -> impl IntoElement {
    restore_cache();
    let todos = todos_query();

    effect(move || {
        if todos.data().is_some() {
            save_cache();
        }
    });

    text(move || {
        todos.with(|list| list.map_or_else(|| "Loading...".to_owned(), |items| items.join(", ")))
    })
}
```

## TSX persistence

- `createStoragePersister({ key, throttleTime, serialize, deserialize, retry })` wraps TanStack's `createAsyncStoragePersister` over NSH's async `Storage`. Default `key` is `"nsh-query-client"`; default `throttleTime` is `1000` ms.
- `PersistQueryClientProvider` restores the cache first, keeps `useIsRestoring()` returning `true` during the restore, and delays observer subscriptions so queries do not fire redundant network requests before hydration finishes.
- Once restore settles, `PersistQueryClientProvider` subscribes to both caches via `persistQueryClientSubscribe` and stops cleanly on unmount.
- To resume paused mutations after an app restart, register each mutation's `mutationFn` via `client.setMutationDefaults(mutationKey, { mutationFn })` before mounting and pass `onSuccess={() => void client.resumePausedMutations()}` to `<PersistQueryClientProvider>`.
- Lower-level helpers from `@tanstack/query-persist-client-core` are re-exported: `persistQueryClient`, `persistQueryClientRestore`, `persistQueryClientSave`, `persistQueryClientSubscribe`, `removeOldestQuery`, and `experimental_createQueryPersister`.
- `HydrationBoundary` applies a `DehydratedState` before its children render and re-applies when `props.state` changes identity.

Set `gcTime` on `QueryClient` to at least `maxAge` (default 24 hours), or queries will be garbage-collected before they are needed.

Handle save errors through `retry` (for example `removeOldestQuery`) when persisting large caches to NSH `Storage` (which enforces a 5 MB limit). Without `retry`, save errors are silently swallowed.

## Rust persistence (`persist` feature)

Enable the optional Cargo feature:

```toml
[dependencies]
nsh-query = { version = "0.5", features = ["persist"] }
```

Key differences from TSX:

- **Opt-in per query**: only queries built with `QueryConfig::persist()` (`T: Serialize + DeserializeOwned`) are included in `dehydrate` / `persist_to_storage`. Note that `set_data` skips reconfiguring existing entries, and subsequent configuration preserves existing `persist`, `retry_if`, `retry_delay`, `equal`, and `meta` settings.
- **Unopened hydrated entries**: Rust persistence preserves hydrated entries that have not been opened yet, but omits entries that were garbage-collected or ended in `Error` on the next save.
- **Synchronous storage**: `persist_to_storage` and `restore_from_storage` call NSH's `Storage::set_item` / `Storage::get_item` synchronously. `persist_to_storage` returns `Result<(), StorageFull>`; `restore_from_storage` returns `bool`.
- **No automatic subscription**: call `persist_to_storage` / `persist_to_storage_with` when you want to save, and `restore_from_storage` / `restore_from_storage_with` before mounting queries.
- **No infinite query persistence**: infinite queries are never persisted by `persist_to_storage`.
- **Mutations are listed, not restored**: `dehydrate_with` includes matching mutations (default: `is_paused`) in `DehydratedState::mutations`, but `hydrate_with` ignores them. Unsent paused writes do **not** survive restarts in Rust. To keep them, save them yourself, as the [offline notes example](/query/latest/docs/examples/offline-notes/) does.
- **`use_is_restoring()` is always `false`**: because Rust restores are synchronous, there is no restoring window to observe.

## Expiring caches with `maxAge` and `buster`

- `maxAge` / `max_age` (default 24 hours): if `now - savedTimestamp > maxAge`, the stored cache is discarded (in TSX, `removeClient()` runs; in Rust, `restore_from_storage_with` returns `false`).
- `buster` (default `""`): bump this string when response shapes change to discard incompatible saved caches.

## Next steps

- [Offline-first notes example](/query/latest/docs/examples/offline-notes/)
- [Offline and network mode](/query/latest/docs/guides/offline-and-network-mode/)
- [Rust API: Managers, Persist & Diagnostics](/query/latest/docs/api/rust/managers-persist-and-diagnostics/)
- [TSX API: `@tanstack/query-persist-client-core`](/query/latest/docs/api/tsx/tanstack-persistence/)
