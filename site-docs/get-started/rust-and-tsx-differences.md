---
title: Rust and TSX Differences
summary: Every behavioral and API difference between the Rust crate and the TSX package.
---

After this page, you can port screens between Rust and TSX without hitting subtle default or semantic mismatches.

## Side-by-side differences

| Behavior | TSX (`@tanstack/query-core`) | Rust (`src/`) |
|---|---|---|
| Default `staleTime` / `stale_time` | `0` (immediately stale) | **60 seconds** (kept from pre-TanStack `gpui-query` default). Pass `stale_time(Duration::ZERO)` for TanStack behavior. |
| Default `retry` (queries) | `3` (4 attempts total) | `RetryPolicy::default()` from `gpui-query` |
| Default `retry` (`client.query`) | `false` (0 retries) | `RetryPolicy::no_retries()` when `options.retry == RetryPolicy::default()` (checked before resolving client/prefix defaults) |
| Query client ownership | `QueryClientProvider` (or explicit `client` arg) | Global `query_client()` singleton |
| `Query::status()` | TanStack `status` (`"pending" \| "error" \| "success"`) | `gpui-query`'s `QueryStatus`. Use `status_v5()` for TanStack's `Status::Pending \| Error \| Success`. |
| `fetch_query` / `ensure_query_data` error | Throws error or `CancelledError` | Returns `Result<T, FetchQueryError<E>>` (`Failed(E)` or `Cancelled`) |
| `mutate_async` return | `Promise<TData>` (rejects on error) | `Option<Result<T, E>>` (always `Some(...)`, kept for older callers) |
| Typed query options | All on one options object | Untyped options on `QueryOptions`; value-typed options (`retry_if`, `retry_delay`, `initial_data`, `placeholder_data`, `structural_sharing`, `throw_on_error`, `persist`) live on `QueryConfig<T, E>` via `use_query_config` / `use_query_by_config` |
| Structural sharing | Enabled by default (`replaceEqualDeep`) | Off by default; opt in with `QueryConfig::structural_sharing(equal)` |
| `skipToken` | `queryFn: skipToken` | `QueryOptions::enabled(|| false)` |
| `queryKeyHashFn` | Supported | Not applicable (`QueryKey: Eq` compares by value) |
| `Query::error()` with `throwOnError` | Throws in effect when error arrives | `Query::with()` / `data()` / `select()` panic; `Query::error()` itself does not panic. `Mutation::error()` does panic. |
| `is_fetched_after_mount()` | Distinct from `isFetched` when seeded | Returns `self.is_fetched()` |
| `is_pending()` on `Query` | `status === "pending"` | Delegates to `gpui-query`'s `core_pending` memo (`resource.is_pending()`). Use `status_v5() == Status::Pending` for exact TanStack parity. |
| `is_failure()` / `is_error()` on `Mutation` | `isError` | `is_failure()` (there is no `is_error()` on `Mutation`) |
| `use_queries` fetcher | Separate `queryFn` per entry | Single shared fetcher across `Vec<(K, QueryOptions)>` |
| Infinite query options | Full `QueryObserverOptions` (`staleTime`, `gcTime`, `enabled`, etc.) | Only `meta`, `get_previous`, `max_pages`, `unbounded_pages`, `retry`; `gc` is hardcoded to 300 seconds |
| Infinite persistence | Dehydrated like any query | `InfEntry::dehydrate` returns `None` (never persisted) |
| Persistence API | Async `PersistQueryClientProvider` + `createStoragePersister` (throttled at 1000 ms) | Synchronous `persist_to_storage` / `restore_from_storage` behind `persist` feature; only queries with `QueryConfig::persist()` are saved |
| `hydrate` mutations | Restores paused mutations as state | `hydrate_with` ignores `state.mutations` |
| `use_is_restoring()` | `true` while async restore runs; queries wait before subscribing | Always `false` in practice because Rust restores are synchronous |
| `QueryErrorResetBoundary` | Context provider tracking a reset boolean | `use_query_error_reset_boundary().reset()` refetches every query in `Status::Error` |
| Client defaults merging | Object spread (`{ ...defaults, ...options }`) | `QueryOptions::over` checks equality against `QueryOptions::default()`; passing the built-in default explicitly cannot override a non-default client default |
| `refetch_interval_in_background` / `keep_previous_data` override | Setting `false` overrides a `true` default | Cannot be turned back to `false` once a client/prefix default sets them to `true` |
| `Mutation::mutate_with` callbacks | Run while observer has a listener | Run only for the latest generation and only while the component is still mounted |
| `Query::rollback()` | Manual via `onMutate` context + `setQueryData` | Built-in `query.rollback()` helper restores the previous value stored by `gpui-query` |
| `fetch_query` / `use_query_with_policy` `Fetched` | Not applicable | `Fetched::with_policy` replaces the entry's `CachePolicy` on success; `Fetched::meta` is not read |
| HTTP caching | Not included | Optional `http-cache` Cargo feature re-exporting `HttpBackend` and `HttpCache` |
| `diagnostics` fields | `queryHash`, `queryKey`, `status`, `fetchStatus`, `observers`, `stale`, `dataUpdatedAt`, `failureCount` | `key`, `status`, `cache_policy`, `cache_age_ms`, `cache_hits`, `retry_count` (and `query_count` / `mutation_count`) |
| `errorCodes` / `NshQueryError` | Exported | Not applicable (typed `Result` / `FetchQueryError<E>`) |

## Watch out for these two traps

1. **Default stale time**: if you port a screen from TSX to Rust without setting `stale_time`, Rust caches data as fresh for 60 seconds instead of immediately marking it stale.
2. **Rust `Query::is_pending()` vs `status_v5()`**: `Query::status()` and `Query::is_pending()` still read `gpui-query`'s core state machine. If you need TanStack v5 parity on a Rust screen, check `query.status_v5()`.

## Next steps

- [Important defaults](/query/latest/docs/guides/important-defaults/)
- [API reference index](/query/latest/docs/api/rust-and-tsx/)
