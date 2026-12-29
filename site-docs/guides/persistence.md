---
title: Handle offline mode and persistence
summary: Pause requests when offline, persist cached queries to storage, and clear saved data on sign-out.
kind: guide
---

Pause requests while the device is offline, save cached query data across restarts, and wipe it on sign-out.

## Track device connectivity and pause offline requests

Wire NSH's reactive network state into the online manager so offline reads and writes pause instead of failing. In this standalone sample, `OfflineBanner` registers the effect itself; in a real app, register it once at your app root.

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
use nsh_core::platform::HttpRequest;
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
        |_ctx| async {
            let res = fetch(HttpRequest::new("GET", "https://api.example.com/notes")).await?;
            if !(200..300).contains(&res.status()) {
                return Err(format!("HTTP {}", res.status()));
            }
            serde_json::from_slice::<Vec<String>>(&res.body).map_err(|err| err.to_string())
        },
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

When online, the screen shows the note count. Pressing **Go offline** marks the manager offline and pauses any new online-mode fetch, showing `Paused while offline`. A query that already finished (with data or an error) keeps showing its result until a new fetch starts. Pressing **Go online** restores connectivity, refetches stale active queries, and resumes paused writes. This sample omits an error branch and shows `0 notes` until data loads.

The online manager starts as `true`. `network().online` is `false` only when the platform reports no network connection.

| Mode | Behavior when offline |
|---|---|
| Online (default) | Does not start fetching or mutating. Marks the request paused until online. |
| Offline-first | Runs the first attempt offline. Pauses remaining retries until online. |
| Always | Never pauses. Runs initial attempts and retries regardless of connectivity. |

:::tsx
- Set `networkMode: "online" | "offlineFirst" | "always"`.
- Calling `onlineManager.setOnline(true)` automatically resumes paused mutations while mounted.
- `client.resumePausedMutations()` resolves immediately while still offline.

See the [TSX API](/query/latest/docs/api/tsx/) for full signatures.
:::

:::rust
- Set `QueryOptions::new().network_mode(NetworkMode::Online | OfflineFirst | Always)`.
- `query_client().resume_paused_mutations()` wakes paused mutations even while offline.
- Paused queries wait for `online_manager().set_online(true)`.

See the [Rust API](/query/latest/docs/api/rust/) for full signatures.
:::

## Save and restore the cache across restarts

Save query data to NSH storage so screens render cached data immediately after a restart. Put `PersistedRoot` in `src/App.tsx` or `restore_cache` and `save_cache` in `src/data/cache.rs`.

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

use nsh_core::platform::HttpRequest;
use nsh_core::prelude::fetch;
use nsh_query::{
    HydrateOptions, PersistOptions, Query, QueryConfig, QueryOptions, persist_to_storage_with,
    query_client, restore_from_storage_with, use_query_config,
};

const CACHE_KEY: &str = "app-query-cache";
const ONE_DAY: Duration = Duration::from_secs(24 * 60 * 60);

pub fn todos_query() -> Query<Vec<String>, String> {
    let config =
        QueryConfig::<Vec<String>, String>::from(QueryOptions::new().gc_time(ONE_DAY)).persist();
    use_query_config("todos", config, |_ctx| async {
        let res = fetch(HttpRequest::new("GET", "https://api.example.com/todos")).await?;
        if !(200..300).contains(&res.status()) {
            return Err(format!("HTTP {}", res.status()));
        }
        serde_json::from_slice::<Vec<String>>(&res.body).map_err(|err| err.to_string())
    })
}

pub fn restore_cache() -> bool {
    restore_from_storage_with(
        &query_client(),
        CACHE_KEY,
        &PersistOptions::new().max_age(ONE_DAY).buster("v1"),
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

Saved queries render on launch without waiting for the network. On restore, the age check inspects the snapshot timestamp and drops the whole snapshot if it is too old or saved with a different `buster` (a version string you change when response shapes change). Keep in-memory retention at least as long as the maximum age.

:::tsx
Wrap your app root with `PersistedRoot` instead of `QueryClientProvider`. Keep `gcTime` at least as long as `maxAge`, and pass a `retry` handler such as `removeOldestQuery` so save errors past NSH `Storage`'s 5 MB limit are not dropped silently.

See the [TSX API](/query/latest/docs/api/tsx/) for `createStoragePersister`, `useIsRestoring()`, and resuming paused mutations.
:::

:::rust
Persistence is manual. Call `restore_cache()` at startup before building persisted queries, and call `save_cache()` on lifecycle pause or a cache subscription.

Enable the `persist` Cargo feature and `serde` with `derive`:

```toml
[dependencies]
nsh-query = { version = "0.5", features = ["persist"] }
serde = { version = "1", features = ["derive"] }
```

- Mark each query to save with `QueryConfig::persist()` (`T: Serialize + DeserializeOwned`). Restored data is dropped if a query for that key is created first without `.persist()`.
- Infinite queries are never saved, and `use_is_restoring()` always returns `false` in Rust.

See the [Rust API](/query/latest/docs/api/rust/) for `persist_to_storage`, `restore_from_storage`, and snapshot options.

> [!WARNING]
> Unsent paused mutations do **not** survive app restarts in Rust. Saving lists matching mutations, but restoring ignores them.
:::

## Clear caches on sign-out

Cancel running requests first so late responses cannot refill the cache. Then clear the in-memory cache and delete the saved storage key so the next user sees no stale data.

:::tsx
Call `void client.cancelQueries()`, `client.clear()`, and `await persister.removeClient()` (or `Storage.removeItem("app-query-cache")`).
:::

:::rust
Call `client.cancel_queries(QueryFilters::default())`, `client.clear()`, and delete your saved cache key from NSH `Storage`. `client.clear()` does not clear `HttpCache` (see [Cache HTTP responses in Rust](/query/latest/docs/guides/http-caching/)), which keeps response bodies in memory keyed only by URL.
:::

## Next steps

- [Retry failed requests](/query/latest/docs/guides/errors/)
- [Cache HTTP responses in Rust](/query/latest/docs/guides/http-caching/)
- [Troubleshooting](/query/latest/docs/guides/troubleshooting/)
