---
title: Rust API
summary: Every public export in the nsh-query Rust crate.
---

## Client & caches

Covers `src/client.rs` and `src/cache.rs`.

### `query_client`

```text
pub fn query_client() -> QueryClient
```

Returns the `QueryClient` singleton for the current NSH surface, backed by NSH `global::<Store>()` (not shared across separate surfaces or the OS process). `QueryClient` is `Clone + Copy`.

### `QueryClient`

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

### `QueryState`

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

### `QueryType`

Enum with variants `All` (default), `Active` (`observers > 0`), and `Inactive` (`observers == 0`).

### `QueryFilters`

Implements `Clone`, `Default`, `From<&str>`, and `From<QueryKey>`.

| Field | Type | Default |
|---|---|---|
| `query_key` | `Option<QueryKey>` | `None` |
| `exact` | `bool` | `false` |
| `query_type` | `QueryType` | `QueryType::All` |
| `stale` | `Option<bool>` | `None` |
| `fetch_status` | `Option<FetchStatus>` | `None` |
| `predicate` | `Option<Rc<dyn Fn(&QueryKey) -> bool>>` | `None` |

### `MutationFilters`

Implements `Clone`, `Default`, and `From<QueryKey>`.

| Field | Type | Default |
|---|---|---|
| `mutation_key` | `Option<QueryKey>` | `None` |
| `status` | `Option<MutationStatus>` | `None` |

### Matching and key helpers

- `match_query(filters: &QueryFilters, state: &QueryState) -> bool`
- `match_mutation(filters: &MutationFilters, state: &MutationState) -> bool`
- `hash_key(key: &QueryKey) -> String`: formats key parts as a JSON-style bracketed string array such as `["a","b"]`, escaping `"`, `\`, and control characters (such as `\n`, `\r`, `\t`, and `\u00XX`).

### `QueryCache` and `MutationCache`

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

### `CacheEvent`, `MutationCacheEvent`, and `CacheSubscription`

- `CacheEvent` (`#[non_exhaustive]`): `Added(QueryKey)`, `Removed(QueryKey)`.
- `MutationCacheEvent` (`#[non_exhaustive]`): `Added(MutationState)`, `Removed(MutationState)`.
- `CacheSubscription` (`#[must_use]`): call `stop(self)` to unsubscribe.

### `QueryClientConfig`, `QueryCacheCallbacks`, `MutationCacheCallbacks`

All three are `Clone`, `Default`, `#[non_exhaustive]` with `pub` fields, `new()`, and builder methods:
- `QueryClientConfig`: `.query_cache(QueryCacheCallbacks)`, `.mutation_cache(MutationCacheCallbacks)`.
- `QueryCacheCallbacks`: `.on_error(Fn(&QueryState))`, `.on_success(Fn(&QueryState))`, `.on_settled(Fn(&QueryState))`.
- `MutationCacheCallbacks`: `.on_mutate(Fn(&MutationState))`, `.on_error(Fn(&MutationState))`, `.on_success(Fn(&MutationState))`, `.on_settled(Fn(&MutationState))`.

---

## Queries & hooks

Covers `src/query.rs`, `src/hooks.rs`, and `src/infinite.rs`.

### Query hooks

All query hooks return `Query<T, E>` (with `E = QueryError` default type parameter on the struct).

