---
title: Rust API
summary: Reference of public exports in the nsh-query Rust crate.
kind: api
---

## Cache & subscriptions

| Export | Kind | Signature | Summary |
|---|---|---|---|
| `CacheEvent` | enum | `pub enum CacheEvent` | Emitted when a query entry is added to or removed from the cache. |
| `CacheSubscription` | struct | `pub struct CacheSubscription` | Handle for an active cache event subscription. |
| `MutationCache` | struct | `pub struct MutationCache` | View over tracked mutations managed by a [`QueryClient`]. |
| `MutationCacheCallbacks` | struct | `pub struct MutationCacheCallbacks` | Global lifecycle callbacks invoked across mutation execution. |
| `MutationCacheEvent` | enum | `pub enum MutationCacheEvent` | Emitted when a mutation is added to or removed from the cache. |
| `QueryCache` | struct | `pub struct QueryCache` | View over cached query entries managed by a [`QueryClient`]. |
| `QueryCacheCallbacks` | struct | `pub struct QueryCacheCallbacks` | Global lifecycle callbacks invoked when queries settle. |
| `QueryClientConfig` | struct | `pub struct QueryClientConfig` | Configuration holding global query and mutation cache callbacks. |

### `CacheEvent` variants

| Variant | Summary |
|---|---|
| `Added(QueryKey)` |  |
| `Removed(QueryKey)` |  |

### `CacheSubscription` methods

| Method | Signature | Summary |
|---|---|---|
| `stop` | `pub fn stop(self)` | Unregisters this listener from the cache. |

### `MutationCache` methods

| Method | Signature | Summary |
|---|---|---|
| `clear` | `pub fn clear(&self)` | Removes all non-loading mutations from the cache. |
| `find` | `pub fn find(&self, filters: impl Into<MutationFilters>) -> Option<MutationState>` | Returns the earliest-submitted mutation matching `filters`. |
| `find_all` | `pub fn find_all(&self, filters: impl Into<MutationFilters>) -> Vec<MutationState>` | Returns all mutations matching `filters`, sorted by `submitted_at`. |
| `get_all` | `pub fn get_all(&self) -> Vec<MutationState>` | Returns all tracked mutations sorted by `submitted_at`. |
| `remove` | `pub fn remove(&self, filters: impl Into<MutationFilters>)` | Removes non-loading mutations matching `filters`. |
| `subscribe` | `pub fn subscribe(&self, f: impl Fn(&MutationCacheEvent) + 'static) -> CacheSubscription` | Subscribes to mutation cache addition and removal events. |

### `MutationCacheCallbacks` fields

| Field | Type | Summary |
|---|---|---|
| `on_mutate` | `Option<MutationCallback>` |  |
| `on_error` | `Option<MutationCallback>` |  |
| `on_success` | `Option<MutationCallback>` |  |
| `on_settled` | `Option<MutationCallback>` |  |

### `MutationCacheCallbacks` methods

| Method | Signature | Summary |
|---|---|---|
| `new` | `pub fn new() -> Self` | Creates an empty set of mutation cache callbacks. |
| `on_error` | `pub fn on_error(mut self, f: impl Fn(&MutationState) + 'static) -> Self` | Registers a callback invoked after a mutation fails. |
| `on_mutate` | `pub fn on_mutate(mut self, f: impl Fn(&MutationState) + 'static) -> Self` | Registers a callback invoked when a mutation starts. |
| `on_settled` | `pub fn on_settled(mut self, f: impl Fn(&MutationState) + 'static) -> Self` | Registers a callback invoked after a mutation succeeds or fails. |
| `on_success` | `pub fn on_success(mut self, f: impl Fn(&MutationState) + 'static) -> Self` | Registers a callback invoked after a mutation succeeds. |

### `MutationCacheEvent` variants

| Variant | Summary |
|---|---|
| `Added(MutationState)` |  |
| `Removed(MutationState)` |  |

### `QueryCache` methods

| Method | Signature | Summary |
|---|---|---|
| `clear` | `pub fn clear(&self)` | Removes all queries and pending hydrated entries from the cache. |
| `find` | `pub fn find(&self, key: impl Into<QueryKey>) -> Option<QueryState>` | Returns the state of the query matching `key` exactly. |
| `find_all` | `pub fn find_all(&self, filters: impl Into<QueryFilters>) -> Vec<QueryState>` | Returns states for all queries matching `filters`. |
| `get_all` | `pub fn get_all(&self) -> Vec<QueryState>` | Returns states for all queries in the cache. |
| `remove` | `pub fn remove(&self, key: impl Into<QueryKey>)` | Removes the query matching `key` exactly. |
| `subscribe` | `pub fn subscribe(&self, f: impl Fn(&CacheEvent) + 'static) -> CacheSubscription` | Subscribes to query cache addition and removal events. |

### `QueryCacheCallbacks` fields

| Field | Type | Summary |
|---|---|---|
| `on_error` | `Option<QueryCallback>` |  |
| `on_success` | `Option<QueryCallback>` |  |
| `on_settled` | `Option<QueryCallback>` |  |

### `QueryCacheCallbacks` methods

| Method | Signature | Summary |
|---|---|---|
| `new` | `pub fn new() -> Self` | Creates an empty set of query cache callbacks. |
| `on_error` | `pub fn on_error(mut self, f: impl Fn(&QueryState) + 'static) -> Self` | Registers a callback invoked after a query fails. |
| `on_settled` | `pub fn on_settled(mut self, f: impl Fn(&QueryState) + 'static) -> Self` | Registers a callback invoked after a query succeeds or fails. |
| `on_success` | `pub fn on_success(mut self, f: impl Fn(&QueryState) + 'static) -> Self` | Registers a callback invoked after a query succeeds. |

### `QueryClientConfig` fields

| Field | Type | Summary |
|---|---|---|
| `query_cache` | `QueryCacheCallbacks` |  |
| `mutation_cache` | `MutationCacheCallbacks` |  |

### `QueryClientConfig` methods

| Method | Signature | Summary |
|---|---|---|
| `mutation_cache` | `pub fn mutation_cache(mut self, callbacks: MutationCacheCallbacks) -> Self` | Sets the global mutation cache callbacks. |
| `new` | `pub fn new() -> Self` | Creates a default [`QueryClientConfig`] with no callbacks. |
| `query_cache` | `pub fn query_cache(mut self, callbacks: QueryCacheCallbacks) -> Self` | Sets the global query cache callbacks. |

## Client & filters

| Export | Kind | Signature | Summary |
|---|---|---|---|
| `KeyPredicate` | type | `pub type KeyPredicate = Rc<dyn Fn(&QueryKey) -> bool>` | Predicate callback used in [`QueryFilters`] to match query keys. |
| `MutationFilters` | struct | `pub struct MutationFilters` | Criteria selecting tracked mutations by key prefix and status. |
| `QueryClient` | struct | `pub struct QueryClient` | Handle to the global cache storing queries, mutations, defaults, and listeners. |
| `QueryFilters` | struct | `pub struct QueryFilters` | Criteria selecting cached queries by key, observer activity, staleness, or status. |
| `QueryState` | struct | `pub struct QueryState` | Untyped snapshot of a cached query entry's lifecycle and freshness state. |
| `QueryType` | enum | `pub enum QueryType` | Filters queries by whether they currently have active observers. |
| `hash_key` | fn | `pub fn hash_key(key: &QueryKey) -> String` | Encodes a [`QueryKey`] as a JSON string array for stable hashing and logs. |
| `match_mutation` | fn | `pub fn match_mutation(filters: &MutationFilters, state: &MutationState) -> bool` | Returns `true` when `state` satisfies `filters`. |
| `match_query` | fn | `pub fn match_query(filters: &QueryFilters, state: &QueryState) -> bool` | Returns `true` when `state` satisfies `filters`. |
| `query_client` | fn | `pub fn query_client() -> QueryClient` | Returns the global [`QueryClient`] instance. |

