---
title: Offline & Persistence
summary: Network mode, persistence and hydration across restarts, and Rust HTTP caching.
---

## Offline & network mode

<!-- sample-pair: examples/docs-tsx/src/guide_offline.tsx | examples/docs-rust/src/guide_offline.rs -->
```tsx
import { effect, network, Text, View } from "nsh";
import { createQuery, onlineManager, useQueryClient } from "nsh-query";

export function OfflineBanner() {
  effect(() => onlineManager.setOnline(network().online));
  const client = useQueryClient();
  const data = createQuery<string[]>(() => ({
    queryKey: ["notes"],
    queryFn: ({ signal }) =>
      fetch("https://api.example.com/notes", { signal }).then((r) => r.json() as Promise<string[]>),
    networkMode: "online",
  }));

  return (
    <View class="gap-2">
      <Text>{data.isPaused ? "Paused while offline" : `${data.data?.length ?? 0} notes`}</Text>
      <Text role="button" onPress={() => onlineManager.setOnline(false)}>
        Go offline
      </Text>
      <Text
        role="button"
        onPress={() => {
          onlineManager.setOnline(true);
          void client.resumePausedMutations();
        }}
      >
        Go online
      </Text>
    </View>
  );
}
```
```rust
use nsh_core::prelude::*;
use nsh_query::{NetworkMode, QueryOptions, online_manager, query_client, use_query_with};

#[component]
pub fn OfflineBanner() -> impl IntoElement {
    let notes = use_query_with::<Vec<String>, String, _, _>(
        "notes",
        QueryOptions::new().network_mode(NetworkMode::Online),
        |_ctx| async { Ok(vec!["Saved note".to_owned()]) },
    );

    view()
        .gap_2()
        .child(text(move || {
            if notes.is_paused() {
                "Paused while offline".to_owned()
            } else {
                format!("{} notes", notes.with(|n| n.map_or(0, Vec::len)))
            }
        }))
        .child(text("Go offline").on_press(|| online_manager().set_online(false)))
        .child(text("Go online").on_press(|| {
            online_manager().set_online(true);
            query_client().resume_paused_mutations();
        }))
}
```

### Online state is manual

In both TSX and Rust, `onlineManager.isOnline()` / `online_manager().is_online()` starts as `true` and stays `true` until your app calls `onlineManager.setOnline(false)` / `online_manager().set_online(false)`. `nsh-query` does **not** automatically subscribe to NSH's network status API.

In TSX, you can wire NSH's reactive `network().online` into `onlineManager` once at your app root:

```text
import { effect, network } from "nsh";
import { onlineManager } from "nsh-query";

effect(() => {
  onlineManager.setOnline(network().online);
});
```

In Rust, updating `online_manager().set_online(...)` remains manual from your app's connectivity listener.

### The three network modes

| Mode | Behavior when offline |
|---|---|
| `online` / `NetworkMode::Online` (default) | Does not start fetching or mutating. Sets `fetchStatus` to `paused` (`isPaused` = `true`) and waits until online. |
| `offlineFirst` / `NetworkMode::OfflineFirst` | Runs the first attempt even offline. If it fails and retries remain, pauses retries until online. |
| `always` / `NetworkMode::Always` | Never pauses; runs initial attempts and retries regardless of online state. |

### Resuming paused mutations

- **TSX**: `queryClient.resumePausedMutations()` returns a `Promise` that resumes paused mutations only when `onlineManager.isOnline()` is `true` (it returns `Promise.resolve()` immediately while offline). Calling `onlineManager.setOnline(true)` triggers `QueryClient`'s online listener to resume paused mutations automatically when mounted.
- **Rust**: `query_client().resume_paused_mutations()` wakes paused mutations even while `online_manager()` still reports offline. Paused **queries** stay paused until `set_online(true)` is called.

### Reconnect refetching

When `onlineManager` transitions from `false` to `true`, observed queries with `refetchOnReconnect` (`true` / `RefetchTrigger::IfStale` by default) or `always` / `RefetchTrigger::Always` automatically refetch.

---

## Persistence & hydration

<!-- sample-pair: examples/docs-tsx/src/guide_persistence.tsx | examples/docs-rust/src/guide_persistence.rs -->
```tsx
import type { JSX } from "nsh";
import {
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

export function PersistedRoot(props: { children?: JSX.Element }) {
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
```
```rust
use std::time::Duration;

use nsh_query::{
    HydrateOptions, PersistOptions, Query, QueryConfig, QueryOptions, persist_to_storage_with,
    query_client, restore_from_storage_with, use_query_config,
};

const CACHE_KEY: &str = "app-query-cache";

pub fn todos_query() -> Query<Vec<String>, String> {
    let config = QueryConfig::<Vec<String>, String>::from(QueryOptions::new()).persist();
    use_query_config("todos", config, |_ctx| async {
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
```

### TSX persistence

- `createStoragePersister({ key, throttleTime, serialize, deserialize, retry })` wraps TanStack's `createAsyncStoragePersister` over NSH's async `Storage`. Default `key` is `"nsh-query-client"`; default `throttleTime` is `1000` ms.
- `PersistQueryClientProvider` restores the cache first, keeps `useIsRestoring()` returning `true` during the restore, and delays observer subscriptions so queries do not fire redundant network requests before hydration finishes.
- Once restore settles, `PersistQueryClientProvider` subscribes to both caches via `persistQueryClientSubscribe` and stops cleanly on unmount.
- To resume paused mutations after an app restart, register each mutation's `mutationFn` via `client.setMutationDefaults(mutationKey, { mutationFn })` before mounting and pass `onSuccess={() => void client.resumePausedMutations()}` to `<PersistQueryClientProvider>`.
- Lower-level helpers from `@tanstack/query-persist-client-core` are re-exported: `persistQueryClient`, `persistQueryClientRestore`, `persistQueryClientSave`, `persistQueryClientSubscribe`, `removeOldestQuery`, and `experimental_createQueryPersister`.
- `HydrationBoundary` applies a `DehydratedState` before its children render and re-applies when `props.state` changes identity.

