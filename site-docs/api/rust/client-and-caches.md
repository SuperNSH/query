---
title: Client & Caches
summary: QueryClient, query_client, QueryFilters, MutationFilters, QueryCache, MutationCache, events, callbacks, and matching helpers.
---

Covers `src/client.rs` and `src/cache.rs`.

## `query_client`

```text
pub fn query_client() -> QueryClient
```

Returns the `QueryClient` singleton for the current NSH surface, backed by NSH `global::<Store>()` (not shared across separate surfaces or the OS process). `QueryClient` is `Clone + Copy`.

## `QueryClient`

### Invalidation, refetch, cancel, reset, removal

| Method | Signature | Behavior |
|---|---|---|
| `invalidate` | `fn invalidate(&self, prefix: impl Into<QueryKey>)` | Prefix shorthand for `invalidate_queries` |
| `invalidate_queries` | `fn invalidate_queries(&self, filters: impl Into<QueryFilters>)` | Marks matching entries stale/invalidated; observed normal queries reload with `RequestPolicy::LatestWins`, while observed infinite queries cancel and call `refetch_all()` |
| `cancel` | `fn cancel(&self, prefix: impl Into<QueryKey>)` | Prefix shorthand for `cancel_queries` |
| `cancel_queries` | `fn cancel_queries(&self, filters: impl Into<QueryFilters>)` | Cancels running task and signal, clears `fetch_status`, keeps cached data |
| `refetch_queries` | `fn refetch_queries(&self, filters: impl Into<QueryFilters>)` | Forces refetch on all matching entries, active or inactive. Skips entries whose observers are all disabled or manual |
| `reset_queries` | `fn reset_queries(&self, filters: impl Into<QueryFilters>)` | Resets matching entries to initial state and force-fetches observed ones |
| `remove` | `fn remove(&self, prefix: impl Into<QueryKey>)` | Prefix shorthand for `remove_queries` |
| `remove_queries` | `fn remove_queries(&self, filters: impl Into<QueryFilters>)` | Removes matching entries (and matching unopened hydrated entries) from cache; disposes entries with no observers/holders and emits `CacheEvent::Removed` |
| `clear` | `fn clear(&self)` | Removes all queries (including unopened hydrated entries) and clears queued/finished/in-flight mutations, emitting `MutationCacheEvent::Removed` for each removed mutation |

### Imperative queries and prefetching

On a mounted query, `prefetch`, `fetch_query` and `query` use their fetcher for that call only. The observer's fetcher stays.

| Method | Signature | Behavior |
|---|---|---|
| `fetch_query` | `async fn fetch_query<T: Clone, E: Clone, F, Fut>(&self, key, options: impl Into<QueryConfig<T, E>>, fetcher) -> Result<T, FetchQueryError<E>>` | Fetches if stale/missing; keeps the retry policy resolved from `options` and client/prefix defaults |
| `fetch_query_with_policy` | `async fn fetch_query_with_policy<T: Clone, E: Clone, F, Fut>(&self, key, options, fetcher: F) -> Result<T, FetchQueryError<E>>` (`Fut: Future<Output = Result<Fetched<T>, E>>`) | Same as `fetch_query`, applying returned `Fetched::cache_policy` on success |
| `query` | `async fn query<T: Clone, E: Clone, F, Fut>(&self, key, config: impl Into<QueryConfig<T, E>>, fetcher) -> Result<T, FetchQueryError<E>>` | Returns fresh cached data without fetching; with `RetryPolicy::default()` and no `retry_if`, this call makes one attempt and leaves the entry's retry setting alone |
| `query_selected` | `async fn query_selected<T: Clone, E: Clone, U, F, Fut>(&self, key, config, fetcher, select: impl Fn(&T) -> U) -> Result<U, FetchQueryError<E>>` | Calls `query` and maps the result with `select` |
| `ensure_query_data` | `async fn ensure_query_data<T: Clone, E: Clone, F, Fut>(&self, key, options, fetcher) -> Result<T, FetchQueryError<E>>` | Returns cached data immediately if present (even if stale), else calls `fetch_query` |
| `prefetch` | `fn prefetch<T, E, F, Fut>(&self, key, options: QueryOptions, fetcher)` | Starts a non-observed fetch; entry starts its `gc_time` timer immediately |
| `prefetch_infinite_query` | `fn prefetch_infinite_query<P: Clone, T, E, F, Fut>(&self, key, options: InfiniteQueryOptions<P, T>, fetch_page)` | Prefetches the first page if `page_count() == 0` |
| `ensure_infinite_query_data` | `async fn ensure_infinite_query_data<P: Clone, T, E: Clone, F, Fut>(&self, key, options, fetch_page) -> Result<Vec<Arc<T>>, FetchQueryError<E>>` | Returns cached pages if non-empty and not in `Error` outcome; if cached pages exist and `outcome == Outcome::Error`, returns `Err(FetchQueryError::Failed(error))` (or `Cancelled` if no error is stored); otherwise fetches page 1 |
| `fetch_infinite_query` | `async fn fetch_infinite_query<P: Clone, T, E: Clone, F, Fut>(&self, key, options, fetch_page) -> Result<Vec<Arc<T>>, FetchQueryError<E>>` | Always reloads all pages. If a refetch fails, previously loaded pages stay intact and this returns `Err(FetchQueryError::Failed(error))` (or `Cancelled` if no error is stored) |
| `infinite_query` | `async fn infinite_query<P: Clone, T, E: Clone, F, Fut>(&self, key, options, fetch_page) -> Result<Vec<Arc<T>>, FetchQueryError<E>>` | Alias of `fetch_infinite_query` |