### `MutationFilters` fields

| Field | Type | Summary |
|---|---|---|
| `mutation_key` | `Option<QueryKey>` |  |
| `status` | `Option<MutationStatus>` |  |

### `QueryClient` methods

| Method | Signature | Summary |
|---|---|---|
| `all_infinite_queries` | `pub fn all_infinite_queries<P: Clone + 'static, T: 'static, E: 'static>(&self) -> Vec<QueryState>` | Returns state snapshots for all cached infinite queries typed as `(P, T, E)`. |
| `cancel` | `pub fn cancel(&self, prefix: impl Into<QueryKey>)` | Cancels in-flight requests for queries matching `prefix`. |
| `cancel_queries` | `pub fn cancel_queries(&self, filters: impl Into<QueryFilters>)` | Cancels in-flight requests for matching queries. |
| `clear` | `pub fn clear(&self)` | Removes all queries, hydrated entries, and tracked mutations from the client. |
| `data` | `pub fn data<T: Clone + 'static, E: 'static>(&self, key: impl Into<QueryKey>) -> Option<T>` | Reads cloned cached data for `(T, E)` at `key` without tracking reactivity. |
| `data_of` | `pub fn data_of<T: Clone + 'static>(&self, key: impl Into<QueryKey>) -> Option<T>` | Reads cloned cached data for `key` assuming error type [`QueryError`]. |
| `diagnostics` | `pub fn diagnostics(&self) -> ClientDiagnostic` | Collects a diagnostic snapshot of all queries (sorted by key) and mutations. |
| `ensure_infinite_query_data` | `pub async fn ensure_infinite_query_data<P, T, E, F, Fut>(&self, key: impl Into<QueryKey>, options: InfiniteQueryOptions<P, T>, fetch_page: F) -> Result<Vec<Arc<T>>, FetchQueryError<E>>` | Fetches the first page if empty, waits for any in-flight fetch, and returns `Err` if the last fetch failed even when pages are cached. |
| `ensure_query_data` | `pub async fn ensure_query_data<T, E, F, Fut>(&self, key: impl Into<QueryKey>, options: impl Into<QueryConfig<T, E>>, fetcher: F) -> Result<T, FetchQueryError<E>> where T: Clone + 'static, E: Clone + 'static, F: Fn(QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static` | Returns cached data immediately if present, otherwise calls `fetch_query`. |
| `fetch_infinite_query` | `pub async fn fetch_infinite_query<P, T, E, F, Fut>(&self, key: impl Into<QueryKey>, options: InfiniteQueryOptions<P, T>, fetch_page: F) -> Result<Vec<Arc<T>>, FetchQueryError<E>>` | Refetches all pages (or fetches the first) and returns `Cancelled` if aborted. |
| `fetch_query` | `pub async fn fetch_query<T, E, F, Fut>(&self, key: impl Into<QueryKey>, options: impl Into<QueryConfig<T, E>>, fetcher: F) -> Result<T, FetchQueryError<E>> where T: Clone + 'static, E: Clone + 'static, F: Fn(QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static` | Fetches `key` if missing or stale and awaits settlement, or returns `Cancelled`. |
| `fetch_query_with_policy` | `pub async fn fetch_query_with_policy<T, E, F, Fut>(&self, key: impl Into<QueryKey>, options: impl Into<QueryConfig<T, E>>, fetcher: F) -> Result<T, FetchQueryError<E>>` | Like [`QueryClient::fetch_query`], letting the fetcher return a [`Fetched`] policy. |
| `get_default_options` | `pub fn get_default_options(&self) -> QueryOptions` | Returns a clone of the global default [`QueryOptions`]. |
| `get_mutation_cache` | `pub fn get_mutation_cache(&self) -> MutationCache` | Returns a [`MutationCache`] handle backed by this client. |
| `get_mutation_defaults` | `pub fn get_mutation_defaults(&self, prefix: impl Into<QueryKey>) -> Option<MutationDefaults>` | Returns the [`MutationDefaults`] registered for exact `prefix`, if any. |
| `get_queries_data` | `pub fn get_queries_data<T: Clone + 'static, E: 'static>(&self, filters: impl Into<QueryFilters>) -> Vec<(QueryKey, T)>` | Returns key-data pairs for matching cached queries typed as `(T, E)`. |
| `get_query_cache` | `pub fn get_query_cache(&self) -> QueryCache` | Returns a [`QueryCache`] handle backed by this client. |
| `get_query_data` | `pub fn get_query_data<T: Clone + 'static, E: 'static>(&self, key: impl Into<QueryKey>) -> Option<T>` | Alias for [`QueryClient::data`]. |
| `get_query_defaults` | `pub fn get_query_defaults(&self, prefix: impl Into<QueryKey>) -> Option<QueryOptions>` | Returns the default [`QueryOptions`] registered for exact `prefix`, if any. |
| `get_query_state` | `pub fn get_query_state(&self, key: impl Into<QueryKey>) -> Option<QueryState>` | Returns the state snapshot for the query matching `key` exactly. |
| `infinite_query` | `pub async fn infinite_query<P, T, E, F, Fut>(&self, key: impl Into<QueryKey>, options: InfiniteQueryOptions<P, T>, fetch_page: F) -> Result<Vec<Arc<T>>, FetchQueryError<E>>` | Alias for [`QueryClient::fetch_infinite_query`]. |
| `invalidate` | `pub fn invalidate(&self, prefix: impl Into<QueryKey>)` | Marks queries matching `prefix` stale and refetches observed, enabled entries. |
| `invalidate_queries` | `pub fn invalidate_queries(&self, filters: impl Into<QueryFilters>)` | Marks matching queries stale and refetches observed, enabled entries. |
| `is_fetching` | `pub fn is_fetching(&self, filters: impl Into<QueryFilters>) -> usize` | Counts matching queries whose `fetch_status` is `FetchStatus::Fetching`. |
| `is_mutating` | `pub fn is_mutating(&self, filters: impl Into<MutationFilters>) -> usize` | Counts matching mutations whose status is `MutationStatus::Loading`. |
| `mutation_states` | `pub fn mutation_states(&self, filters: &MutationFilters) -> Vec<MutationState>` | Returns states for all tracked mutations matching `filters`, sorted by `submitted_at`. |
| `prefetch` | `pub fn prefetch<T, E, F, Fut>(&self, key: impl Into<QueryKey>, options: QueryOptions, fetcher: F) where T: 'static, E: 'static, F: Fn(crate::QueryContext) -> Fut + 'static, Fut: std::future::Future<Output = Result<T, E>> + 'static` | Starts a non-blocking prefetch for `key` if missing or stale. |
| `prefetch_infinite_query` | `pub fn prefetch_infinite_query<P, T, E, F, Fut>(&self, key: impl Into<QueryKey>, options: InfiniteQueryOptions<P, T>, fetch_page: F) where P: Clone + 'static, T: 'static, E: 'static, F: Fn(P, QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static` | Starts a non-blocking prefetch of the first page if no pages are cached. |
| `query` | `pub async fn query<T, E, F, Fut>(&self, key: impl Into<QueryKey>, config: impl Into<QueryConfig<T, E>>, fetcher: F) -> Result<T, FetchQueryError<E>> where T: Clone + 'static, E: Clone + 'static, F: Fn(QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static` | Fetches `key` with no retries by default unless `retry` or `retry_if` is set. |
| `query_selected` | `pub async fn query_selected<T, E, U, F, Fut>(&self, key: impl Into<QueryKey>, config: impl Into<QueryConfig<T, E>>, fetcher: F, select: impl Fn(&T) -> U) -> Result<U, FetchQueryError<E>>` | Calls [`QueryClient::query`] and maps the resolved value through `select`. |
| `query_states` | `pub fn query_states(&self, filters: impl Into<QueryFilters>) -> Vec<QueryState>` | Returns snapshots for all cached queries matching `filters`. |
| `refetch_queries` | `pub fn refetch_queries(&self, filters: impl Into<QueryFilters>)` | Forces a refetch on enabled matching queries. |
| `remove` | `pub fn remove(&self, prefix: impl Into<QueryKey>)` | Removes cached and hydrated queries matching `prefix`. |
| `remove_queries` | `pub fn remove_queries(&self, filters: impl Into<QueryFilters>)` | Removes matching entries and hydrated values, disposing unobserved entries. |
| `reset_queries` | `pub fn reset_queries(&self, filters: impl Into<QueryFilters>)` | Resets matching queries and pending hydrated entries, refetching observed ones. |
| `resume_paused_mutations` | `pub fn resume_paused_mutations(&self)` | Wakes mutations paused waiting for connectivity even while still offline. |
| `set_config` | `pub fn set_config(&self, config: QueryClientConfig)` | Replaces the client's global query and mutation cache callbacks. |
| `set_data` | `pub fn set_data<T: 'static, E: 'static>(&self, key: impl Into<QueryKey>, data: T)` | Writes `data` into the cache for `(T, E)` at `key`, creating an entry if absent. |
| `set_data_of` | `pub fn set_data_of<T: 'static>(&self, key: impl Into<QueryKey>, data: T)` | Writes `data` at `key` assuming error type [`QueryError`]. |
| `set_default_options` | `pub fn set_default_options(&self, options: QueryOptions)` | Replaces the global default [`QueryOptions`] applied to all queries. |
| `set_mutation_defaults` | `pub fn set_mutation_defaults(&self, prefix: impl Into<QueryKey>, defaults: MutationDefaults)` | Registers default [`MutationDefaults`] for mutations matching `prefix`. |
| `set_queries_data` | `pub fn set_queries_data<T: Clone + 'static, E: 'static>(&self, filters: impl Into<QueryFilters>, updater: impl Fn(Option<&T>) -> Option<T>)` | Applies `updater` to every matching cached query typed as `(T, E)`. |
| `set_query_data` | `pub fn set_query_data<T: 'static, E: 'static>(&self, key: impl Into<QueryKey>, data: T)` | Alias for [`QueryClient::set_data`]. |
| `set_query_defaults` | `pub fn set_query_defaults(&self, prefix: impl Into<QueryKey>, options: QueryOptions)` | Registers default [`QueryOptions`] for queries matching `prefix`. |
| `update_query_data` | `pub fn update_query_data<T: Clone + 'static, E: 'static>(&self, key: impl Into<QueryKey>, updater: impl FnOnce(Option<&T>) -> Option<T>) -> bool` | Updates an existing cache entry via `updater`; returns `false` if absent or skipped. |
| `with_query_data` | `pub fn with_query_data<T: 'static, E: 'static, R>(&self, key: impl Into<QueryKey>, f: impl FnOnce(&T) -> R) -> Option<R>` | Runs `f` with a reference to cached data for `key`, tracking `data_version`. |

