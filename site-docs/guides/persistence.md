---
title: Handle offline mode and persistence
summary: Pause requests when offline, persist cached queries to storage, and clear saved data on sign-out.
kind: guide
---

## Track device connectivity and pause offline requests

Wire NSH's reactive network state into the online manager so offline reads and writes pause instead of failing. In this standalone sample, `OfflineBanner` registers the `network().online` effect itself; in your app, place that effect once at the app root so it runs for the whole app lifetime.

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
      fetch("https://api.example.com/notes", { signal }).then((r) => {
        if (!r.ok) throw new Error(`HTTP ${r.status}`);
        return r.json() as Promise<string[]>;
      }),
    networkMode: "online",
  }));

  return (
    <View class="gap-2">
      <Text>{data.isPaused ? "Paused while offline" : `${data.data?.length ?? 0} notes`}</Text>
      <Text
        role="button"
        onPress={() => {
          onlineManager.setOnline(false);
          void data.refetch();
        }}
      >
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
    effect(|| {
        let online = network().online();
        untracked(|| online_manager().set_online(online));
    });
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
        .child(text("Go offline").on_press(move || {
            online_manager().set_online(false);
            notes.refetch();
        }))
        .child(text("Go online").on_press(|| {
            online_manager().set_online(true);
            query_client().resume_paused_mutations();
        }))
}
```

When online, the screen shows the note count. Pressing **Go offline** marks the online manager offline; any online-mode fetch or refetch started while offline pauses and displays `Paused while offline` (an already-settled query stays showing its data until a new fetch runs). Pressing **Go online** restores connectivity, refetches stale observed queries, and resumes paused writes.

The online manager starts as `true`, and `nsh-query` does not subscribe to the network automatically. In production apps, move the `network().online` effect out of individual screens and wire it once at your app root. `network().online` is `false` only when the platform reports no route; where no monitor exists, it stays `true`.

Choose how requests behave offline with a network mode:

| Mode | Behavior when offline |
|---|---|
| Online (default) | Does not start fetching or mutating. Marks the request paused until connectivity returns. |
| Offline-first | Runs the first attempt offline. If it fails with retries left, pauses retries until online. |
| Always | Never pauses. Runs initial attempts and retries regardless of connectivity. |

:::tsx
Set `networkMode: "online" | "offlineFirst" | "always"`. Calling `onlineManager.setOnline(true)` triggers `QueryClient`'s listener to resume paused mutations automatically while mounted. `client.resumePausedMutations()` returns a resolved promise immediately while still offline.
:::

:::rust
Set `QueryOptions::new().network_mode(NetworkMode::Online | OfflineFirst | Always)`. Calling `query_client().resume_paused_mutations()` wakes paused mutations even if `online_manager()` still reports offline; paused queries wait for `set_online(true)`.
:::

## Save and restore the cache across restarts

Persist query results with data to NSH storage so screens show cached data immediately after an app restart.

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

Saved queries render on launch without waiting for the network. On restore, the snapshot age check inspects the whole saved snapshot timestamp, not individual entries, and drops the entire snapshot if it is too old or saved under a different cache buster. Bump the buster string whenever response shapes change, and keep in-memory retention at least as long as the maximum age so entries stay available.

:::tsx
Wrap your app root with `PersistedRoot` in place of `QueryClientProvider`. Export `client` and `persister` from that file if you need them for sign-out cleanup. Keep `gcTime` at least as long as `maxAge`.

`createStoragePersister` writes asynchronously to NSH `Storage` with default key `"nsh-query-client"` and default `throttleTime` of `1000` ms. `PersistQueryClientProvider` restores first, keeps `useIsRestoring()` returning `true` during restore, and delays observer subscriptions to prevent duplicate fetches. The sample omits a `retry` handler; pass one such as `removeOldestQuery` in production because NSH `Storage` enforces a 5 MB limit, and without `retry`, save errors are dropped silently. To resume paused mutations after a restart, register `client.setMutationDefaults(mutationKey, { mutationFn })` before mounting and call `client.resumePausedMutations()` in `onSuccess`. Exported names are listed in the [TSX API reference](/query/latest/docs/api/tsx/).
:::

:::rust
Persistence is manual: call `restore_cache()` before building persisted queries and call `save_cache()` on your own trigger (such as lifecycle pause or a cache subscription). Keep `gc_time` at least as long as `max_age`; the sample above leaves `gc_time` at its 5-minute default.

Enable the optional `persist` Cargo feature, and add `serde` with `derive` if you persist custom structs:

```toml
[dependencies]
nsh-query = { version = "0.5", features = ["persist"] }
serde = { version = "1", features = ["derive"] }
```

Only queries built with `QueryConfig::persist()` (`T: Serialize + DeserializeOwned`) are saved. `persist_to_storage` and `restore_from_storage` call NSH `Storage` synchronously with no automatic subscription, so call restore before building persisted queries and call save on your own trigger. Restored data is dropped if a query entry for that key is created first without `.persist()`. Infinite queries are never persisted, and `use_is_restoring()` always returns `false`. A save keeps live entries with data regardless of age, plus unopened restored entries, garbage-collected persisted entries, and the last good data after a failed refetch until they pass `max_age`; `clear`, `remove_queries`, and `reset_queries` drop them. See the [Rust API reference](/query/latest/docs/api/rust/).

> [!WARNING]
> Unsent paused mutations do **not** survive app restarts in Rust. `dehydrate_with` lists matching mutations, but `hydrate_with` ignores them.
:::

## Clear caches on sign-out

Cancel running requests, clear the in-memory cache, and delete your persisted storage entry when a user signs out. Cancelling first stops late responses from repopulating the cache after sign-out, and deleting the saved key prevents the next user from seeing stale data on restart.

:::tsx
Call `void client.cancelQueries()`, `client.clear()`, and remove the persisted entry with `await persister.removeClient()` using the `client` and `persister` exported from the setup file above (or call `Storage.removeItem("app-query-cache")` directly).
:::

:::rust
Call `client.cancel_queries(QueryFilters::default())`, `client.clear()`, and remove your saved cache key from NSH `Storage`. `client.clear()` does not clear `HttpCache`, which keeps cached HTTP response bodies in memory keyed only by URL.
:::

## Next steps

- [Retries and errors](/query/latest/docs/guides/errors/) — configure retry backoff and error boundaries.
- [HTTP caching in Rust](/query/latest/docs/guides/http-caching/) — honor server cache headers with `HttpCache`.
- [Troubleshooting](/query/latest/docs/guides/troubleshooting/) — fix paused queries and missing persisted entries.