### Reading and writing cache data

| Method | Signature | Behavior |
|---|---|---|
| `data` | `fn data<T: Clone, E>(&self, key) -> Option<T>` | Untracked read of cached data |
| `data_of` | `fn data_of<T: Clone>(&self, key) -> Option<T>` | Shorthand for `data::<T, QueryError>(key)` |
| `get_query_data` | `fn get_query_data<T: Clone, E>(&self, key) -> Option<T>` | Alias of `data` |
| `get_queries_data` | `fn get_queries_data<T: Clone, E>(&self, filters) -> Vec<(QueryKey, T)>` | Returns all matching entries of type `(T, E)` with data |
| `with_query_data` | `fn with_query_data<T, E, R>(&self, key, f: impl FnOnce(&T) -> R) -> Option<R>` | Tracked borrow without `Clone` |
| `set_data` | `fn set_data<T, E>(&self, key, data: T)` | Writes data with `Outcome::Success` at `now_ms()` without changing the entry's `CachePolicy` (fresh unless the existing policy is `NoCache` or `Ttl { ttl_ms: 0 }`). Skips reconfiguring existing entries. Re-registering via `configure` (`prefetch`, `fetch_query`, `query`, hooks) preserves existing `persist`, `retry_if`, `retry_delay`, `equal`, and `meta` when omitted (a later `Some(...)` replaces them); client or prefix defaults for `gc`, `retry`, `refetch_on_reconnect`, and `network_mode` still apply when reconfiguring an existing entry. |
| `set_data_of` | `fn set_data_of<T>(&self, key, data: T)` | Shorthand for `set_data::<T, QueryError>(key, data)` |
| `set_query_data` | `fn set_query_data<T, E>(&self, key, data: T)` | Alias of `set_data` |
| `update_query_data` | `fn update_query_data<T: Clone, E>(&self, key, updater: impl FnOnce(Option<&T>) -> Option<T>) -> bool` | Updates existing entry if present and updater returns `Some`; returns `false` otherwise |
| `set_queries_data` | `fn set_queries_data<T: Clone, E>(&self, filters, updater: impl Fn(Option<&T>) -> Option<T>)` | Updates every matching entry of type `(T, E)` |
| `get_query_state` | `fn get_query_state(&self, key) -> Option<QueryState>` | Exact-key state snapshot |
| `query_states` | `fn query_states(&self, filters) -> Vec<QueryState>` | Snapshots for all matching queries |
| `all_infinite_queries` | `fn all_infinite_queries<P: Clone, T, E>(&self) -> Vec<QueryState>` | Snapshots of cached infinite entries matching `(P, T, E)` |
| `mutation_states` | `fn mutation_states(&self, filters: &MutationFilters) -> Vec<MutationState>` | Matching mutations sorted by `submitted_at` |
| `is_fetching` | `fn is_fetching(&self, filters) -> usize` | Count of matching entries with `FetchStatus::Fetching` |
| `is_mutating` | `fn is_mutating(&self, filters) -> usize` | Count of matching mutations with `MutationStatus::Loading` |
| `resume_paused_mutations` | `fn resume_paused_mutations(&self)` | Wakes paused mutations even while offline (paused queries remain paused) |

### Defaults, config, caches, and diagnostics