### `QueryFilters` fields

| Field | Type | Summary |
|---|---|---|
| `query_key` | `Option<QueryKey>` |  |
| `exact` | `bool` |  |
| `query_type` | `QueryType` |  |
| `stale` | `Option<bool>` |  |
| `fetch_status` | `Option<FetchStatus>` |  |
| `predicate` | `Option<KeyPredicate>` |  |

### `QueryState` fields

| Field | Type | Summary |
|---|---|---|
| `key` | `QueryKey` |  |
| `status` | `Status` |  |
| `fetch_status` | `FetchStatus` |  |
| `data_updated_at` | `u64` |  |
| `error_updated_at` | `u64` |  |
| `data_update_count` | `u32` |  |
| `error_update_count` | `u32` |  |
| `failure_count` | `u32` |  |
| `is_invalidated` | `bool` |  |
| `is_stale` | `bool` |  |
| `observers` | `usize` |  |
| `has_data` | `bool` |  |

### `QueryType` variants

| Variant | Summary |
|---|---|
| `All` |  |
| `Active` |  |
| `Inactive` |  |

## Diagnostics

| Export | Kind | Signature | Summary |
|---|---|---|---|
| `ClientDiagnostic` | struct | `pub struct ClientDiagnostic` | Aggregate snapshot of all queries and mutations in a client. |
| `MutationDiagnostic` | struct | `pub struct MutationDiagnostic` | Snapshot of a single mutation's diagnostic metadata. |
| `QueryDiagnostic` | struct | `pub struct QueryDiagnostic` | Snapshot of a single cached query's diagnostic metadata. |
| `use_diagnostics` | fn | `pub fn use_diagnostics() -> Memo<ClientDiagnostic>` | Subscribes to live [`ClientDiagnostic`] snapshots for the global client. |

### `ClientDiagnostic` fields

| Field | Type | Summary |
|---|---|---|
| `query_count` | `usize` |  |
| `mutation_count` | `usize` |  |
| `queries` | `Vec<QueryDiagnostic>` |  |
| `mutations` | `Vec<MutationDiagnostic>` |  |

### `MutationDiagnostic` fields

| Field | Type | Summary |
|---|---|---|
| `key` | `Option<String>` |  |
| `status` | `MutationStatus` |  |
| `retry_count` | `u32` |  |

### `QueryDiagnostic` fields

| Field | Type | Summary |
|---|---|---|
| `key` | `String` |  |
| `status` | `QueryStatus` |  |
| `cache_policy` | `String` |  |
| `cache_age_ms` | `Option<u64>` |  |
| `cache_hits` | `u64` |  |
| `retry_count` | `u32` |  |

## Re-exported from `gpui-query` (upstream)

Upstream re-exports from `gpui-query`. See its `docs.rs` page for full signatures and defaults.

- `CachePolicy`
- `Fetched`
- `MutationStatus`
- `NetworkMode`
- `QueryError`
- `QueryErrorKind`
- `QueryKey`
- `QuerySignal`
- `QueryStatus`
- `RefetchTrigger`
- `RequestPolicy`
- `RetryPolicy`

## Query hooks & boundaries

| Export | Kind | Signature | Summary |
|---|---|---|---|
| `QueryErrorResetBoundary` | struct | `pub struct QueryErrorResetBoundary` | Helper that refetches all queries currently in an error state. |
| `use_is_fetching` | fn | `pub fn use_is_fetching(filters: impl Into<QueryFilters>) -> Memo<usize>` | Returns a memoized count of matching queries currently fetching. |
| `use_is_mutating` | fn | `pub fn use_is_mutating(filters: impl Into<MutationFilters>) -> Memo<usize>` | Returns a memoized count of matching mutations currently loading. |
| `use_mutation_state` | fn | `pub fn use_mutation_state<R>(filters: impl Into<MutationFilters>, select: impl Fn(&MutationState) -> R + 'static) -> Memo<Vec<R>> where R: PartialEq + 'static` | Returns a memoized list of projected states for matching mutations. |
| `use_prefetch_infinite_query` | fn | `pub fn use_prefetch_infinite_query<P, T, E, F, Fut>(key: impl Into<QueryKey>, options: crate::infinite::InfiniteQueryOptions<P, T>, fetch_page: F) where P: Clone + 'static, T: 'static, E: 'static, F: Fn(P, QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static` | Triggers a non-reactive prefetch for an infinite query's first page. |
| `use_prefetch_query` | fn | `pub fn use_prefetch_query<T, E, F, Fut>(key: impl Into<QueryKey>, options: QueryOptions, fetcher: F) where T: 'static, E: 'static, F: Fn(QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static` | Triggers a non-reactive prefetch for a query on the global client. |
| `use_queries` | fn | `pub fn use_queries<T, E, K, F, Fut>(queries: Vec<(K, QueryOptions)>, fetcher: F) -> Vec<Query<T, E>> where K: Into<QueryKey>, T: 'static, E: 'static, F: Fn(QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static` | Subscribes to multiple queries sharing one fetcher function. |
| `use_queries_combined` | fn | `pub fn use_queries_combined<T, E, K, F, Fut, R>(queries: Vec<(K, QueryOptions)>, fetcher: F, combine: impl Fn(&[Query<T, E>]) -> R + 'static) -> Memo<R>` | Subscribes to multiple queries and derives a memoized combined value. |
| `use_query_error_reset_boundary` | fn | `pub fn use_query_error_reset_boundary() -> QueryErrorResetBoundary` | Returns a [`QueryErrorResetBoundary`] bound to the global client. |
| `use_query_select` | fn | `pub fn use_query_select<T, E, U, F, Fut>(key: impl Into<QueryKey>, options: QueryOptions, fetcher: F, select: impl Fn(&T) -> U + 'static) -> Memo<Option<U>> where T: 'static, E: 'static, U: PartialEq + 'static, F: Fn(QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static` | Subscribes to a query and returns a memoized projection of its data. |