| Function | Signature | Behavior |
|---|---|---|
| `use_query` | `fn use_query<T, E, F, Fut>(key, fetcher) -> Query<T, E>` | Uses `QueryOptions::default()` |
| `use_query_with` | `fn use_query_with<T, E, F, Fut>(key, options: QueryOptions, fetcher) -> Query<T, E>` | Static key with `QueryOptions` |
| `use_query_config` | `fn use_query_config<T, E, F, Fut>(key, config: QueryConfig<T, E>, fetcher) -> Query<T, E>` | Static key with typed `QueryConfig<T, E>` |
| `use_query_by` | `fn use_query_by<T, E, K, F, Fut>(key: Fn() -> K, options: QueryOptions, fetcher) -> Query<T, E>` | Reactive key closure |
| `use_query_by_config` | `fn use_query_by_config<T, E, K, F, Fut>(key: Fn() -> K, config: QueryConfig<T, E>, fetcher) -> Query<T, E>` | Reactive key closure with `QueryConfig<T, E>` |
| `use_query_with_policy` | `fn use_query_with_policy<T, E, F, Fut>(key, options: QueryOptions, fetcher: F) -> Query<T, E>` (`Fut: Future<Output = Result<Fetched<T>, E>>`) | Server-driven `CachePolicy` via `Fetched` |
| `use_query_manual` | `fn use_query_manual<T, E, F, Fut>(key, fetcher) -> Query<T, E>` | Observes key; does not auto-fetch until `refetch()` |
| `use_query_manual_opts` | `fn use_query_manual_opts<T, E, F, Fut>(key, options: QueryOptions, fetcher) -> Query<T, E>` | Manual query with options |
| `use_query_unsignalled` | `fn use_query_unsignalled<T, E, F, Fut>(key, fetcher: Fn() -> Fut) -> Query<T, E>` | Fetcher takes no `QueryContext` |
| `use_query_unsignalled_opts` | `fn use_query_unsignalled_opts<T, E, F, Fut>(key, options: QueryOptions, fetcher: Fn() -> Fut) -> Query<T, E>` | Unsignalled query with options |

### `Query`

`Query<T, E = QueryError>` is `Clone + Copy`. Every read subscribes to its own memo.

- **Data / errors**: `with(&self, f: FnOnce(Option<&T>) -> R) -> R`, `data(&self) -> Option<T>` (`T: Clone`), `error(&self) -> Option<E>` (`E: Clone`; panics with `throw_on_error` when `status_v5() == Error && !fetching`), `select<U: PartialEq>(&self, f: Fn(&T) -> U) -> Memo<Option<U>>`.
- **Status**: `status(&self) -> QueryStatus` (`gpui-query`), `status_v5(&self) -> Status` (TanStack v5; returns `Success` when placeholder data is active), `fetch_status(&self) -> FetchStatus`.
- **Boolean flags**:

| Method | Exact behavior |
|---|---|
| `is_pending(&self) -> bool` | `status_v5() == Status::Pending` (returns `false` when placeholder data is active) |
| `is_fetching(&self) -> bool` | `fetch_status() == FetchStatus::Fetching` |
| `is_success(&self) -> bool` | `status_v5() == Status::Success` (returns `true` when placeholder data is active) |
| `is_failure(&self) -> bool` | `status_v5() == Status::Error` |
| `is_error(&self) -> bool` | `status_v5() == Status::Error` (alias of `is_failure()`) |
| `is_fetched(&self) -> bool` | `data_update_count + error_update_count > 0` |
| `is_fetched_after_mount(&self) -> bool` | Same as `is_fetched()` |
| `is_loading(&self) -> bool` | `is_fetching() && status_v5() == Status::Pending` |
| `is_initial_loading(&self) -> bool` | Same as `is_loading()` |
| `is_loading_error(&self) -> bool` | `is_error() && !has_data` |
| `is_refetch_error(&self) -> bool` | `is_error() && has_data` |
| `is_refetching(&self) -> bool` | `is_fetching() && status_v5() != Status::Pending` |
| `is_paused(&self) -> bool` | `fetch_status() == FetchStatus::Paused` |
| `is_placeholder_data(&self) -> bool` | `true` when placeholder or `keep_previous_data` value is currently displayed |
| `is_stale(&self) -> bool` | `false` when disabled; otherwise `!is_cache_fresh(now_ms())` |
| `is_enabled(&self) -> bool` | Reactive value of `QueryOptions::enabled` (`true` if unset) |
- **Metadata**: `key() -> QueryKey`, `retry_count() -> u32`, `last_updated_at_ms() -> Option<u64>`, `data_updated_at() -> u64`, `error_updated_at() -> u64`, `failure_count() -> u32`, `failure_reason() -> Option<E>` (`E: Clone`), `error_update_count() -> u32`.
- **Actions**: `refetch(&self)` (forced load), `set_data(&self, data: T)`, `rollback(&self) -> bool`.