| Method | Signature | Behavior |
|---|---|---|
| `set_default_options` | `fn set_default_options(&self, options: QueryOptions)` | Sets base query defaults |
| `get_default_options` | `fn get_default_options(&self) -> QueryOptions` | Returns base query defaults |
| `set_query_defaults` | `fn set_query_defaults(&self, prefix, options: QueryOptions)` | Sets prefix defaults (longest matching prefix wins) |
| `get_query_defaults` | `fn get_query_defaults(&self, prefix) -> Option<QueryOptions>` | Reads exact prefix defaults |
| `set_mutation_defaults` | `fn set_mutation_defaults(&self, prefix, defaults: MutationDefaults)` | Sets prefix defaults for mutations |
| `get_mutation_defaults` | `fn get_mutation_defaults(&self, prefix) -> Option<MutationDefaults>` | Reads exact prefix mutation defaults |
| `set_config` | `fn set_config(&self, config: QueryClientConfig)` | Replaces cache callbacks |
| `get_query_cache` | `fn get_query_cache(&self) -> QueryCache` | Returns `QueryCache` handle |
| `get_mutation_cache` | `fn get_mutation_cache(&self) -> MutationCache` | Returns `MutationCache` handle |
| `diagnostics` | `fn diagnostics(&self) -> ClientDiagnostic` | Point-in-time diagnostic snapshot |

## `QueryState`

Fields:
- `key: QueryKey`
- `status: Status`
- `fetch_status: FetchStatus`
- `data_updated_at: u64` (Unix ms, `0` before data)
- `error_updated_at: u64` (Unix ms, `0` before error)
- `data_update_count: u32`
- `error_update_count: u32`
- `failure_count: u32`
- `is_invalidated: bool`
- `is_stale: bool`
- `observers: usize`
- `has_data: bool`

## `QueryType`

Enum with variants `All` (default), `Active` (`observers > 0`), and `Inactive` (`observers == 0`).

## `QueryFilters`

Implements `Clone`, `Default`, `From<&str>`, and `From<QueryKey>`.

| Field | Type | Default |
|---|---|---|
| `query_key` | `Option<QueryKey>` | `None` |
| `exact` | `bool` | `false` |
| `query_type` | `QueryType` | `QueryType::All` |
| `stale` | `Option<bool>` | `None` |
| `fetch_status` | `Option<FetchStatus>` | `None` |
| `predicate` | `Option<Rc<dyn Fn(&QueryKey) -> bool>>` | `None` |

## `MutationFilters`

Implements `Clone`, `Default`, and `From<QueryKey>`.

| Field | Type | Default |
|---|---|---|
| `mutation_key` | `Option<QueryKey>` | `None` |
| `status` | `Option<MutationStatus>` | `None` |

## Matching and key helpers

- `match_query(filters: &QueryFilters, state: &QueryState) -> bool`
- `match_mutation(filters: &MutationFilters, state: &MutationState) -> bool`
- `hash_key(key: &QueryKey) -> String`: formats key parts as a JSON-style bracketed string array such as `["a","b"]`, escaping `"`, `\`, and control characters (such as `\n`, `\r`, `\t`, and `\u00XX`).

## `QueryCache` and `MutationCache`

`QueryCache` (`Clone + Copy`):
- `find(&self, key) -> Option<QueryState>`
- `find_all(&self, filters) -> Vec<QueryState>`
- `get_all(&self) -> Vec<QueryState>`
- `subscribe(&self, f: impl Fn(&CacheEvent) + 'static) -> CacheSubscription`
- `clear(&self)`
- `remove(&self, key)` (exact key)

`MutationCache` (`Clone + Copy`):
- `find(&self, filters) -> Option<MutationState>`
- `find_all(&self, filters) -> Vec<MutationState>`
- `get_all(&self) -> Vec<MutationState>`
- `subscribe(&self, f: impl Fn(&MutationCacheEvent) + 'static) -> CacheSubscription`
- `clear(&self)` (removes settled mutations only)
- `remove(&self, filters)` (removes matching settled mutations only)

## `CacheEvent`, `MutationCacheEvent`, and `CacheSubscription`

- `CacheEvent` (`#[non_exhaustive]`): `Added(QueryKey)`, `Removed(QueryKey)`.
- `MutationCacheEvent` (`#[non_exhaustive]`): `Added(MutationState)`, `Removed(MutationState)`.
- `CacheSubscription` (`#[must_use]`): call `stop(self)` to unsubscribe.

## `QueryClientConfig`, `QueryCacheCallbacks`, `MutationCacheCallbacks`

All three are `Clone`, `Default`, `#[non_exhaustive]` with `pub` fields, `new()`, and builder methods:
- `QueryClientConfig`: `.query_cache(QueryCacheCallbacks)`, `.mutation_cache(MutationCacheCallbacks)`.
- `QueryCacheCallbacks`: `.on_error(Fn(&QueryState))`, `.on_success(Fn(&QueryState))`, `.on_settled(Fn(&QueryState))`.
- `MutationCacheCallbacks`: `.on_mutate(Fn(&MutationState))`, `.on_error(Fn(&MutationState))`, `.on_success(Fn(&MutationState))`, `.on_settled(Fn(&MutationState))`.