### `QueryErrorResetBoundary` methods

| Method | Signature | Summary |
|---|---|---|
| `reset` | `pub fn reset(&self)` | Refetches every cached query whose status is `Status::Error`. |

## Infinite queries

| Export | Kind | Signature | Summary |
|---|---|---|---|
| `InfiniteQuery` | struct | `pub struct InfiniteQuery<P: 'static, T: 'static, E: 'static = QueryError>` | Reactive handle to a paginated infinite query created by [`use_infinite_query`]. |
| `InfiniteQueryOptions` | struct | `pub struct InfiniteQueryOptions<P: 'static, T: 'static>` | Pagination, caching, retry, and refetch options for an infinite query. |
| `use_infinite_query` | fn | `pub fn use_infinite_query<P, T, E, F, Fut>(key: impl Into<QueryKey>, options: InfiniteQueryOptions<P, T>, fetch_page: F) -> InfiniteQuery<P, T, E> where P: Clone + 'static, T: 'static, E: 'static, F: Fn(P, QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static` | Subscribes to a paginated infinite query and loads its initial page if empty. |

### `InfiniteQuery` methods

| Method | Signature | Summary |
|---|---|---|
| `data_updated_at` | `pub fn data_updated_at(&self) -> u64` | Returns the Unix timestamp in milliseconds of the last successful page update. |
| `error` | `pub fn error(&self) -> Option<E> where E: Clone` | Returns the cloned error from the latest failed page fetch or refetch. |
| `fetch_next_page` | `pub fn fetch_next_page(&self)` | Starts loading the next page if a next parameter exists. |
| `fetch_previous_page` | `pub fn fetch_previous_page(&self)` | Starts loading the previous page if a previous parameter exists. |
| `has_next_page` | `pub fn has_next_page(&self) -> bool` | Returns `true` when `get_next` returned a parameter for another page. |
| `has_previous_page` | `pub fn has_previous_page(&self) -> bool` | Returns `true` when `get_previous` returned a parameter for an earlier page. |
| `is_fetch_next_page_error` | `pub fn is_fetch_next_page_error(&self) -> bool` | Returns `true` when the latest error came from fetching the next page. |
| `is_fetch_previous_page_error` | `pub fn is_fetch_previous_page_error(&self) -> bool` | Returns `true` when the latest error came from fetching the previous page. |
| `is_fetching` | `pub fn is_fetching(&self) -> bool` | Returns `true` while a page fetch is actively running (not paused). |
| `is_fetching_next_page` | `pub fn is_fetching_next_page(&self) -> bool` | Returns `true` while fetching the next page. |
| `is_fetching_previous_page` | `pub fn is_fetching_previous_page(&self) -> bool` | Returns `true` while fetching the previous page. |
| `is_paused` | `pub fn is_paused(&self) -> bool` | Returns `true` while a page fetch is paused waiting for connectivity. |
| `is_pending` | `pub fn is_pending(&self) -> bool` | Returns `true` when no pages are loaded and status is `Idle` or `LoadingEmpty`. |
| `page_count` | `pub fn page_count(&self) -> usize` | Returns the number of pages currently held in cache. |
| `page_params` | `pub fn page_params(&self) -> Vec<P>` | Returns the page parameters corresponding to each loaded page. |
| `pages` | `pub fn pages(&self) -> Vec<Arc<T>>` | Returns all currently loaded pages wrapped in `Arc`. |
| `refetch` | `pub fn refetch(&self)` | Sequentially refetches all currently loaded page parameters in place. |
| `reset` | `pub fn reset(&self)` | Clears all loaded pages and restarts fetching from the initial parameter. |
| `status` | `pub fn status(&self) -> QueryStatus` | Returns the settled [`QueryStatus`] of the infinite query. |

### `InfiniteQueryOptions` methods

| Method | Signature | Summary |
|---|---|---|
| `get_previous` | `pub fn get_previous(mut self, f: impl Fn(&T) -> Option<P> + 'static) -> Self` | Sets the callback deriving the previous page cursor from a loaded page. |
| `max_pages` | `pub fn max_pages(mut self, max: usize) -> Self` | Caps the number of retained pages, evicting from the opposite end. |
| `meta` | `pub fn meta(mut self, meta: JsonValue) -> Self` | Attaches arbitrary JSON metadata passed to page fetchers via [`QueryContext`]. |
| `network_mode` | `pub fn network_mode(mut self, mode: NetworkMode) -> Self` | Sets offline pause behavior (defaults to `NetworkMode::Online`). |
| `new` | `pub fn new(initial: P, get_next: impl Fn(&T) -> Option<P> + 'static) -> Self` | Creates options starting at `initial` with unbounded pages and 60s `stale_time`. |
| `refetch_on_foreground` | `pub fn refetch_on_foreground(mut self, trigger: RefetchTrigger) -> Self` | Sets refetch behavior when returning to the foreground (default `IfStale`). |
| `refetch_on_mount` | `pub fn refetch_on_mount(mut self, trigger: RefetchTrigger) -> Self` | Sets refetch behavior when an observer mounts with existing pages. |
| `refetch_on_reconnect` | `pub fn refetch_on_reconnect(mut self, trigger: RefetchTrigger) -> Self` | Sets refetch behavior when connectivity returns (default `IfStale`). |
| `refetch_on_window_focus` | `pub fn refetch_on_window_focus(self, trigger: RefetchTrigger) -> Self` | Alias for [`InfiniteQueryOptions::refetch_on_foreground`]. |
| `retry` | `pub fn retry(mut self, policy: RetryPolicy) -> Self` | Sets the retry policy applied to failing page fetches. |
| `stale_time` | `pub fn stale_time(mut self, stale: Duration) -> Self` | Sets how long loaded pages remain fresh before refetch triggers fire. |
| `unbounded_pages` | `pub fn unbounded_pages(mut self) -> Self` | Removes any page cap, keeping all loaded pages in memory (default). |

## Focus & online managers

| Export | Kind | Signature | Summary |
|---|---|---|---|
| `FocusManager` | struct | `pub struct FocusManager` | Reports app foreground state for focus-based refetching. |
| `OnlineManager` | struct | `pub struct OnlineManager` | Tracks and updates global online connectivity state. |
| `focus_manager` | fn | `pub fn focus_manager() -> FocusManager` | Returns the global [`FocusManager`] handle. |
| `online_manager` | fn | `pub fn online_manager() -> OnlineManager` | Returns the global [`OnlineManager`] handle. |

### `FocusManager` methods

| Method | Signature | Summary |
|---|---|---|
| `is_focused` | `pub fn is_focused(&self) -> bool` | Returns `true` when the app lifecycle is not `Lifecycle::Background`. |

### `OnlineManager` methods