### `FetchQueryError`

```text
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FetchQueryError<E> {
    Failed(E),
    Cancelled,
}
```

Returned by `QueryClient::fetch_query`, `fetch_query_with_policy`, `query`, `query_selected`, `ensure_query_data`, `fetch_infinite_query`, `infinite_query`, and `ensure_infinite_query_data`.

### Parallel, select, prefetch, and observer hooks

| Function | Signature |
|---|---|
| `use_queries` | `fn use_queries<T, E, K, F, Fut>(queries: Vec<(K, QueryOptions)>, fetcher: F) -> Vec<Query<T, E>>` |
| `use_queries_combined` | `fn use_queries_combined<T, E, K, F, Fut, R: PartialEq>(queries, fetcher, combine: Fn(&[Query<T, E>]) -> R) -> Memo<R>` |
| `use_query_select` | `fn use_query_select<T, E, U: PartialEq, F, Fut>(key, options: QueryOptions, fetcher, select: Fn(&T) -> U) -> Memo<Option<U>>` |
| `use_prefetch_query` | `fn use_prefetch_query<T, E, F, Fut>(key, options: QueryOptions, fetcher)` |
| `use_prefetch_infinite_query` | `fn use_prefetch_infinite_query<P: Clone, T, E, F, Fut>(key, options: InfiniteQueryOptions<P, T>, fetch_page)` |
| `use_is_fetching` | `fn use_is_fetching(filters: impl Into<QueryFilters>) -> Memo<usize>` |
| `use_is_mutating` | `fn use_is_mutating(filters: impl Into<MutationFilters>) -> Memo<usize>` |
| `use_mutation_state` | `fn use_mutation_state<R: PartialEq>(filters: impl Into<MutationFilters>, select: Fn(&MutationState) -> R) -> Memo<Vec<R>>` |

### `QueryErrorResetBoundary` and `use_query_error_reset_boundary`

- `use_query_error_reset_boundary() -> QueryErrorResetBoundary`
- `QueryErrorResetBoundary::reset(&self)`: refetches every query currently in `Status::Error`.

### Infinite queries

### `use_infinite_query`

```text
pub fn use_infinite_query<P: Clone, T, E, F, Fut>(
    key: impl Into<QueryKey>,
    options: InfiniteQueryOptions<P, T>,
    fetch_page: F, // F: Fn(P, QueryContext) -> Fut, Fut: Future<Output = Result<T, E>>
) -> InfiniteQuery<P, T, E>
```

Starts fetching the first page immediately when `page_count() == 0`. Uses a fixed 300-second `gc`. Not persisted by `persist_to_storage`.

Pages older than `stale_time` reload on remount, on return from the background, and on reconnect. Page loads pause while offline (see `network_mode`).

### `InfiniteQueryOptions`

- `new(initial: P, get_next: impl Fn(&T) -> Option<P> + 'static) -> Self`
- `meta(self, meta: JsonValue) -> Self`
- `get_previous(self, f: impl Fn(&T) -> Option<P> + 'static) -> Self`
- `max_pages(self, max: usize) -> Self` (default: `None`, unbounded)
- `unbounded_pages(self) -> Self`
- `retry(self, policy: RetryPolicy) -> Self` (default: `RetryPolicy::default()`)
- `stale_time(self, stale: Duration) -> Self` (default: 60 s)
- `refetch_on_mount`, `refetch_on_foreground` / `refetch_on_window_focus`, `refetch_on_reconnect` `(self, trigger: RefetchTrigger) -> Self` (default: `IfStale`)
- `network_mode(self, mode: NetworkMode) -> Self` (default: `NetworkMode::Online`)

### `InfiniteQuery`

