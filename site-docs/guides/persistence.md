---
title: Handle offline mode and persistence
summary: Pause requests while the device is offline, show saved data after a restart, and delete it on sign-out.
kind: guide
---

Keep your app useful without a network, and keep its data after a restart.

## Pause requests while offline

The library does not watch the network by itself. Pass it NSH's network status once, near the top of your app. After that, requests wait while the device is offline and continue when it is back.

Put `OfflineBanner` in `src/offline_banner.tsx` or `src/offline_banner.rs`. The `effect` at the top is the part you need. The two buttons only let you try it.

<!-- sample-pair: examples/docs-tsx/src/guide_offline.tsx | examples/docs-rust/src/guide_offline.rs -->
```tsx
import { effect, network, Text, View } from "nsh";
import { createQuery, onlineManager } from "nsh-query";

export function OfflineBanner() {
  effect(() => onlineManager.setOnline(network().online));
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
      <Text role="button" onPress={() => onlineManager.setOnline(true)}>
        Go online
      </Text>
    </View>
  );
}
```

```rust
use nsh_core::prelude::*;
use nsh_query::{NetworkMode, QueryOptions, online_manager, use_query_with};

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
            let res = fetch("https://api.example.com/notes").await?;
            if !res.ok() {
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
        .child(text("Go online").on_press(|| online_manager().set_online(true)))
}
```

The screen shows the number of notes. **Go offline** starts a request that has to wait, so the screen shows `Paused while offline`. **Go online** lets it continue. Changes that were waiting are sent too. This sample does not show errors.

Each query and mutation has a network mode:

| Mode | What happens while offline |
|---|---|
| Online (default) | The request waits until the device is online. |
| Offline first | The first try runs. Retries wait until the device is online. |
| Always | The request and its retries run as usual. Use it for local data. |

:::tsx
Set `networkMode` to `"online"`, `"offlineFirst"`, or `"always"`.
:::

:::rust
Pass `NetworkMode::Online`, `NetworkMode::OfflineFirst`, or `NetworkMode::Always` to `network_mode`.
:::

> [!WARNING]
> On Linux, NSH `0.11.1` does not report the network status, so the app always counts as online. Requests then fail instead of waiting.

:::tsx
If your Linux app can detect the network another way, pass that result to `onlineManager.setOnline(...)` instead of `network().online`.
:::

:::rust
If your Linux app can detect the network another way, pass that result to `online_manager().set_online(...)` instead of `network().online()`.
:::

## Show saved data after a restart

You can save query results on the device. After a restart, the app shows them at once, even without a network.

:::tsx
Put this in `src/cache.tsx`. Then use `PersistedRoot` in `App.tsx` instead of `QueryClientProvider`:

<!-- sample: examples/docs-tsx/src/cache.tsx -->
```tsx
import type { JSX } from "nsh";
import { createStoragePersister, PersistQueryClientProvider, QueryClient } from "nsh-query";

const ONE_DAY = 1000 * 60 * 60 * 24;

export const client = new QueryClient({
  defaultOptions: { queries: { gcTime: ONE_DAY } },
});

export const persister = createStoragePersister({ key: "app-query-cache" });

export function PersistedRoot(props: { children?: JSX.Element }) {
  return (
    <PersistQueryClientProvider
      client={client}
      persistOptions={{ persister, maxAge: ONE_DAY, buster: "v1" }}
      onSuccess={() => client.resumePausedMutations()}
    >
      {props.children}
    </PersistQueryClientProvider>
  );
}
```

This saves every successful query and loads the results again when the app starts. Screens inside `PersistedRoot` need no changes.

Keep `gcTime` at least as long as `maxAge`. Otherwise, saved data is removed from memory before you use it.

Changes that waited for the network are saved too, but not the function that sends them. Register that function under a **mutation key**, so the app can find it after a restart.

Put this in `src/add_note.tsx`, and use `AddNote` on a screen inside `PersistedRoot`:

<!-- sample: examples/docs-tsx/src/add_note.tsx -->
```tsx
import { Text, View } from "nsh";
import { createMutation } from "nsh-query";
import { client } from "./cache";

client.setMutationDefaults(["add-note"], {
  mutationFn: async (title: string) => {
    const res = await fetch("https://api.example.com/notes", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ title }),
    });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
  },
});

export function AddNote() {
  const add = createMutation<void, Error, string>(() => ({ mutationKey: ["add-note"] }));

  return (
    <View class="gap-2">
      <Text role="button" onPress={() => add.mutate("Buy milk")}>
        Add note
      </Text>
      <Text>
        {add.isPaused
          ? "Waiting for the network..."
          : add.isError
            ? add.error.message
            : add.isSuccess
              ? "Saved"
              : ""}
      </Text>
    </View>
  );
}
```

This needs the network `effect` from the first section. Put that effect in a component that is always on screen.

While the device is offline, the screen shows `Waiting for the network...`. If the app closes before the note is sent, it is sent after the next start. The `onSuccess` in `PersistedRoot` does that.

The component needs only the key, not its own `mutationFn`. Import this file from `App.tsx`, so the function is registered before the saved data loads.
:::