| Method | Signature | Summary |
|---|---|---|
| `is_online` | `pub fn is_online(&self) -> bool` | Returns `true` when the client is currently online. |
| `set_online` | `pub fn set_online(&self, online: bool)` | Sets online state and wakes paused waiters when transitioning online. |

## Mutations

| Export | Kind | Signature | Summary |
|---|---|---|---|
| `MutateOptions` | struct | `pub struct MutateOptions<V, T, E>` | Per-call callbacks passed to [`Mutation::mutate_with`]. |
| `Mutation` | struct | `pub struct Mutation<V: 'static, T: 'static, E: 'static = QueryError, C: 'static = ()>` | Reactive handle to a mutation created by [`use_mutation`]. |
| `MutationOptions` | struct | `pub struct MutationOptions<V: 'static, T: 'static, E: 'static = QueryError, C: 'static = ()>` | Retry, scoping, invalidation, and lifecycle options for a mutation. |
| `MutationState` | struct | `pub struct MutationState` | Snapshot of a tracked mutation's status and metadata. |
| `use_mutation` | fn | `pub fn use_mutation<V, T, E, F, Fut>(mutator: F) -> Mutation<V, T, E> where V: Clone + 'static, T: 'static, E: 'static, F: Fn(V, QuerySignal) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static` | Creates a reactive [`Mutation`] with default options. |
| `use_mutation_with` | fn | `pub fn use_mutation_with<V, T, E, F, Fut>(options: MutationOptions<V, T, E>, mutator: F) -> Mutation<V, T, E> where V: Clone + 'static, T: 'static, E: 'static, F: Fn(V, QuerySignal) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static` | Creates a reactive [`Mutation`] configured with `options`. |
| `use_mutation_with_context` | fn | `pub fn use_mutation_with_context<V, T, E, C, F, Fut>(options: MutationOptions<V, T, E, C>, mutator: F) -> Mutation<V, T, E, C> where V: Clone + 'static, T: 'static, E: 'static, C: 'static, F: Fn(V, QuerySignal) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static` | Creates a reactive [`Mutation`] supporting typed `on_mutate` context `C`. |

### `MutateOptions` fields

| Field | Type | Summary |
|---|---|---|
| `on_success` | `Hook2<T, V>` |  |
| `on_error` | `Hook2<E, V>` |  |
| `on_settled` | `Hook<V>` |  |

### `MutateOptions` methods

| Method | Signature | Summary |
|---|---|---|
| `new` | `pub fn new() -> Self` | Creates empty per-call mutation callbacks. |
| `on_error` | `pub fn on_error(mut self, f: impl Fn(&E, &V) + 'static) -> Self` | Registers a callback invoked on failure if this call is still latest and mounted. |
| `on_settled` | `pub fn on_settled(mut self, f: impl Fn(&V) + 'static) -> Self` | Registers a callback invoked when settled if this call is still latest and mounted. |
| `on_success` | `pub fn on_success(mut self, f: impl Fn(&T, &V) + 'static) -> Self` | Registers a callback invoked on success if this call is still latest and mounted. |

### `Mutation` methods

| Method | Signature | Summary |
|---|---|---|
| `context` | `pub fn context(&self) -> Option<C> where C: Clone` | Returns the cloned context produced by `on_mutate` for the latest run. |
| `data` | `pub fn data(&self) -> Option<T> where T: Clone` | Returns the cloned result of the latest successful run. |
| `error` | `pub fn error(&self) -> Option<E> where E: Clone` | Returns the latest error, panicking if `throw_on_error` was enabled. |
| `failure_count` | `pub fn failure_count(&self) -> u32` | Returns the number of failed attempts in the current or latest run. |
| `failure_reason` | `pub fn failure_reason(&self) -> Option<E> where E: Clone` | Returns the most recent attempt error while retrying or after failure. |
| `is_failure` | `pub fn is_failure(&self) -> bool` | Returns `true` when the latest run failed. |
| `is_idle` | `pub fn is_idle(&self) -> bool` | Returns `true` when no mutation has run or after [`Mutation::reset`]. |
| `is_loading` | `pub fn is_loading(&self) -> bool` | Returns `true` while the mutation is loading. |
| `is_paused` | `pub fn is_paused(&self) -> bool` | Returns `true` while waiting for connectivity to resume. |
| `is_pending` | `pub fn is_pending(&self) -> bool` | Alias for [`Mutation::is_loading`]. |
| `is_success` | `pub fn is_success(&self) -> bool` | Returns `true` when the latest run succeeded. |
| `mutate` | `pub fn mutate(&self, variables: V)` | Spawns a fire-and-forget mutation run with `variables`. |
| `mutate_arc` | `pub fn mutate_arc(&self, variables: Arc<V>)` | Unwraps or clones `variables` from an `Arc` and invokes [`Mutation::mutate`]. |
| `mutate_async` | `pub async fn mutate_async(&self, variables: V) -> Option<Result<T, E>> where T: Clone, E: Clone` | Executes the mutation and resolves with its cloned result. |
| `mutate_by_ref` | `pub fn mutate_by_ref(&self, variables: &V)` | Clones `variables` and invokes [`Mutation::mutate`]. |
| `mutate_with` | `pub fn mutate_with(&self, variables: V, options: MutateOptions<V, T, E>)` | Spawns a mutation run with per-call lifecycle callbacks. |
| `reset` | `pub fn reset(&self)` | Cancels active signals and clears stored state, data, error, and context. |
| `status` | `pub fn status(&self) -> MutationStatus` | Returns the reactive [`MutationStatus`] of the latest run. |
| `submitted_at` | `pub fn submitted_at(&self) -> u64` | Returns the Unix timestamp in milliseconds when the latest run started. |
| `variables` | `pub fn variables(&self) -> Option<V> where V: Clone` | Returns the cloned variables passed to the latest run. |

### `MutationOptions` methods

| Method | Signature | Summary |
|---|---|---|
| `gc_time` | `pub fn gc_time(mut self, after: Duration) -> Self` | Sets how long an unmounted idle mutation stays registered (default 300 seconds). |
| `invalidates` | `pub fn invalidates(mut self, prefix: impl Into<QueryKey>) -> Self` | Adds a query key prefix to invalidate after the mutation succeeds. |
| `mutation_key` | `pub fn mutation_key(mut self, key: impl Into<QueryKey>) -> Self` | Assigns a key used for filtering and matching `MutationDefaults`. |
| `network_mode` | `pub fn network_mode(mut self, mode: NetworkMode) -> Self` | Sets offline pause behavior (defaults to `NetworkMode::Online`). |
| `new` | `pub fn new() -> Self` | Creates default options (no retries, `NetworkMode::Online`, 300s `gc_time`). |
| `on_error` | `pub fn on_error(mut self, f: impl Fn(&E, &V) + 'static) -> Self` | Registers a callback invoked with `(error, variables)` after failure. |
| `on_error_ctx` | `pub fn on_error_ctx(mut self, f: impl Fn(&E, &V, &C) + 'static) -> Self` | Registers an error callback that also receives the `on_mutate` context. |
| `on_mutate` | `pub fn on_mutate<C: 'static>(self, f: impl Fn(&V) -> C + 'static) -> MutationOptions<V, T, E, C>` | Sets a callback producing optimistic context once per mutate call, before retries run. |
| `on_settled` | `pub fn on_settled(mut self, f: impl Fn(&V) + 'static) -> Self` | Registers a callback invoked with `variables` after success or failure. |
| `on_settled_ctx` | `pub fn on_settled_ctx(mut self, f: impl Fn(&V, &C) + 'static) -> Self` | Registers a settled callback that also receives the `on_mutate` context. |
| `on_success` | `pub fn on_success(mut self, f: impl Fn(&T, &V) + 'static) -> Self` | Registers a callback invoked with `(data, variables)` after success. |
| `on_success_ctx` | `pub fn on_success_ctx(mut self, f: impl Fn(&T, &V, &C) + 'static) -> Self` | Registers a success callback that also receives the `on_mutate` context. |
| `retry` | `pub fn retry(mut self, policy: RetryPolicy) -> Self` | Sets the retry policy (defaults to `RetryPolicy::no_retries()`). |
| `retry_delay` | `pub fn retry_delay(mut self, delay: impl Fn(u32, &E) -> Duration + 'static) -> Self` | Sets a custom backoff delay function receiving attempt index and error. |
| `scope` | `pub fn scope(mut self, id: impl Into<String>) -> Self` | Serializes concurrent mutations sharing the same scope identifier. |
| `throw_on_error` | `pub fn throw_on_error(mut self) -> Self where E: std::fmt::Debug` | Panics with the debug-formatted error when [`Mutation::error`] sees a failure. |