Set `gcTime` on `QueryClient` to at least `maxAge` (default 24 hours), or queries will be garbage-collected before they are needed.

Handle save errors through `retry` (for example `removeOldestQuery`) when persisting large caches to NSH `Storage` (which enforces a 5 MB limit). Without `retry`, save errors are silently swallowed.

### Rust persistence (`persist` feature)

Enable the optional Cargo feature:

```toml
[dependencies]
nsh-query = { version = "0.5", features = ["persist"] }
```

Key differences from TSX:

- **Opt-in per query**: only queries built with `QueryConfig::persist()` (`T: Serialize + DeserializeOwned`) are included in `dehydrate` / `persist_to_storage`. Note that `set_data` skips reconfiguring existing entries, and subsequent configuration preserves existing `persist`, `retry_if`, `retry_delay`, `equal`, and `meta` settings.
- **Unopened hydrated entries**: a save keeps restored entries that were not opened, persisted entries that were garbage-collected, and the last good data of an entry whose refetch failed. An entry that never loaded is left out. Entries that are no longer in memory as data are dropped once they are older than `max_age`. A collected persisted entry that is opened again shows that data, then refetches if it is stale. `clear`, `remove_queries` and `reset_queries` drop it. TanStack Query differs: it does not save an entry that is collected or in the error state.
- **Synchronous storage**: `persist_to_storage` and `restore_from_storage` call NSH's `Storage::set_item` / `Storage::get_item` synchronously. `persist_to_storage` returns `Result<(), StorageFull>`; `restore_from_storage` returns `bool`.
- **No automatic subscription**: call `persist_to_storage` / `persist_to_storage_with` when you want to save, and `restore_from_storage` / `restore_from_storage_with` before mounting queries.
- **No infinite query persistence**: infinite queries are never persisted by `persist_to_storage`.
- **Mutations are listed, not restored**: `dehydrate_with` includes matching mutations (default: `is_paused`) in `DehydratedState::mutations`, but `hydrate_with` ignores them. Unsent paused writes do **not** survive restarts in Rust.
- **`use_is_restoring()` is always `false`**: because Rust restores are synchronous, there is no restoring window to observe.

### Expiring caches with `maxAge` and `buster`

- `maxAge` / `max_age` (default 24 hours): if `now - savedTimestamp > maxAge`, the stored cache is discarded (in TSX, `removeClient()` runs; in Rust, `restore_from_storage_with` returns `false`).
- `buster` (default `""`): bump this string when response shapes change to discard incompatible saved caches.

---

## HTTP caching (Rust)

This feature is Rust-only. TSX apps rely on `QueryClient` caching and HTTP client headers directly.

### Enable the feature

```toml
[dependencies]
nsh-query = { version = "0.5", features = ["http-cache"] }
```

This adds `gpui-query-http` (`0.1`) and re-exports `HttpBackend` and `HttpCache` from the crate root.

### Implement `HttpBackend` and use `HttpCache`

<!-- sample: examples/docs-rust/src/guide_http_cache.rs -->
```rust
use std::fmt;
use std::rc::Rc;

use bytes::Bytes;
use gpui_query_http::{BackendResponse, Conditionals};
use nsh_core::prelude::*;
use nsh_query::{HttpBackend, HttpCache, QueryOptions, use_query_with};

struct FakeBackend;

#[derive(Debug)]
struct FakeError;

impl fmt::Display for FakeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("backend failed")
    }
}

impl std::error::Error for FakeError {}

impl HttpBackend for FakeBackend {
    type Error = FakeError;

    async fn fetch(
        &self,
        _url: &str,
        _conditionals: Conditionals,
    ) -> Result<BackendResponse, FakeError> {
        Ok(BackendResponse {
            status: 200,
            headers: Default::default(),
            body: Bytes::from_static(b"cached response"),
        })
    }
}

#[component]
pub fn HttpCachedText() -> impl IntoElement {
    let cache = Rc::new(HttpCache::new(FakeBackend));
    let body =
        use_query_with::<String, String, _, _>("http-body", QueryOptions::new(), move |_| {
            let cache = cache.clone();
            async move {
                let (bytes, _policy, _meta) = cache
                    .fetch("https://example.test/data")
                    .await
                    .map_err(|err| err.to_string())?;
                Ok(String::from_utf8_lossy(&bytes).into_owned())
            }
        });

    text(move || body.data().unwrap_or_default())
}
```

### Notes

- `HttpCache::fetch(url)` returns `Result<(Bytes, CachePolicy, ...), E>` (see `tests/http_cache.rs`).
- `nsh-query` does not bundle an HTTP transport client; implement `HttpBackend` for your app's HTTP client or a fake backend in tests.
- You can pass the returned `CachePolicy` into `Fetched::with_policy(value, policy)` with `use_query_with_policy` or `QueryClient::fetch_query_with_policy` to let server cache headers drive query freshness.
- Note: `gpui-query-http` types such as `Conditionals` and `BackendResponse` are not re-exported by `nsh-query`; add `bytes = "1"` and `gpui-query-http = "0.1"` directly when implementing `HttpBackend`.