:::rust
Turn on the `persist` feature in `Cargo.toml`:

```toml
[dependencies]
nsh-core = "0.11.1"
nsh-query = { version = "0.5", features = ["persist"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

Put this in `src/cache.rs`. Only queries with `.persist()` are saved, and their data type must implement `Serialize` and `Deserialize`:

<!-- sample: examples/docs-rust/src/cache.rs -->
```rust
use std::time::Duration;

use nsh_core::prelude::fetch;
use nsh_query::{
    HydrateOptions, PersistOptions, Query, QueryConfig, QueryOptions, persist_to_storage_with,
    query_client, restore_from_storage_with, use_query_config,
};

pub const CACHE_KEY: &str = "app-query-cache";
const ONE_DAY: Duration = Duration::from_secs(24 * 60 * 60);

fn persist_options() -> PersistOptions {
    PersistOptions::new().max_age(ONE_DAY).buster("v1")
}

pub fn restore_cache() {
    let defaults = HydrateOptions::new();
    restore_from_storage_with(&query_client(), CACHE_KEY, &persist_options(), &defaults);
}

pub fn save_cache() {
    if let Err(err) = persist_to_storage_with(&query_client(), CACHE_KEY, &persist_options()) {
        eprintln!("The cache was not saved: {err}");
    }
}

pub fn use_saved_todos() -> Query<Vec<String>, String> {
    let options = QueryOptions::new().gc_time(ONE_DAY);
    let config = QueryConfig::<Vec<String>, String>::from(options).persist();
    use_query_config("saved-todos", config, |_ctx| async {
        let res = fetch("https://api.example.com/todos").await?;
        if !res.ok() {
            return Err(format!("HTTP {}", res.status()));
        }
        serde_json::from_slice(&res.body).map_err(|err| err.to_string())
    })
}
```

Data that no screen uses leaves memory after `gc_time`. The next save still includes it, until the data is older than `max_age`.

You decide when to load and save. Do both in your root component, for example in `src/cached_app.rs`:

<!-- sample: examples/docs-rust/src/cached_app.rs -->
```rust
use nsh_core::platform::Lifecycle;
use nsh_core::prelude::*;
use nsh_query::{QueryCacheCallbacks, QueryClientConfig, query_client};

use crate::cache::{restore_cache, save_cache, use_saved_todos};

#[component]
pub fn CachedApp() -> impl IntoElement {
    restore_cache();
    let callbacks = QueryCacheCallbacks::new().on_success(|_query| save_cache());
    query_client().set_config(QueryClientConfig::new().query_cache(callbacks));
    effect(|| {
        if lifecycle() == Lifecycle::Background {
            untracked(save_cache);
        }
    });

    let todos = use_saved_todos();
    text(move || match todos.data() {
        Some(list) => list.join(", "),
        None => todos.error().unwrap_or_else(|| "Loading...".to_owned()),
    })
}
```

It loads the saved data before it creates the first query. It saves after each successful load, and again when the app moves to the background. The second save keeps changes you wrote into the cache yourself. The system can stop a background app within seconds, so do not rely on that save alone.

In `src/main.rs`, add `mod cache;` and `mod cached_app;`, and pass `cached_app::cached_app` to `content`.

The Rust version does not save infinite queries or changes that waited for the network. Those changes are lost when the app closes.
:::

Saved data is ignored if it is older than the maximum age. It is also ignored if `buster` has changed. Change that text when the shape of your data changes, so a new version of the app does not read old data.

NSH storage holds up to 5 MB. If the cache grows larger, the save fails and the last saved copy stays.

## Delete saved data on sign-out

The next user must not see the last user's data. Stop running requests, empty the cache, and delete the saved copy, in that order.

Put this in `src/sign_out.tsx` or `src/sign_out.rs`:

<!-- sample-pair: examples/docs-tsx/src/sign_out.tsx | examples/docs-rust/src/sign_out.rs -->
```tsx
import { client, persister } from "./cache";

export async function signOut(): Promise<void> {
  await client.cancelQueries();
  client.clear();
  await persister.removeClient();
}
```

```rust
use nsh_core::storage::Storage;
use nsh_query::{QueryFilters, query_client};

use crate::cache::CACHE_KEY;

pub fn sign_out() {
    let client = query_client();
    client.cancel_queries(QueryFilters::default());
    client.clear();
    Storage::remove_item(CACHE_KEY);
}
```

Then leave the signed-in screens. A screen that stays open keeps showing its last data, because emptying the cache does not redraw it.

:::rust
If you use `HttpCache`, it keeps its own copies of responses in memory. Empty it too, as shown in [Cache HTTP responses in Rust](/query/latest/docs/guides/http-caching/).
:::

See the [TSX API](/query/latest/docs/api/tsx/) and [Rust API](/query/latest/docs/api/rust/) for every storage option.

## Next steps

- [Keep data fresh](/query/latest/docs/guides/keep-data-fresh/)
- [Retry failed requests](/query/latest/docs/guides/errors/)
- [Cache HTTP responses in Rust](/query/latest/docs/guides/http-caching/)
- [Troubleshooting](/query/latest/docs/guides/troubleshooting/)