`InfiniteQuery<P, T, E = QueryError>` is `Clone + Copy`. All methods require `P: Clone`.

- Reads: `pages(&self) -> Vec<Arc<T>>`, `page_count(&self) -> usize`, `page_params(&self) -> Vec<P>`, `has_next_page() -> bool`, `has_previous_page() -> bool`, `is_fetching_next_page() -> bool`, `is_fetching_previous_page() -> bool`, `is_fetch_next_page_error() -> bool`, `is_fetch_previous_page_error() -> bool`, `data_updated_at() -> u64`, `is_fetching() -> bool` (running and not paused), `is_paused() -> bool` (waiting for the network), `status() -> QueryStatus`, `is_pending() -> bool` (`page_count == 0 && matches!(status, Idle | LoadingEmpty)`), `error(&self) -> Option<E>` (`E: Clone`).
- Actions: `fetch_next_page(&self)`, `fetch_previous_page(&self)`, `refetch(&self)` (reloads every loaded page in order), `reset(&self)` (clears pages and reloads from `initial`).

---

## Mutations

Covers `src/mutation.rs` and `MutationDefaults` from `src/options.rs`.

### Mutation hooks

| Function | Signature |
|---|---|
| `use_mutation` | `fn use_mutation<V: Clone, T, E, F, Fut>(mutator: F) -> Mutation<V, T, E>` |
| `use_mutation_with` | `fn use_mutation_with<V: Clone, T, E, F, Fut>(options: MutationOptions<V, T, E>, mutator: F) -> Mutation<V, T, E>` |
| `use_mutation_with_context` | `fn use_mutation_with_context<V: Clone, T, E, C, F, Fut>(options: MutationOptions<V, T, E, C>, mutator: F) -> Mutation<V, T, E, C>` |

The `mutator` signature is `Fn(V, QuerySignal) -> Fut` returning `Result<T, E>`.

If `mutation_key` matches a prefix registered via `QueryClient::set_mutation_defaults`, defaults apply for `retry`, `network_mode`, and `gc_time` only when the corresponding builder was not explicitly called on `MutationOptions`.

### `MutationOptions`

`MutationOptions<V, T, E = QueryError, C = ()>` has `new()` and `Default` only when `C = ()`:

| Builder | Type | Default |
|---|---|---|
| `on_mutate` | `Fn(&V) -> C` (changes `C` from `()` and clears prior `*_ctx` hooks) | `None` |
| `retry` | `RetryPolicy` | `RetryPolicy::no_retries()` |
| `retry_delay` | `Fn(u32, &E) -> Duration` | `None` (uses `RetryPolicy`) |
| `throw_on_error` | `()` (requires `E: Debug`) | `None` |
| `network_mode` | `NetworkMode` | `NetworkMode::Online` |
| `gc_time` | `Duration` | `Duration::from_secs(300)` |
| `mutation_key` | `impl Into<QueryKey>` | `None` |
| `scope` | `impl Into<String>` | `None` |
| `invalidates` | `impl Into<QueryKey>` (repeatable) | empty (runs only on `Ok`; use `on_settled` to invalidate on both success and failure) |
| `on_success` / `on_success_ctx` | `Fn(&T, &V)` / `Fn(&T, &V, &C)` | `None` |
| `on_error` / `on_error_ctx` | `Fn(&E, &V)` / `Fn(&E, &V, &C)` | `None` |
| `on_settled` / `on_settled_ctx` | `Fn(&V)` / `Fn(&V, &C)` | `None` |

Call `on_mutate` before any `*_ctx` builder.

### `MutateOptions`

`#[non_exhaustive]` per-call callbacks passed to `Mutation::mutate_with`:
- `new()` / `Default`
- `on_success(Fn(&T, &V))`
- `on_error(Fn(&E, &V))`
- `on_settled(Fn(&V))`

Per-call callbacks run only for the latest call and only while the component is still mounted. `MutationOptions` callbacks and `.invalidates(...)` run for every call, also when a newer call has started.