### `MutationState` fields

| Field | Type | Summary |
|---|---|---|
| `status` | `MutationStatus` |  |
| `is_paused` | `bool` |  |
| `submitted_at` | `u64` |  |
| `failure_count` | `u32` |  |
| `mutation_key` | `Option<QueryKey>` |  |
| `scope` | `Option<String>` |  |

## Options & context

| Export | Kind | Signature | Summary |
|---|---|---|---|
| `MutationDefaults` | struct | `pub struct MutationDefaults` | Default retry, network mode, and retention settings for matching mutation keys. |
| `PageDirection` | enum | `pub enum PageDirection` | Direction of an infinite query page fetch. |
| `QueryConfig` | struct | `pub struct QueryConfig<T: 'static, E: 'static = QueryError>` | Typed query configuration extending [`QueryOptions`] with data and retry hooks. |
| `QueryContext` | struct | `pub struct QueryContext` | Context passed to query and infinite-page fetcher callbacks. |
| `QueryOptions` | struct | `pub struct QueryOptions` | Cache, retry, refetch, and lifecycle options for a query. |

### `MutationDefaults` fields

| Field | Type | Summary |
|---|---|---|
| `retry` | `Option<RetryPolicy>` |  |
| `network_mode` | `Option<NetworkMode>` |  |
| `gc_time` | `Option<Duration>` |  |

### `PageDirection` variants

| Variant | Summary |
|---|---|
| `Next` |  |
| `Previous` |  |

### `QueryConfig` fields

| Field | Type | Summary |
|---|---|---|
| `options` | `QueryOptions` |  |

### `QueryConfig` methods

| Method | Signature | Summary |
|---|---|---|
| `initial_data` | `pub fn initial_data(mut self, initial: impl Fn() -> T + 'static) -> Self` | Seeds cache data synchronously when creating a new entry with no hydrated data. |
| `new` | `pub fn new() -> Self` | Creates a default [`QueryConfig`]. |
| `persist` | `pub fn persist(mut self) -> Self where T: serde::Serialize + serde::de::DeserializeOwned` | Enables JSON serialization so this query participates in cache persistence. ([cfg(feature = "persist")]) |
| `placeholder_data` | `pub fn placeholder_data(mut self, placeholder: impl Fn(Option<&T>) -> Option<T> + 'static) -> Self` | Computes temporary display data while pending, receiving previous key data. |
| `retry_delay` | `pub fn retry_delay(mut self, delay: impl Fn(u32, &E) -> Duration + 'static) -> Self` | Sets a custom backoff delay function receiving attempt index and error. |
| `retry_if` | `pub fn retry_if(mut self, retry: impl Fn(u32, &E) -> bool + 'static) -> Self` | Sets a custom retry predicate that overrides `RetryPolicy::should_retry`. |
| `structural_sharing` | `pub fn structural_sharing(mut self, equal: impl Fn(&T, &T) -> bool + 'static) -> Self` | Suppresses data-version bumps when `equal(old, new)` returns `true`. |
| `throw_on_error` | `pub fn throw_on_error(mut self) -> Self where E: std::fmt::Debug` | Panics with debug-formatted error when reading data or error in settled failure. |

### `QueryContext` fields

| Field | Type | Summary |
|---|---|---|
| `key` | `QueryKey` |  |
| `signal` | `QuerySignal` |  |
| `meta` | `Option<JsonValue>` |  |
| `client` | `crate::client::QueryClient` |  |
| `direction` | `Option<PageDirection>` |  |

### `QueryOptions` fields

| Field | Type | Summary |
|---|---|---|
| `cache` | `CachePolicy` |  |
| `retry` | `RetryPolicy` |  |
| `request` | `RequestPolicy` |  |
| `gc` | `Duration` |  |
| `refetch_interval` | `Option<Duration>` |  |
| `refetch_on_foreground` | `RefetchTrigger` |  |

### `QueryOptions` methods

| Method | Signature | Summary |
|---|---|---|
| `cache` | `pub fn cache(mut self, policy: CachePolicy) -> Self` | Sets the cache freshness policy (defaults to `CachePolicy::default()`, 60s TTL). |
| `enabled` | `pub fn enabled(mut self, when: impl Fn() -> bool + 'static) -> Self` | Sets a reactive predicate controlling whether the query fetches automatically. |
| `gc` | `pub fn gc(mut self, after: Duration) -> Self` | Sets how long unused entries stay in memory (defaults to 300 seconds). |
| `gc_time` | `pub fn gc_time(self, after: Duration) -> Self` | Alias for [`QueryOptions::gc`]. |
| `initial_data_updated_at` | `pub fn initial_data_updated_at(mut self, at_ms: u64) -> Self` | Overrides the timestamp in milliseconds assigned to seeded `initial_data`. |
| `keep_previous_data` | `pub fn keep_previous_data(mut self) -> Self` | Retains the previous key's data as placeholder data while a new key loads. |
| `meta` | `pub fn meta(mut self, meta: JsonValue) -> Self` | Attaches arbitrary JSON metadata passed to the fetcher via [`QueryContext`]. |
| `network_mode` | `pub fn network_mode(mut self, mode: NetworkMode) -> Self` | Sets offline pause behavior (defaults to `NetworkMode::Online`). |
| `new` | `pub fn new() -> Self` | Creates default options (60s `stale_time`, 5m `gc`, `IgnoreWhileLoading`). |
| `refetch_interval` | `pub fn refetch_interval(mut self, every: Duration) -> Self` | Sets a fixed polling interval while the query is enabled. |
| `refetch_interval_fn` | `pub fn refetch_interval_fn(mut self, every: impl Fn() -> Option<Duration> + 'static) -> Self` | Sets a dynamic polling interval callback; returning `None` stops polling. |
| `refetch_interval_in_background` | `pub fn refetch_interval_in_background(mut self, on: bool) -> Self` | Controls whether interval polling continues while the app is unfocused. |
| `refetch_on_foreground` | `pub fn refetch_on_foreground(mut self, trigger: RefetchTrigger) -> Self` | Sets refetch behavior when returning to the foreground (default `IfStale`). |
| `refetch_on_mount` | `pub fn refetch_on_mount(mut self, trigger: RefetchTrigger) -> Self` | Sets refetch behavior when an observer mounts with data (default `IfStale`). |
| `refetch_on_reconnect` | `pub fn refetch_on_reconnect(mut self, trigger: RefetchTrigger) -> Self` | Sets refetch behavior when connectivity returns (default `IfStale`). |
| `refetch_on_window_focus` | `pub fn refetch_on_window_focus(self, trigger: RefetchTrigger) -> Self` | Alias for [`QueryOptions::refetch_on_foreground`]. |
| `request` | `pub fn request(mut self, policy: RequestPolicy) -> Self` | Sets how overlapping fetches are handled (defaults to `IgnoreWhileLoading`). |
| `retry` | `pub fn retry(mut self, policy: RetryPolicy) -> Self` | Sets the retry policy applied after failed attempts. |
| `retry_on_mount` | `pub fn retry_on_mount(mut self, on: bool) -> Self` | Controls whether errored queries without data retry on mount (default `true`). |
| `stale_time` | `pub fn stale_time(self, stale: Duration) -> Self` | Alias for [`QueryOptions::ttl`] setting how long cached data stays fresh. |
| `stale_while_revalidate` | `pub fn stale_while_revalidate(self, ttl: Duration, stale: Duration) -> Self` | Sets a stale-while-revalidate cache policy with fresh window `ttl` and total window `ttl + stale`. |
| `subscribed` | `pub fn subscribed(mut self, on: bool) -> Self` | Controls whether the hook registers as a cache observer (default `true`). |
| `ttl` | `pub fn ttl(self, ttl: Duration) -> Self` | Sets a fixed cache TTL duration. |

