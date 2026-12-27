---
title: Queries, Infinite Queries & Hooks
summary: Query, FetchQueryError, query hooks, parallel hooks, prefetch hooks, cache observer hooks, error reset boundary, and infinite queries.
---

Covers `src/query.rs`, `src/hooks.rs`, and `src/infinite.rs`.

## Query hooks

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

## `Query`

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

## `FetchQueryError`

```text
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FetchQueryError<E> {
    Failed(E),
    Cancelled,
}
```

Returned by `QueryClient::fetch_query`, `fetch_query_with_policy`, `query`, `query_selected`, `ensure_query_data`, `fetch_infinite_query`, `infinite_query`, and `ensure_infinite_query_data`.

## Parallel, select, prefetch, and observer hooks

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

## `QueryErrorResetBoundary` and `use_query_error_reset_boundary`

- `use_query_error_reset_boundary() -> QueryErrorResetBoundary`
- `QueryErrorResetBoundary::reset(&self)`: refetches every query currently in `Status::Error`.

## Infinite queries

### `use_infinite_query`

```text
pub fn use_infinite_query<P: Clone, T, E, F, Fut>(
    key: impl Into<QueryKey>,
    options: InfiniteQueryOptions<P, T>,
    fetch_page: F, // F: Fn(P, QueryContext) -> Fut, Fut: Future<Output = Result<T, E>>
) -> InfiniteQuery<P, T, E>
```

Starts fetching the first page immediately when `page_count() == 0`. Uses a fixed 300-second `gc` and `CachePolicy::NoCache`. Not persisted by `persist_to_storage`.

Rust infinite queries do **not** automatically refresh on focus, reconnect, or remount when pages already exist, and do **not** pause while offline.

### `InfiniteQueryOptions`

- `new(initial: P, get_next: impl Fn(&T) -> Option<P> + 'static) -> Self`
- `meta(self, meta: JsonValue) -> Self`
- `get_previous(self, f: impl Fn(&T) -> Option<P> + 'static) -> Self`
- `max_pages(self, max: usize) -> Self` (default: `None`, unbounded)
- `unbounded_pages(self) -> Self`
- `retry(self, policy: RetryPolicy) -> Self` (default: `RetryPolicy::default()`)

### `InfiniteQuery`

`InfiniteQuery<P, T, E = QueryError>` is `Clone + Copy`. All methods require `P: Clone`.

- Reads: `pages(&self) -> Vec<Arc<T>>`, `page_count(&self) -> usize`, `page_params(&self) -> Vec<P>`, `has_next_page() -> bool`, `has_previous_page() -> bool`, `is_fetching_next_page() -> bool`, `is_fetching_previous_page() -> bool`, `is_fetch_next_page_error() -> bool`, `is_fetch_previous_page_error() -> bool`, `data_updated_at() -> u64`, `status() -> QueryStatus`, `is_pending() -> bool` (`page_count == 0 && matches!(core_status, Idle | LoadingEmpty)`), `error(&self) -> Option<E>` (`E: Clone`).
- Actions: `fetch_next_page(&self)`, `fetch_previous_page(&self)`, `refetch(&self)` (reloads every loaded page in order), `reset(&self)` (clears pages and reloads from `initial`).