### `Mutation`

`Mutation<V, T, E = QueryError, C = ()>` is `Clone + Copy`. All methods require `V: Clone`.

- Actions:
  - `mutate(&self, variables: V)` (a newer call takes over the handle's state; the older call still runs its `MutationOptions` callbacks and `.invalidates(...)`)
  - `mutate_by_ref(&self, variables: &V)` (clones once)
  - `mutate_arc(&self, variables: Arc<V>)` (avoids cloning if uniquely owned)
  - `mutate_with(&self, variables: V, options: MutateOptions<V, T, E>)`
  - `async fn mutate_async(&self, variables: V) -> Option<Result<T, E>>` (requires `T: Clone, E: Clone`; always returns `Some(...)`)
  - `reset(&self)`
- Reads:
  - `status(&self) -> MutationStatus`
  - `is_loading(&self) -> bool`, `is_pending(&self) -> bool` (alias of `is_loading()`)
  - `is_idle(&self) -> bool`, `is_success(&self) -> bool`, `is_failure(&self) -> bool`, `is_paused(&self) -> bool`
  - `data(&self) -> Option<T>` (`T: Clone`)
  - `error(&self) -> Option<E>` (`E: Clone`; panics if `throw_on_error` is set and an error exists)
  - `failure_count(&self) -> u32`, `failure_reason(&self) -> Option<E>` (`E: Clone`)
  - `submitted_at(&self) -> u64`, `context(&self) -> Option<C>` (`C: Clone`), `variables(&self) -> Option<V>` (`V: Clone`)

### `MutationState`

Fields: `status: MutationStatus`, `is_paused: bool`, `submitted_at: u64`, `failure_count: u32`, `mutation_key: Option<QueryKey>`, `scope: Option<String>`.

### `MutationDefaults`

Fields (all `Option`, `Default` is `None`):
- `retry: Option<RetryPolicy>`
- `network_mode: Option<NetworkMode>`
- `gc_time: Option<Duration>`

---

## Options & types

Covers `src/options.rs`, `src/status.rs`, and the `gpui_query` re-exports in `src/lib.rs`.

### `QueryOptions`

Untyped options struct (`Clone`, `Default`, `new()`). The defaults in this table are `QueryOptions`'s own. Two types have a different `Default` of their own: `RefetchTrigger::default()` is `Always` and `RequestPolicy::default()` is `LatestWins`.

| Builder / Field | Type | Default |
|---|---|---|
| `cache` (pub field) | `CachePolicy` | `CachePolicy::default()` (60 s TTL) |
| `ttl` / `stale_time` | `Duration` | 60 s |
| `stale_while_revalidate(ttl, stale)` | `(Duration, Duration)` | sets `CachePolicy::StaleWhileRevalidate` |
| `retry` (pub field) | `RetryPolicy` | `RetryPolicy::default()`: 3 retries after 1 s, 2 s, and 4 s |
| `request` (pub field) | `RequestPolicy` | `RequestPolicy::IgnoreWhileLoading` |
| `gc` (pub field) / `gc_time` | `Duration` | `Duration::from_secs(300)` |
| `refetch_interval` (pub field `Option<Duration>`) | builder takes `Duration` | `None` |
| `refetch_interval_fn` | `Fn() -> Option<Duration>` | `None` |
| `refetch_interval_in_background` | `bool` | `false` |
| `refetch_on_foreground` (pub field) / `refetch_on_window_focus` | `RefetchTrigger` | `RefetchTrigger::IfStale` |
| `refetch_on_mount` | `RefetchTrigger` | `RefetchTrigger::IfStale` |
| `refetch_on_reconnect` | `RefetchTrigger` | `RefetchTrigger::IfStale` |
| `retry_on_mount` | `bool` | `true` |
| `network_mode` | `NetworkMode` | `NetworkMode::Online` |
| `initial_data_updated_at` (private field `Option<u64>`) | builder takes `u64` (Unix ms) | `None` |
| `keep_previous_data()` | sets `true` | `false` |
| `subscribed` | `bool` | `true` |
| `meta` (private field `Option<JsonValue>`) | builder takes `JsonValue` | `None` |
| `enabled` | `Fn() -> bool` | `None` (treated as `true`) |

Note: explicitly set options override client and prefix defaults, including when set back to a built-in default.

### `QueryConfig`

Typed options wrapper `QueryConfig<T, E = QueryError>` (`Clone`, `Default`, `new()`, `From<QueryOptions>`):

- Pub field: `options: QueryOptions`.
- `retry_if(Fn(u32, &E) -> bool)` — receives the 0-based failure attempt index (`failure_count - 1`) and **replaces** `RetryPolicy`'s retry count limit entirely; always check the count yourself (e.g. `attempt < max_retries`) or retries will continue indefinitely.
- `retry_delay(Fn(u32, &E) -> Duration)`
- `initial_data(Fn() -> T)`
- `placeholder_data(Fn(Option<&T>) -> Option<T>)`
- `structural_sharing(Fn(&T, &T) -> bool)`
- `throw_on_error()` (requires `E: Debug`; panics when reading errored state, so catching it requires unwinding rather than `panic = "abort"`)
- `persist()` (requires `#[cfg(feature = "persist")]` and `T: Serialize + DeserializeOwned`)

### `QueryContext` and `PageDirection`

`QueryContext` (`Clone`, `Debug`):
- `key: QueryKey`
- `signal: QuerySignal`
- `meta: Option<JsonValue>`
- `client: QueryClient`
- `direction: Option<PageDirection>` (`None` for normal queries; `Some(Next)` or `Some(Previous)` for infinite queries)

`PageDirection` (`Clone`, `Copy`, `Debug`, `PartialEq`, `Eq`): `Next`, `Previous`.

### `Status` and `FetchStatus`

- `Status`: `Pending` (default), `Error`, `Success`.
- `FetchStatus`: `Fetching`, `Paused`, `Idle` (default).

### Re-exported from `gpui-query` (0.3.1, `core` feature)

These types come directly from `gpui-query` and are re-exported at the root of `nsh_query`. Refer to `gpui-query` 0.3.1 docs for any extra methods not exercised in this repo.

| Export | Usage proven in `nsh-query` tests/src |
|---|---|
| `CachePolicy` | `NoCache`, `Ttl { ttl_ms }`, `StaleWhileRevalidate { ttl_ms, stale_ms }`, `default()` (60 s TTL) |
| `Fetched` | `Fetched::new(data)`, `Fetched::with_policy(data, cache_policy)` (its `meta` field is not read by `nsh-query`) |
| `MutationStatus` | `Idle`, `Loading`, `Success`, `Failure` |
| `NetworkMode` | `Online` (default), `OfflineFirst`, `Always` |
| `QueryError` | Default error type `E` on `Query`, `QueryConfig`, `Mutation`, `MutationOptions`, and `InfiniteQuery`, and the error type of `QueryClient::data_of` / `set_data_of`. See [QueryError](#queryerror). |
| `QueryErrorKind` | `Cancelled`, `Response`, `Transport`, `Unknown` |
| `QueryKey` | `QueryKey::new(...)`, `From<&str>`, `From<[&str; N]>`, `From<String>`, `From<Vec<&str>>`, `From<Vec<String>>`, `parts()`, `starts_with()`, `to_path()` |
| `QuerySignal` | Cancellation handle passed via `QueryContext::signal` and mutation closure (`is_cancelled()`) |
| `QueryStatus` | Returned by `Query::status()`, `InfiniteQuery::status()`, and `QueryDiagnostic::status` (`Idle`, `LoadingEmpty`, `Success`, etc.) |
| `RefetchTrigger` | `IfStale`, `Always` (the type's `Default`), `Never` |
| `RequestPolicy` | `IgnoreWhileLoading`, `LatestWins` (the type's `Default`) |
| `RetryPolicy` | See [RetryPolicy](#retrypolicy). |

### `QueryError`

A ready-made error type. `nsh-query` never creates one for you. Your fetcher returns it, or your own error type.

- Build it with `QueryError::transport(message)`, `response(message)`, `cancelled(message)`, `unknown(message)`, or `new(kind, message)`. `From<String>` and `From<&str>` give `Unknown`.
- `kind()` and `message()` read it. It prints as `response error: not found`.
- Messages are kept as written. `sanitized()` returns a copy with connection strings, bearer tokens, file paths, emails, and long hex runs redacted, and long messages cut. Use it before you log or show a server's text.

### `RetryPolicy`

| Value | Retries | Delay |
|---|---|---|
| `RetryPolicy::default()` | 3 | 1 s, doubling, at most 30 s |
| `RetryPolicy::new(n)` | `n` | 1 s each |
| `RetryPolicy::no_retries()` | 0 | none |

`with_delay(ms)`, `with_exponential_backoff()`, and `with_max_delay(ms)` change the delay. The maximum applies only with exponential backoff.

---

## Managers, persist & diagnostics

Covers `src/managers.rs`, `src/persist.rs` (`persist` feature), `src/diagnostics.rs`, and `gpui_query_http` re-exports (`http-cache` feature).

### Managers (`src/managers.rs`)

- `focus_manager() -> FocusManager`: returns `FocusManager`.
- `FocusManager::is_focused(&self) -> bool`: returns `lifecycle() != Lifecycle::Background`.
- `online_manager() -> OnlineManager`: returns `OnlineManager`.
- `OnlineManager::is_online(&self) -> bool`: starts `true`.
- `OnlineManager::set_online(&self, online: bool)`: updates connectivity and wakes online waiters when switching to `true`.

### Diagnostics (`src/diagnostics.rs`)

- `use_diagnostics() -> Memo<ClientDiagnostic>`: reactive snapshot driven by `client.activity()`.
- `QueryClient::diagnostics(&self) -> ClientDiagnostic`: point-in-time snapshot.
- `ClientDiagnostic` (`#[non_exhaustive]`): `query_count: usize`, `mutation_count: usize`, `queries: Vec<QueryDiagnostic>`, `mutations: Vec<MutationDiagnostic>`. Queries are sorted by `key`.
- `QueryDiagnostic` (`#[non_exhaustive]`): `key: String`, `status: QueryStatus`, `cache_policy: String`, `cache_age_ms: Option<u64>`, `cache_hits: u64`, `retry_count: u32`.
- `MutationDiagnostic` (`#[non_exhaustive]`): `key: Option<String>`, `status: MutationStatus`, `retry_count: u32`.

### Persistence (`#[cfg(feature = "persist")]`, `src/persist.rs`)

### Functions

| Function | Signature | Defaults | Behavior & return / errors |
|---|---|---|---|
| `dehydrate` | `fn dehydrate(client: &QueryClient) -> DehydratedState` | `DehydrateOptions::default()` (queries that have data; `is_paused` for mutations) | Shorthand for `dehydrate_with`. Returns `DehydratedState` containing serializable queries configured with `QueryConfig::persist()` and matching mutations. |
| `dehydrate_with` | `fn dehydrate_with(client: &QueryClient, options: &DehydrateOptions) -> DehydratedState` | Caller-supplied `DehydrateOptions` | Filters queries by `should_dehydrate_query` and mutations by `should_dehydrate_mutation`. Unopened and garbage-collected persisted entries are included. Initial-load errors have no data and are omitted. A failed refetch keeps its last good data. Infinite queries always return `None`. |
| `hydrate` | `fn hydrate(client: &QueryClient, state: DehydratedState)` | `HydrateOptions::default()` | Shorthand for `hydrate_with`. Queues dehydrated queries for restoration when opened with `QueryConfig::persist()`. |
| `hydrate_with` | `fn hydrate_with(client: &QueryClient, state: DehydratedState, options: &HydrateOptions)` | Caller-supplied `HydrateOptions` | Applies `options.query_defaults` per query key if set, then queues each query into the hydrated buffer (replacing any prior entry for that key). Ignores `state.mutations`. |
| `persist_to_storage` | `fn persist_to_storage(client: &QueryClient, storage_key: &str) -> Result<(), StorageFull>` | `PersistOptions::default()` (`max_age`: 24 h, `buster`: `""`) | Shorthand for `persist_to_storage_with`. Returns `Err(StorageFull)` if `Storage::set_item` reports storage is full. |
| `persist_to_storage_with` | `fn persist_to_storage_with(client: &QueryClient, storage_key: &str, options: &PersistOptions) -> Result<(), StorageFull>` | Caller-supplied `PersistOptions` | Dehydrates `client` with default `DehydrateOptions`, wraps queries with `buster` and current `timestamp` (Unix ms), and writes JSON to `Storage::set_item`. Entries without data in memory (unopened or garbage-collected) are written while they are younger than `max_age`. Returns `Err(StorageFull)` on quota failure. |
| `restore_from_storage` | `fn restore_from_storage(client: &QueryClient, storage_key: &str) -> bool` | `PersistOptions::default()`, `HydrateOptions::default()` | Shorthand for `restore_from_storage_with`. Returns `false` if missing, invalid, busted, or expired; `true` once queued. |
| `restore_from_storage_with` | `fn restore_from_storage_with(client: &QueryClient, storage_key: &str, options: &PersistOptions, hydrate_options: &HydrateOptions) -> bool` | Caller-supplied `PersistOptions` and `HydrateOptions` | Reads `Storage::get_item(storage_key)`, verifies JSON shape, matching `buster`, and `now_ms() - timestamp <= max_age`, skips items whose `key` fails to deserialize, and calls `hydrate_with`. Returns `false` without throwing on missing/malformed/busted/expired payloads. |
| `use_is_restoring` | `fn use_is_restoring() -> Memo<bool>` | — | Reactive memo reading the client's restoring signal (always `false` in practice; restores are synchronous). |

### Types

- `DehydratedQuery`: `key: QueryKey`, `value: serde_json::Value`, `updated_at: u64`.
- `DehydratedMutation`: `mutation_key: Option<QueryKey>`, `submitted_at: u64`. (Listed only; `hydrate_with` does not restore mutations.)
- `DehydratedState`: `queries: Vec<DehydratedQuery>`, `mutations: Vec<DehydratedMutation>`.
- `DehydrateOptions` (`#[non_exhaustive]`, `pub` fields):
  - `new()` / `Default`
  - `should_dehydrate_query(Fn(&QueryState) -> bool)` (default: `state.has_data`)
  - `should_dehydrate_mutation(Fn(&MutationState) -> bool)` (default: `state.is_paused`)
- `HydrateOptions` (`#[non_exhaustive]`, `pub` fields):
  - `new()` / `Default`
  - `query_defaults(QueryOptions)`
- `PersistOptions` (`#[non_exhaustive]`, `pub` fields):
  - `new()` / `Default`
  - `max_age(Duration)` (default: 24 hours)
  - `buster(impl Into<String>)` (default: `""`)

Only queries built with `QueryConfig::persist()` are included in `dehydrate`. Unopened and garbage-collected persisted entries stay in the saved state. Entries that never loaded are omitted. Infinite queries always return `None` from `dehydrate`.

### HTTP Cache (`#[cfg(feature = "http-cache")]`)

Re-exported from `gpui-query-http` 0.1 (see [HTTP caching guide](/query/latest/docs/guides/persistence/)):

- `HttpBackend`: trait with `type Error` and `fn fetch(&self, url: &str, conditionals: Conditionals) -> impl Future<Output = Result<BackendResponse, Self::Error>>`.
- `HttpCache`: constructed via `HttpCache::new(backend)`; `cache.fetch(url)` returns `(Bytes, CachePolicy, meta)` on success.
