---
title: Persistence & Offline
summary: Save the query cache, restore it on cold start, and report focus and online state.
---

## Persisting the Cache

In TSX, wrap your root screen in `PersistQueryClientProvider` with `createStoragePersister`. It saves to NSH's `Storage`, and queries wait for the restore before they fetch.

In Rust, enable the `persist` Cargo feature. Only queries marked with `QueryConfig::persist()` are saved. Call the save and restore functions yourself.

```tsx
import type { JSX } from "nsh";
import {
  PersistQueryClientProvider,
  QueryClient,
  createStoragePersister,
} from "nsh-query";

const client = new QueryClient({
  defaultOptions: { queries: { gcTime: 1000 * 60 * 60 * 24 } },
});

const persister = createStoragePersister();

export function Root(props: { children?: JSX.Element }) {
  return (
    <PersistQueryClientProvider client={client} persistOptions={{ persister }}>
      {props.children}
    </PersistQueryClientProvider>
  );
}
```

```rust
use nsh_query::{
    Query, QueryConfig, QueryOptions, persist_to_storage, query_client,
    restore_from_storage, use_query_config,
};

const CACHE_KEY: &str = "app-query-cache";

pub fn todos_query() -> Query<Vec<String>, String> {
    let config = QueryConfig::<Vec<String>, String>::from(QueryOptions::new()).persist();
    use_query_config("todos", config, |_| async { Ok(vec!["Write docs".to_owned()]) })
}

pub fn restore_cache() -> bool {
    restore_from_storage(&query_client(), CACHE_KEY)
}

pub fn save_cache() -> bool {
    persist_to_storage(&query_client(), CACHE_KEY).is_ok()
}
```

## Focus & Online State

Focus follows the app's visibility. Online stays `true` until your app says otherwise, so report network changes yourself.

```tsx
import { onlineManager } from "nsh-query";

export function setNetwork(online: boolean) {
  onlineManager.setOnline(online);
}
```

```rust
use nsh_query::online_manager;

pub fn set_network(online: bool) {
    online_manager().set_online(online);
}
```