## Queries

| Export | Kind | Signature | Summary |
|---|---|---|---|
| `FetchQueryError` | enum | `pub enum FetchQueryError<E>` | Error returned by imperative query fetch methods when failing or cancelled. |
| `Query` | struct | `pub struct Query<T: 'static, E: 'static = QueryError>` | Reactive handle to a cached query returned by the `use_query*` hooks. |
| `use_query` | fn | `pub fn use_query<T, E, F, Fut>(key: impl Into<QueryKey>, fetcher: F) -> Query<T, E> where T: 'static, E: 'static, F: Fn(QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static` | Subscribes to a query with default options (60s `stale_time`, 5m `gc`). |
| `use_query_by` | fn | `pub fn use_query_by<T, E, K, F, Fut>(key: impl Fn() -> K + 'static, options: QueryOptions, fetcher: F) -> Query<T, E> where T: 'static, E: 'static, K: Into<QueryKey>, F: Fn(QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static` | Subscribes to a query whose key is derived reactively from `key`. |
| `use_query_by_config` | fn | `pub fn use_query_by_config<T, E, K, F, Fut>(key: impl Fn() -> K + 'static, config: QueryConfig<T, E>, fetcher: F) -> Query<T, E> where T: 'static, E: 'static, K: Into<QueryKey>, F: Fn(QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static` | Subscribes to a reactive-key query configured with a typed [`QueryConfig`]. |
| `use_query_config` | fn | `pub fn use_query_config<T, E, F, Fut>(key: impl Into<QueryKey>, config: QueryConfig<T, E>, fetcher: F) -> Query<T, E> where T: 'static, E: 'static, F: Fn(QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static` | Subscribes to a query configured with a typed [`QueryConfig`]. |
| `use_query_manual` | fn | `pub fn use_query_manual<T, E, F, Fut>(key: impl Into<QueryKey>, fetcher: F) -> Query<T, E> where T: 'static, E: 'static, F: Fn(QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static` | Registers a query that only fetches when [`Query::refetch`] is called. |
| `use_query_manual_opts` | fn | `pub fn use_query_manual_opts<T, E, F, Fut>(key: impl Into<QueryKey>, options: QueryOptions, fetcher: F) -> Query<T, E> where T: 'static, E: 'static, F: Fn(QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static` | Registers a manual-fetch query configured with [`QueryOptions`]. |
| `use_query_unsignalled` | fn | `pub fn use_query_unsignalled<T, E, F, Fut>(key: impl Into<QueryKey>, fetcher: F) -> Query<T, E> where T: 'static, E: 'static, F: Fn() -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static` | Subscribes to a query using a zero-argument fetcher that ignores [`QueryContext`]. |
| `use_query_unsignalled_opts` | fn | `pub fn use_query_unsignalled_opts<T, E, F, Fut>(key: impl Into<QueryKey>, options: QueryOptions, fetcher: F) -> Query<T, E> where T: 'static, E: 'static, F: Fn() -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static` | Subscribes to a query with [`QueryOptions`] and a zero-argument fetcher. |
| `use_query_with` | fn | `pub fn use_query_with<T, E, F, Fut>(key: impl Into<QueryKey>, options: QueryOptions, fetcher: F) -> Query<T, E> where T: 'static, E: 'static, F: Fn(QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static` | Subscribes to a query configured with [`QueryOptions`]. |
| `use_query_with_policy` | fn | `pub fn use_query_with_policy<T, E, F, Fut>(key: impl Into<QueryKey>, options: QueryOptions, fetcher: F) -> Query<T, E> where T: 'static, E: 'static, F: Fn(QueryContext) -> Fut + 'static, Fut: Future<Output = Result<Fetched<T>, E>> + 'static` | Subscribes to a query whose fetcher returns a per-response [`Fetched`] policy. |

### `FetchQueryError` variants

| Variant | Summary |
|---|---|
| `Failed(E)` |  |
| `Cancelled` |  |

### `Query` methods

| Method | Signature | Summary |
|---|---|---|
| `data` | `pub fn data(&self) -> Option<T> where T: Clone` | Returns cloned current, placeholder, or previous data; panics on error if `throw_on_error`. |
| `data_updated_at` | `pub fn data_updated_at(&self) -> u64` | Returns the Unix timestamp in milliseconds of the last data write. |
| `error` | `pub fn error(&self) -> Option<E> where E: Clone` | Returns the cloned settled error, panicking if `throw_on_error` was enabled. |
| `error_update_count` | `pub fn error_update_count(&self) -> u32` | Returns how many times this entry has settled with an error. |
| `error_updated_at` | `pub fn error_updated_at(&self) -> u64` | Returns the Unix timestamp in milliseconds of the last settled error. |
| `failure_count` | `pub fn failure_count(&self) -> u32` | Returns the number of failed attempts in the current or latest fetch. |
| `failure_reason` | `pub fn failure_reason(&self) -> Option<E> where E: Clone` | Returns the most recent attempt error while retrying or after failure. |
| `fetch_status` | `pub fn fetch_status(&self) -> FetchStatus` | Returns the reactive [`FetchStatus`] (`Fetching`, `Paused`, or `Idle`). |
| `is_enabled` | `pub fn is_enabled(&self) -> bool` | Returns the reactive enabled state of this query observer. |
| `is_error` | `pub fn is_error(&self) -> bool` | Returns `true` when `status_v5()` is `Status::Error`. |
| `is_failure` | `pub fn is_failure(&self) -> bool` | Returns `true` when `status_v5()` is `Status::Error`. |
| `is_fetched` | `pub fn is_fetched(&self) -> bool` | Returns `true` after at least one data write or error update has occurred. |
| `is_fetched_after_mount` | `pub fn is_fetched_after_mount(&self) -> bool` | Alias for [`Query::is_fetched`]. |
| `is_fetching` | `pub fn is_fetching(&self) -> bool` | Returns `true` when `fetch_status()` is `FetchStatus::Fetching`. |
| `is_initial_loading` | `pub fn is_initial_loading(&self) -> bool` | Alias for [`Query::is_loading`]. |
| `is_loading` | `pub fn is_loading(&self) -> bool` | Returns `true` when fetching with no data or settled outcome yet. |
| `is_loading_error` | `pub fn is_loading_error(&self) -> bool` | Returns `true` when in error state with no cached data. |
| `is_paused` | `pub fn is_paused(&self) -> bool` | Returns `true` when `fetch_status()` is `FetchStatus::Paused`. |
| `is_pending` | `pub fn is_pending(&self) -> bool` | Returns `true` when `status_v5()` is `Status::Pending`. |
| `is_placeholder_data` | `pub fn is_placeholder_data(&self) -> bool` | Returns `true` while showing placeholder or previous-key data without own data. |
| `is_refetch_error` | `pub fn is_refetch_error(&self) -> bool` | Returns `true` when a background refetch failed while cached data exists. |
| `is_refetching` | `pub fn is_refetching(&self) -> bool` | Returns `true` when fetching while status is not `Status::Pending`. |
| `is_stale` | `pub fn is_stale(&self) -> bool` | Returns `true` when enabled and the entry is invalidated, empty, or past TTL. |
| `is_success` | `pub fn is_success(&self) -> bool` | Returns `true` when `status_v5()` is `Status::Success`. |
| `key` | `pub fn key(&self) -> QueryKey` | Returns a clone of the currently observed [`QueryKey`]. |
| `last_updated_at_ms` | `pub fn last_updated_at_ms(&self) -> Option<u64>` | Returns the last-updated timestamp in milliseconds from the `QueryResource`. |
| `refetch` | `pub fn refetch(&self)` | Triggers a forced refetch on the currently observed entry. |
| `retry_count` | `pub fn retry_count(&self) -> u32` | Returns the retry counter tracked by the underlying `QueryResource`. |
| `rollback` | `pub fn rollback(&self) -> bool` | Restores the single previous value overwritten by the last successful write or fetch. |
| `select` | `pub fn select<U: PartialEq + 'static>(&self, f: impl Fn(&T) -> U + 'static) -> Memo<Option<U>>` | Returns a memoized projection computed from the query's current data. |
| `set_data` | `pub fn set_data(&self, data: T)` | Writes cached data and clears errors without updating resource status or freshness; use [`QueryClient::set_data`] to update both. |
| `status` | `pub fn status(&self) -> QueryStatus` | Returns the granular `gpui_query::QueryStatus`; see [`Query::status_v5`] for v5. |
| `status_v5` | `pub fn status_v5(&self) -> Status` | Returns the TanStack v5 [`Status`], reporting `Success` when placeholder data shows. |
| `with` | `pub fn with<R>(&self, f: impl FnOnce(Option<&T>) -> R) -> R` | Passes current, placeholder, or previous data to `f`; panics on error if `throw_on_error`. |

