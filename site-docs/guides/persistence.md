---
title: Persistence & Offline
summary: Dehydrate query caches to disk, restore on cold start, and coordinate focus and online managers.
---

## Rust Persistence (`persist` Feature)

Enable the `persist` Cargo feature to dehydrate and restore cache snapshots across app launches.

```rust
use nsh_query::{PersistOptions, persist_to_storage_with, restore_from_storage_with};

pub async fn boot_cache(storage: impl nsh_query::Storage) {
    let _ = restore_from_storage_with(&storage, PersistOptions::default()).await;
    let _ = persist_to_storage_with(&storage, PersistOptions::default()).await;
}
```

## TSX Persistence

Wrap your root screen in `PersistQueryClientProvider` with `createStoragePersister` to hydrate cached data before the first network request finishes.

```tsx
import {
  PersistQueryClientProvider,
  QueryClient,
  createStoragePersister,
} from "nsh-query";

const client = new QueryClient({
  defaultOptions: { queries: { gcTime: 1000 * 60 * 60 * 24 } },
});

const persister = createStoragePersister({
  storage: globalThis.localStorage,
});

export function Root({ children }: { children: unknown }) {
  return (
    <PersistQueryClientProvider client={client} persistOptions={{ persister }}>
      {children}
    </PersistQueryClientProvider>
  );
}
```

## Focus & Online Managers

Both runtimes expose `focus_manager()` and `online_manager()` so you can connect `nsh-connectivity` and OS lifecycle hooks to pause retries offline and refetch when a window regains focus.
