---
title: Options, Status & Core Types
summary: QueryOptions, QueryConfig, QueryContext, PageDirection, Status, FetchStatus, and gpui-query re-exports.
---

Covers `src/options.rs`, `src/status.rs`, and the `gpui_query` re-exports in `src/lib.rs`.

## `QueryOptions`

Untyped options struct (`Clone`, `Default`, `new()`). The defaults in this table are `QueryOptions`'s own defaults, not necessarily the inner `gpui-query` enum's `Default`.

| Builder / Field | Type | Default |
|---|---|---|
| `cache` (pub field) | `CachePolicy` | `CachePolicy::default()` (60 s TTL) |
| `ttl` / `stale_time` | `Duration` | 60 s |
| `stale_while_revalidate(ttl, stale)` | `(Duration, Duration)` | sets `CachePolicy::StaleWhileRevalidate` |
| `retry` (pub field) | `RetryPolicy` | `RetryPolicy::default()` (from `gpui-query` 0.3.1) |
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

Note: `QueryOptions::over` tracks fields set explicitly on the overriding options, so explicit built-in defaults override non-default client and prefix defaults.

## `QueryConfig`

Typed options wrapper `QueryConfig<T, E = QueryError>` (`Clone`, `Default`, `new()`, `From<QueryOptions>`):

- Pub field: `options: QueryOptions`.
- `retry_if(Fn(u32, &E) -> bool)` — receives the 0-based failure attempt index (`failure_count - 1`) and **replaces** `RetryPolicy`'s retry count limit entirely; always check the count yourself (e.g. `attempt < max_retries`) or retries will continue indefinitely.
- `retry_delay(Fn(u32, &E) -> Duration)`
- `initial_data(Fn() -> T)`
- `placeholder_data(Fn(Option<&T>) -> Option<T>)`
- `structural_sharing(Fn(&T, &T) -> bool)`
- `throw_on_error()` (requires `E: Debug`; panics when reading errored state, so catching it requires unwinding rather than `panic = "abort"`)
- `persist()` (requires `#[cfg(feature = "persist")]` and `T: Serialize + DeserializeOwned`)

## `QueryContext` and `PageDirection`

`QueryContext` (`Clone`, `Debug`):
- `key: QueryKey`
- `signal: QuerySignal`
- `meta: Option<JsonValue>`
- `client: QueryClient`
- `direction: Option<PageDirection>` (`None` for normal queries; `Some(Next)` or `Some(Previous)` for infinite queries)

`PageDirection` (`Clone`, `Copy`, `Debug`, `PartialEq`, `Eq`): `Next`, `Previous`.

## `Status` and `FetchStatus`

- `Status`: `Pending` (default), `Error`, `Success`.
- `FetchStatus`: `Fetching`, `Paused`, `Idle` (default).

## Re-exported from `gpui-query` (0.3.1, `core` feature)

These types come directly from `gpui-query` and are re-exported at the root of `nsh_query`. Refer to `gpui-query` 0.3.1 docs for any extra methods not exercised in this repo.

| Export | Usage proven in `nsh-query` tests/src |
|---|---|
| `CachePolicy` | `NoCache`, `Ttl { ttl_ms }`, `StaleWhileRevalidate { ttl_ms, stale_ms }`, `default()` (60 s TTL) |
| `Fetched` | `Fetched::new(data)`, `Fetched::with_policy(data, cache_policy)` (its `meta` field is not read by `nsh-query`) |
| `MutationStatus` | `Idle`, `Loading`, `Success`, `Failure` |
| `NetworkMode` | `Online` (default), `OfflineFirst`, `Always` |
| `QueryError` | Default error type parameter `E` on `Query`, `QueryConfig`, `Mutation`, `MutationOptions`, and `InfiniteQuery`, and the fixed error type for `QueryClient::data_of` / `set_data_of`. Re-exported directly from `gpui-query` 0.3.1; see upstream docs for its fields and constructors. |
| `QueryErrorKind` | Error classification enum re-exported from `gpui-query` 0.3.1. `nsh-query` does not inspect or match on its variants directly; see `gpui-query` 0.3.1 docs for its variant list. |
| `QueryKey` | `QueryKey::new(...)`, `From<&str>`, `From<[&str; N]>`, `From<String>`, `From<Vec<&str>>`, `From<Vec<String>>`, `parts()`, `starts_with()`, `to_path()` |
| `QuerySignal` | Cancellation handle passed via `QueryContext::signal` and mutation closure (`is_cancelled()`) |
| `QueryStatus` | Returned by `Query::status()`, `InfiniteQuery::status()`, and `QueryDiagnostic::status` (`Idle`, `LoadingEmpty`, `Success`, etc.) |
| `RefetchTrigger` | `IfStale` (default), `Always`, `Never` |
| `RequestPolicy` | `IgnoreWhileLoading` (default), `LatestWins` |
| `RetryPolicy` | `RetryPolicy::default()` (defined by `gpui-query` 0.3.1), `RetryPolicy::no_retries()`, `RetryPolicy::new(max_retries).with_delay(ms)`, `should_retry`, `delay_for_attempt` |