## Status types

| Export | Kind | Signature | Summary |
|---|---|---|---|
| `FetchStatus` | enum | `pub enum FetchStatus` | Represents the network activity state of a query. |
| `Status` | enum | `pub enum Status` | Represents the TanStack Query v5 data status of a query. |

### `FetchStatus` variants

| Variant | Summary |
|---|---|
| `Fetching` |  |
| `Paused` |  |
| `Idle` |  |

### `Status` variants

| Variant | Summary |
|---|---|
| `Pending` |  |
| `Error` |  |
| `Success` |  |

## Persistence ([cfg(feature = "persist")])

| Export | Kind | Signature | Summary |
|---|---|---|---|
| `DehydrateOptions` | struct | `pub struct DehydrateOptions` | Predicates selecting which queries and mutations to dehydrate. |
| `DehydratedMutation` | struct | `pub struct DehydratedMutation` | Serialized snapshot of a paused mutation entry. |
| `DehydratedQuery` | struct | `pub struct DehydratedQuery` | Serialized snapshot of a single persisted query entry. |
| `DehydratedState` | struct | `pub struct DehydratedState` | Collection of dehydrated queries and mutations produced by [`dehydrate`]. |
| `HydrateOptions` | struct | `pub struct HydrateOptions` | Options applied when hydrating serialized state into a client. |
| `PersistOptions` | struct | `pub struct PersistOptions` | Expiry and cache-busting settings for storage persistence. |
| `dehydrate` | fn | `pub fn dehydrate(client: &QueryClient) -> DehydratedState` | Dehydrates queries with data and paused mutations using default options. |
| `dehydrate_with` | fn | `pub fn dehydrate_with(client: &QueryClient, options: &DehydrateOptions) -> DehydratedState` | Dehydrates matching queries and mutations from `client` using `options`. |
| `hydrate` | fn | `pub fn hydrate(client: &QueryClient, state: DehydratedState)` | Queues dehydrated queries into `client` using default [`HydrateOptions`]. |
| `hydrate_with` | fn | `pub fn hydrate_with(client: &QueryClient, state: DehydratedState, options: &HydrateOptions)` | Queues dehydrated queries into `client` and applies `options.query_defaults`. |
| `persist_to_storage` | fn | `pub fn persist_to_storage(client: &QueryClient, storage_key: &str) -> Result<(), StorageFull>` | Serializes persistable queries to storage using default [`PersistOptions`]. |
| `persist_to_storage_with` | fn | `pub fn persist_to_storage_with(client: &QueryClient, storage_key: &str, options: &PersistOptions) -> Result<(), StorageFull>` | Serializes persistable queries to storage, returning `Err(StorageFull)` on quota failure. |
| `restore_from_storage` | fn | `pub fn restore_from_storage(client: &QueryClient, storage_key: &str) -> bool` | Restores a stored snapshot using default persist and hydrate options. |
| `restore_from_storage_with` | fn | `pub fn restore_from_storage_with(client: &QueryClient, storage_key: &str, options: &PersistOptions, hydrate_options: &HydrateOptions) -> bool` | Restores a stored snapshot if valid, matching `buster`, and within `max_age`. |
| `use_is_restoring` | fn | `pub fn use_is_restoring() -> Memo<bool>` | Returns a memoized flag for cache restoration; currently always `false` because nothing sets the flag. |

### `DehydrateOptions` fields

| Field | Type | Summary |
|---|---|---|
| `should_dehydrate_query` | `Rc<dyn Fn(&QueryState) -> bool>` |  |
| `should_dehydrate_mutation` | `Rc<dyn Fn(&MutationState) -> bool>` |  |

### `DehydrateOptions` methods

| Method | Signature | Summary |
|---|---|---|
| `new` | `pub fn new() -> Self` | Creates options keeping queries with data and paused mutations. |
| `should_dehydrate_mutation` | `pub fn should_dehydrate_mutation(mut self, f: impl Fn(&MutationState) -> bool + 'static) -> Self` | Sets the predicate deciding whether a mutation is included in dehydration. |
| `should_dehydrate_query` | `pub fn should_dehydrate_query(mut self, f: impl Fn(&QueryState) -> bool + 'static) -> Self` | Sets the predicate deciding whether a query is included in dehydration. |

### `DehydratedMutation` fields

| Field | Type | Summary |
|---|---|---|
| `mutation_key` | `Option<QueryKey>` |  |
| `submitted_at` | `u64` |  |

### `DehydratedQuery` fields

| Field | Type | Summary |
|---|---|---|
| `key` | `QueryKey` |  |
| `value` | `Value` |  |
| `updated_at` | `u64` |  |

### `DehydratedState` fields

| Field | Type | Summary |
|---|---|---|
| `queries` | `Vec<DehydratedQuery>` |  |
| `mutations` | `Vec<DehydratedMutation>` |  |

### `HydrateOptions` fields

| Field | Type | Summary |
|---|---|---|
| `query_defaults` | `Option<QueryOptions>` |  |

### `HydrateOptions` methods

| Method | Signature | Summary |
|---|---|---|
| `new` | `pub fn new() -> Self` | Creates default [`HydrateOptions`] with no query defaults override. |
| `query_defaults` | `pub fn query_defaults(mut self, options: QueryOptions) -> Self` | Sets default [`QueryOptions`] registered for each hydrated query key. |

### `PersistOptions` fields

| Field | Type | Summary |
|---|---|---|
| `max_age` | `Duration` |  |
| `buster` | `String` |  |

### `PersistOptions` methods

| Method | Signature | Summary |
|---|---|---|
| `buster` | `pub fn buster(mut self, buster: impl Into<String>) -> Self` | Sets the version string that must match when restoring from storage. |
| `max_age` | `pub fn max_age(mut self, max_age: Duration) -> Self` | Sets the maximum age before persisted snapshots are discarded. |
| `new` | `pub fn new() -> Self` | Creates options with a 24-hour `max_age` and an empty `buster`. |

## Re-exported from `gpui-query-http` (upstream) ([cfg(feature = "http-cache")])

Upstream re-exports from `gpui-query-http`. See its `docs.rs` page for full signatures and defaults.

- `HttpBackend`
- `HttpCache`
