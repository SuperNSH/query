---
title: TSX API — Vendored TanStack Persistence
summary: Every export re-exported unchanged from @tanstack/query-persist-client-core and @tanstack/query-async-storage-persister 5.107.1.
---

Every export on this page is **TanStack's own export**, re-exported from unmodified vendored builds at version **5.107.1**.

## From `@tanstack/query-persist-client-core`

Re-exported via `export * from "./vendor/query-persist-client-core/index.js"`.

### Values

- `persistQueryClient` — restores persisted state and subscribes to cache changes; returns `[unsubscribe, restorePromise]`.
- `persistQueryClientRestore` — restores persisted client into `queryClient` (`maxAge` default `86_400_000` ms, `buster` default `""`). Calls `persister.removeClient()` if a stored client is truthy and has a falsy `timestamp`, is expired, is busted, or if restore throws.
- `persistQueryClientSave` — dehydrates and saves through `persister.persistClient`.
- `persistQueryClientSubscribe` — subscribes to query and mutation caches and calls `persistQueryClientSave` on `added`, `removed`, or `updated` events.
- `experimental_createQueryPersister` — per-query persister passed as a query's `persister` option.
- `removeOldestQuery` — `PersistRetryer` helper that drops the query with the oldest `dataUpdatedAt`.
- `PERSISTER_KEY_PREFIX` — `"tanstack-query"` prefix for per-query keys (joined as `` `${prefix}-${queryHash}` ``).

### Types

- `Persister`, `PersistedClient`, `PersistedQuery`
- `PersistQueryClientOptions`, `PersistQueryClientRootOptions`, `PersistedQueryClientRestoreOptions`, `PersistedQueryClientSaveOptions`
- `PersistRetryer`, `AsyncStorage`, `MaybePromise`, `Promisable`
- `StoragePersisterOptions` (shadowed at the package root by `nsh-query`'s own `StoragePersisterOptions` for `createStoragePersister`)

## From `@tanstack/query-async-storage-persister`

Re-exported explicitly in `tsx/index.ts`.

- `createAsyncStoragePersister` — creates a throttled `Persister` over any `AsyncStorage<string>` (default `key: "REACT_QUERY_OFFLINE_CACHE"`, `throttleTime: 1000`, `serialize: JSON.stringify`, `deserialize: JSON.parse`). Passing `null` or `undefined` as `storage` returns a no-op persister.
- `AsyncPersistRetryer` (type) — `({ persistedClient, error, errorCount }) => Promisable<PersistedClient | undefined>`.
