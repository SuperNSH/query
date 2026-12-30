---
title: Rust API
summary: Every hook, method, option, and type that Rust apps use from the nsh_query crate.
kind: api
---

Import every item with its own heading from `nsh_query`. Some signatures also use [types from other crates](#types-from-other-crates). For TSX, see the [TSX API](/query/latest/docs/api/tsx/).

The examples leave out imports. In them, `fetch_todos`, `fetch_todo`, `fetch_page`, and `save_todo` are your own async functions. `TodoPage` is your own type with the fields `items` and `next`.

A hook is *mounted* while the component that called it is on screen. A *fetcher* is your async function that loads the data.

Call hooks, the client, and the managers only from components, event handlers, and `spawn` tasks. On another thread, they panic. A value from a hook, such as `Query`, can also panic after its component is gone.

In signatures, `T` is your data type and `E` is your error type. Method tables leave out the word `pub`.

## Find what you need

| Task | Start with |
|---|---|
| [Load data](#load-data) | `use_query` |
| [Set query options](#set-query-options) | `QueryOptions` |
| [Load lists page by page](#load-lists-page-by-page) | `use_infinite_query` |
| [Change data](#change-data) | `use_mutation` |
| [Read and change the cache](#read-and-change-the-cache) | `query_client` |
| [Load data early](#load-data-early) | `use_prefetch_query` |
| [Handle errors](#handle-errors) | `FetchQueryError` |
| [Watch activity](#watch-activity) | `use_is_fetching` |
| [React to every query and mutation](#react-to-every-query-and-mutation) | `QueryClientConfig` |
| [Follow the connection and the app state](#follow-the-connection-and-the-app-state) | `online_manager` |
| [Keep data after a restart](#keep-data-after-a-restart) | `persist_to_storage` |
| [Follow HTTP cache headers](#follow-http-cache-headers) | `HttpCache` |

## Load data

### `use_query`

Loads data for a key and caches it, with default options.

**Signature:** `pub fn use_query<T, E, F, Fut>(key: impl Into<QueryKey>, fetcher: F) -> Query<T, E> where T: 'static, E: 'static, F: Fn(QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static`

**Example**

<!-- sample: tests/api_examples.rs#use-query -->
```rust
fn todos() -> impl IntoElement {
    let todos = use_query::<Vec<String>, String, _, _>("todos", |_ctx| fetch_todos());
    text(move || match todos.data() {
        Some(list) => format!("{} todos", list.len()),
        None => "Loading...".to_owned(),
    })
}
```

### `use_query_with`

Loads data for a key with `QueryOptions`.

**Signature:** `pub fn use_query_with<T, E, F, Fut>(key: impl Into<QueryKey>, options: QueryOptions, fetcher: F) -> Query<T, E> where T: 'static, E: 'static, F: Fn(QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static`

**Example**

<!-- sample: tests/api_examples.rs#use-query-with -->
```rust
fn fresh_todos() -> Query<Vec<String>, String> {
    let options = QueryOptions::new()
        .stale_time(Duration::from_secs(30))
        .refetch_interval(Duration::from_secs(60));
    use_query_with("fresh-todos", options, |_ctx| fetch_todos())
}
```

### `use_query_config`

Loads data for a key with a `QueryConfig`, for example to set `retry_if` or `initial_data`.

**Signature:** `pub fn use_query_config<T, E, F, Fut>(key: impl Into<QueryKey>, config: QueryConfig<T, E>, fetcher: F) -> Query<T, E> where T: 'static, E: 'static, F: Fn(QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static`

### `use_query_by`

Loads data for a key that can change. It loads again when a signal in your key function changes.

**Signature:** `pub fn use_query_by<T, E, K, F, Fut>(key: impl Fn() -> K + 'static, options: QueryOptions, fetcher: F) -> Query<T, E> where T: 'static, E: 'static, K: Into<QueryKey>, F: Fn(QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static`

### `use_query_by_config`

Loads data for a key that can change, with a `QueryConfig`.

**Signature:** `pub fn use_query_by_config<T, E, K, F, Fut>(key: impl Fn() -> K + 'static, config: QueryConfig<T, E>, fetcher: F) -> Query<T, E> where T: 'static, E: 'static, K: Into<QueryKey>, F: Fn(QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static`

### `use_query_with_policy`

Loads data with a fetcher that also says how long the data stays fresh. The fetcher returns `Fetched`.

**Signature:** `pub fn use_query_with_policy<T, E, F, Fut>(key: impl Into<QueryKey>, options: QueryOptions, fetcher: F) -> Query<T, E> where T: 'static, E: 'static, F: Fn(QueryContext) -> Fut + 'static, Fut: Future<Output = Result<Fetched<T>, E>> + 'static`

### `use_query_manual`

Creates a query that loads only when you call `Query::refetch`.

**Signature:** `pub fn use_query_manual<T, E, F, Fut>(key: impl Into<QueryKey>, fetcher: F) -> Query<T, E> where T: 'static, E: 'static, F: Fn(QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static`

### `use_query_manual_opts`

Creates a query that loads only when you call `Query::refetch`, with `QueryOptions`.

**Signature:** `pub fn use_query_manual_opts<T, E, F, Fut>(key: impl Into<QueryKey>, options: QueryOptions, fetcher: F) -> Query<T, E> where T: 'static, E: 'static, F: Fn(QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static`

### `use_query_unsignalled`

Loads data for a key with a fetcher that takes no arguments.

**Signature:** `pub fn use_query_unsignalled<T, E, F, Fut>(key: impl Into<QueryKey>, fetcher: F) -> Query<T, E> where T: 'static, E: 'static, F: Fn() -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static`

### `use_query_unsignalled_opts`

Loads data for a key with `QueryOptions` and a fetcher that takes no arguments.

**Signature:** `pub fn use_query_unsignalled_opts<T, E, F, Fut>(key: impl Into<QueryKey>, options: QueryOptions, fetcher: F) -> Query<T, E> where T: 'static, E: 'static, F: Fn() -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static`

### `use_query_select`

Loads a query and returns only the part you select. The view updates only when that part changes.

**Signature:** `pub fn use_query_select<T, E, U, F, Fut>(key: impl Into<QueryKey>, options: QueryOptions, fetcher: F, select: impl Fn(&T) -> U + 'static) -> Memo<Option<U>> where T: 'static, E: 'static, U: PartialEq + 'static, F: Fn(QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static`

### `use_queries`

Runs a list of queries that share one fetcher and returns them in the same order. The list cannot change after the call.

**Signature:** `pub fn use_queries<T, E, K, F, Fut>(queries: Vec<(K, QueryOptions)>, fetcher: F) -> Vec<Query<T, E>> where K: Into<QueryKey>, T: 'static, E: 'static, F: Fn(QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static`

**Example**

<!-- sample: tests/api_examples.rs#use-queries -->
```rust
fn todos_by_id() -> Vec<Query<String, String>> {
    let queries = vec![
        (["todo", "1"], QueryOptions::new()),
        (["todo", "2"], QueryOptions::new()),
    ];
    use_queries(queries, |ctx| fetch_todo(ctx.key.parts()[1].to_string()))
}
```

### `use_queries_combined`

Runs a list of queries and turns all results into one value, such as a total. The list cannot change after the call.

**Signature:** `pub fn use_queries_combined<T, E, K, F, Fut, R>(queries: Vec<(K, QueryOptions)>, fetcher: F, combine: impl Fn(&[Query<T, E>]) -> R + 'static) -> Memo<R> where K: Into<QueryKey>, T: 'static, E: 'static, F: Fn(QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static, R: PartialEq + 'static`

### `Query`

What the `use_query` hooks return. Call its methods inside your view, so the view updates when the data changes.

**Signature:** `pub struct Query<T: 'static, E: 'static = QueryError>`

**Read the data**

| Method | Signature | Summary |
|---|---|---|
| `data` | `fn data(&self) -> Option<T> where T: Clone` | Returns a copy of the data that is on screen, or `None`. The data can be a placeholder. |
| `with` | `fn with<R>(&self, f: impl FnOnce(Option<&T>) -> R) -> R` | Runs `f` with the data that is on screen, without copying it. The data can be a placeholder. |
| `select` | `fn select<U: PartialEq + 'static>(&self, f: impl Fn(&T) -> U + 'static) -> Memo<Option<U>>` | Returns only the part of the data you select. The view updates only when that part changes. |
| `error` | `fn error(&self) -> Option<E> where E: Clone` | Returns the error of the last load, if it failed. |
| `key` | `fn key(&self) -> QueryKey` | Returns the current key. |

**Panics** (`data`, `error`): When `throw_on_error` is on and the last load failed.

**Panics** (`with`, `select`): When `throw_on_error` is on and the last load failed, or when your function reads or changes the data of the same query.

**Check the state**

| Method | Signature | Summary |
|---|---|---|
| `status_v5` | `fn status_v5(&self) -> Status` | Returns `Pending`, `Error`, or `Success`. It is `Success` while a placeholder shows. |
| `fetch_status` | `fn fetch_status(&self) -> FetchStatus` | Returns whether a request is running, waiting for a connection, or not running. |
| `is_pending` | `fn is_pending(&self) -> bool` | Returns `true` while there is no data and no error. |
| `is_success` | `fn is_success(&self) -> bool` | Returns `true` when there is data to show. |
| `is_error` | `fn is_error(&self) -> bool` | Returns `true` after a load failed and all retries are used. |
| `is_failure` | `fn is_failure(&self) -> bool` | The same as `is_error`. |
| `is_loading` | `fn is_loading(&self) -> bool` | Returns `true` while the first load runs. |
| `is_initial_loading` | `fn is_initial_loading(&self) -> bool` | The same as `is_loading`. |
| `is_fetching` | `fn is_fetching(&self) -> bool` | Returns `true` while a request runs, also in the background. |
| `is_refetching` | `fn is_refetching(&self) -> bool` | Returns `true` while a reload runs and older data or an error is still there. |
| `is_paused` | `fn is_paused(&self) -> bool` | Returns `true` while a request waits for a connection. |
| `is_stale` | `fn is_stale(&self) -> bool` | Returns `true` when the data is missing or out of date. It is `false` while the query is disabled. It does not change by itself when the stale time passes. |
| `is_placeholder_data` | `fn is_placeholder_data(&self) -> bool` | Returns `true` while the view shows a placeholder or the data of the last key. |
| `is_enabled` | `fn is_enabled(&self) -> bool` | Returns `true` when the query is allowed to load by itself. |
| `is_loading_error` | `fn is_loading_error(&self) -> bool` | Returns `true` when a load failed and there is no data. |
| `is_refetch_error` | `fn is_refetch_error(&self) -> bool` | Returns `true` when a reload failed and older data is still there. |
| `is_fetched` | `fn is_fetched(&self) -> bool` | Returns `true` after the first load ended, with data or with an error. |
| `is_fetched_after_mount` | `fn is_fetched_after_mount(&self) -> bool` | The same as `is_fetched`. |
| `status` | `fn status(&self) -> QueryStatus` | Returns the detailed `QueryStatus`. Most views need only `status_v5`. |

**Change or reload the data**

| Method | Signature | Summary |
|---|---|---|
| `refetch` | `fn refetch(&self)` | Loads the data again, even when it is fresh. |
| `set_data` | `fn set_data(&self, data: T)` | Writes data to the cache and clears the error. It does not restart the freshness timer. To restart it too, use `QueryClient::set_data`. |
| `rollback` | `fn rollback(&self) -> bool` | Puts back the data from before the last write. Returns `false` when there is nothing to put back. |

**Times and counts**

| Method | Signature | Summary |
|---|---|---|
| `data_updated_at` | `fn data_updated_at(&self) -> u64` | Returns when data was last written, in Unix milliseconds. |
| `last_updated_at_ms` | `fn last_updated_at_ms(&self) -> Option<u64>` | Returns when the freshness timer last started, in Unix milliseconds. |
| `error_updated_at` | `fn error_updated_at(&self) -> u64` | Returns when the last load failed, in Unix milliseconds. |
| `error_update_count` | `fn error_update_count(&self) -> u32` | Returns how many loads failed after all retries. |
| `failure_count` | `fn failure_count(&self) -> u32` | Returns how many attempts of the current or last load failed. |
| `failure_reason` | `fn failure_reason(&self) -> Option<E> where E: Clone` | Returns the error of the last failed attempt, also while a retry runs. |
| `retry_count` | `fn retry_count(&self) -> u32` | Returns how many retries ran since the last successful load. A success sets it back to `0`. |

### `QueryContext`

What your fetcher receives on every call.

**Signature:** `pub struct QueryContext`

| Field | Type | Summary |
|---|---|---|
| `key` | `QueryKey` | The key being loaded. Read request parameters from it. |
| `signal` | `QuerySignal` | Tells you when the request was cancelled. Check `signal.is_cancelled()` before and after slow work. |
| `meta` | `Option<JsonValue>` | The JSON value you set with `meta`, if any. |
| `client` | `QueryClient` | The client that runs this fetch. |
| `direction` | `Option<PageDirection>` | `Next` or `Previous` for an infinite query, and `None` for other queries. |

### `QueryKey`

The name of a query in the cache: a list of text parts. A plain `"todos"` also works wherever a key is needed.

`QueryKey::from` and `into` also accept a `&str`, a `String`, an array of `&str`, or a `Vec` of `&str` or `String`. For example: `QueryKey::from(["todos", "42"])`.

**Signature:** `pub struct QueryKey`

**Panics:** `QueryKey::new` panics when the list is empty. So do `from` and `into` with an empty array or `Vec`.

| Method | Signature | Summary |
|---|---|---|
| `new` | `fn new(parts: impl IntoIterator<Item: AsRef<str>>) -> Self` | Creates a key from a list of parts. |
| `from_single` | `fn from_single(value: impl AsRef<str>) -> Self` | Creates a key with one part. |
| `parts` | `fn parts(&self) -> &[Arc<str>]` | Returns all parts. |
| `as_single` | `fn as_single(&self) -> Option<&str>` | Returns the part when there is only one. |
| `first_segment` | `fn first_segment(&self) -> &str` | Returns the first part. |
| `to_path` | `fn to_path(&self) -> String` | Returns all parts as one string, joined by `::`. |
| `starts_with` | `fn starts_with(&self, prefix: &QueryKey) -> bool` | Returns `true` when the key starts with all parts of `prefix`. |
| `join` | `fn join(&self, extra: &str) -> QueryKey` | Returns a new key with one more part at the end. |

Full details: [docs.rs](https://docs.rs/gpui-query/0.3.1/gpui_query/core/struct.QueryKey.html).

### `QuerySignal`

Tells your function that its request was cancelled. Your fetcher finds it in `QueryContext::signal`, and your mutation gets it as the second argument.

**Signature:** `pub struct QuerySignal`

| Method | Signature | Summary |
|---|---|---|
| `new` | `fn new() -> Self` | Creates a signal. You rarely need this. |
| `cancel` | `fn cancel(&self)` | Marks it as cancelled, for every copy of the signal. |
| `is_cancelled` | `fn is_cancelled(&self) -> bool` | Returns `true` after a cancel. |

Full details: [docs.rs](https://docs.rs/gpui-query/0.3.1/gpui_query/core/struct.QuerySignal.html).

### `Fetched`

What the fetcher of `use_query_with_policy` returns: the data, and how long it stays fresh.

**Signature:** `pub struct Fetched<T>`

| Field | Type | Summary |
|---|---|---|
| `data` | `T` | The loaded data. |
| `cache_policy` | `Option<CachePolicy>` | How long this data stays fresh. `None` keeps the policy from the options of the query. |

| Method | Signature | Summary |
|---|---|---|
| `new` | `fn new(data: T) -> Self` | Returns data without its own policy. |
| `with_policy` | `fn with_policy(data: T, policy: CachePolicy) -> Self` | Returns data with its own policy. |

Full details: [docs.rs](https://docs.rs/gpui-query/0.3.1/gpui_query/core/struct.Fetched.html).

### `Status`

Whether a query has data. `Query::status_v5` returns it.

**Signature:** `pub enum Status`

| Variant | Summary |
|---|---|
| `Pending` | No data yet. |
| `Error` | The last load failed. |
| `Success` | Data is ready. |

### `FetchStatus`

Whether a request is running. `Query::fetch_status` returns it.

**Signature:** `pub enum FetchStatus`

| Variant | Summary |
|---|---|
| `Fetching` | A request is running. |
| `Paused` | A request waits for a connection. |
| `Idle` | No request is running. |

### `QueryStatus`

The detailed state of a query. `Query::status` returns it.

**Signature:** `pub enum QueryStatus`

| Variant | Summary |
|---|---|
| `Idle` | Nothing has loaded yet, and no request runs. |
| `LoadingEmpty` | The first load runs. |
| `LoadingWithData` | A reload runs, and older data is still there. |
| `Success` | The last load succeeded. |
| `Failure` | The last load failed. |
| `Cancelled` | The last load was cancelled. |

| Method | Signature | Summary |
|---|---|---|
| `label` | `fn label(self) -> &'static str` | Returns the state as text. |
| `is_loading` | `fn is_loading(self) -> bool` | Returns `true` for both loading states. |
| `is_pending` | `fn is_pending(self) -> bool` | Returns `true` while there is no result yet. |

Full details: [docs.rs](https://docs.rs/gpui-query/0.3.1/gpui_query/core/enum.QueryStatus.html).

## Set query options

### `QueryOptions`

Settings for one query, such as how long data stays fresh and when it reloads.

**Signature:** `pub struct QueryOptions`

| Field | Type | Default | Summary |
|---|---|---|---|
| `cache` | `CachePolicy` | 60 seconds | How long data stays fresh. |
| `retry` | `RetryPolicy` | 3 retries, waiting 1, 2, then 4 seconds | How often a failed load is tried again. |
| `request` | `RequestPolicy` | `RequestPolicy::IgnoreWhileLoading` | What happens when a load starts while another one runs. |
| `gc` | `Duration` | 5 minutes | How long unused data stays in memory. |
| `refetch_interval` | `Option<Duration>` | `None`, no timer | How often to reload on a timer. |
| `refetch_on_foreground` | `RefetchTrigger` | `RefetchTrigger::IfStale` | Whether to reload when the app returns from the background. |

| Method | Signature | Default | Summary |
|---|---|---|---|
| `new` | `fn new() -> Self` |  | Creates options with every default listed here. |
| `cache` | `fn cache(self, policy: CachePolicy) -> Self` | `CachePolicy::Ttl` of 60 seconds | Sets how long data stays fresh with a `CachePolicy`. |
| `ttl` | `fn ttl(self, ttl: Duration) -> Self` | 60 seconds | Sets how long data stays fresh. Fresh data is shown without a reload. |
| `stale_time` | `fn stale_time(self, stale: Duration) -> Self` | 60 seconds | The same as `ttl`, under the name TanStack Query uses. |
| `stale_while_revalidate` | `fn stale_while_revalidate(self, ttl: Duration, stale: Duration) -> Self` | not used | Data is fresh for `ttl`. For `stale` more after that, old data still shows while a new load runs. |
| `retry` | `fn retry(self, policy: RetryPolicy) -> Self` | 3 retries, waiting 1, 2, then 4 seconds | Sets how often a failed load is tried again. |
| `request` | `fn request(self, policy: RequestPolicy) -> Self` | `RequestPolicy::IgnoreWhileLoading`, which drops the new one | Sets what happens when a load starts while another one runs. |
| `gc` | `fn gc(self, after: Duration) -> Self` | 5 minutes | Sets how long data stays in memory after the last screen stops using it. |
| `gc_time` | `fn gc_time(self, after: Duration) -> Self` | 5 minutes | The same as `gc`, under the name TanStack Query uses. |
| `refetch_interval` | `fn refetch_interval(self, every: Duration) -> Self` | no timer | Reloads on a fixed timer while the query is enabled. |
| `refetch_interval_fn` | `fn refetch_interval_fn(self, every: impl Fn() -> Option<Duration> + 'static) -> Self` | no timer | Reloads on a timer whose delay you compute each time. Return `None` to stop the timer. |
| `refetch_interval_in_background` | `fn refetch_interval_in_background(self, on: bool) -> Self` | `false` | Keeps the reload timer running while the app is in the background. |
| `refetch_on_foreground` | `fn refetch_on_foreground(self, trigger: RefetchTrigger) -> Self` | `RefetchTrigger::IfStale` | Sets whether to reload when the app returns from the background. |
| `refetch_on_window_focus` | `fn refetch_on_window_focus(self, trigger: RefetchTrigger) -> Self` | `RefetchTrigger::IfStale` | The same as `refetch_on_foreground`, under the name TanStack Query uses. |
| `refetch_on_mount` | `fn refetch_on_mount(self, trigger: RefetchTrigger) -> Self` | `RefetchTrigger::IfStale` | Sets whether to reload when a screen starts using data that is already cached. |
| `refetch_on_reconnect` | `fn refetch_on_reconnect(self, trigger: RefetchTrigger) -> Self` | `RefetchTrigger::IfStale` | Sets whether to reload when the device comes back online. |
| `retry_on_mount` | `fn retry_on_mount(self, on: bool) -> Self` | `true` | Loads again when a screen opens on a query that failed and has no data. |
| `network_mode` | `fn network_mode(self, mode: NetworkMode) -> Self` | `NetworkMode::Online`, which waits for a connection | Sets what the query does while the device is offline. |
| `initial_data_updated_at` | `fn initial_data_updated_at(self, at_ms: u64) -> Self` | the time the query is created | Sets how old your `initial_data` is, in Unix milliseconds. |
| `keep_previous_data` | `fn keep_previous_data(self) -> Self` | off | Shows the data of the last key while a new key loads. |
| `subscribed` | `fn subscribed(self, on: bool) -> Self` | `true` | Pass `false` to read cached data without starting a load. |
| `meta` | `fn meta(self, meta: JsonValue) -> Self` | none | Adds a JSON value that your fetcher can read from `QueryContext::meta`. |
| `enabled` | `fn enabled(self, when: impl Fn() -> bool + 'static) -> Self` | always enabled | Loads only while your function returns `true`. Use it to wait for a value the request needs. |

### `QueryConfig`

`QueryOptions` plus the settings that need your data and error types.

**Signature:** `pub struct QueryConfig<T: 'static, E: 'static = QueryError>`

| Field | Type | Default | Summary |
|---|---|---|---|
| `options` | `QueryOptions` | `QueryOptions::new()` | The untyped settings. |

| Method | Signature | Default | Summary |
|---|---|---|---|
| `new` | `fn new() -> Self` |  | Creates a config with every default. To start from options, use `QueryConfig::from(options)`. |
| `retry_if` | `fn retry_if(self, retry: impl Fn(u32, &E) -> bool + 'static) -> Self` | not set, so `retry` decides | Decides after each failure whether to try again. It gets the number of earlier failures and the error, and it replaces the retry count. |
| `retry_delay` | `fn retry_delay(self, delay: impl Fn(u32, &E) -> Duration + 'static) -> Self` | not set, so `retry` decides | Sets the wait before each retry from the number of earlier failures and the error. |
| `initial_data` | `fn initial_data(self, initial: impl Fn() -> T + 'static) -> Self` | none | Puts a value in the cache when the query is created, so the first screen has data. |
| `placeholder_data` | `fn placeholder_data(self, placeholder: impl Fn(Option<&T>) -> Option<T> + 'static) -> Self` | none | Shows a value while the first load runs, without caching it. Your function gets the data of the last key, if any. |
| `structural_sharing` | `fn structural_sharing(self, equal: impl Fn(&T, &T) -> bool + 'static) -> Self` | every load updates the screen | Skips screen updates when your function says the old and new data are equal. |
| `throw_on_error` | `fn throw_on_error(self) -> Self where E: std::fmt::Debug` | off | Makes `Query::data`, `Query::with`, `Query::select`, and `Query::error` panic with the error after a failed load. Catch it with `catch_error`. Web builds and builds with `panic = "abort"` cannot catch it, so the app stops. |
| `persist` | `fn persist(self) -> Self where T: serde::Serialize + serde::de::DeserializeOwned` | off, so the query is not saved | Lets the persistence functions save this query. Your data type must support `serde`. Needs the `persist` feature. |

### `CachePolicy`

Says how long data stays fresh. The default is `Ttl { ttl_ms: 60_000 }`, which is 60 seconds.

**Signature:** `pub enum CachePolicy`

**Panics:** In debug builds, `total_valid_ms` panics when `ttl_ms` or `stale_ms` is `0`.

| Variant | Shape | Summary |
|---|---|---|
| `NoCache` | `NoCache` | Data is stale at once. |
| `Ttl` | `Ttl { ttl_ms: u64 }` | Data is fresh for `ttl_ms` milliseconds. `0` works like `NoCache`. |
| `StaleWhileRevalidate` | `StaleWhileRevalidate { ttl_ms: u64, stale_ms: u64 }` | Data is fresh for `ttl_ms`. For `stale_ms` more, the old data still shows while a new load runs. |

| Method | Signature | Summary |
|---|---|---|
| `label` | `fn label(self) -> String` | Returns the policy as text. |
| `ttl_ms` | `fn ttl_ms(self) -> Option<u64>` | Returns `ttl_ms`, if there is one. |
| `stale_ms` | `fn stale_ms(self) -> Option<u64>` | Returns `stale_ms`, if there is one. |
| `total_valid_ms` | `fn total_valid_ms(self) -> Option<u64>` | Returns `ttl_ms` and `stale_ms` added together. |
| `is_fresh` | `fn is_fresh(self, age_ms: u64) -> bool` | Returns `true` when data of this age is fresh. |

Full details: [docs.rs](https://docs.rs/gpui-query/0.3.1/gpui_query/core/enum.CachePolicy.html).

### `RetryPolicy`

Says how often and how fast to try again after a failure.

`RetryPolicy::default()` makes 3 retries that wait 1, 2, then 4 seconds. Queries use it unless you set another one. Mutations use `RetryPolicy::no_retries()`.

**Signature:** `pub struct RetryPolicy`

| Field | Type | Default | Summary |
|---|---|---|---|
| `max_retries` | `u32` | `3` | How many times to try again. |
| `retry_delay_ms` | `u64` | `1000` | The first wait, in milliseconds. |
| `exponential_backoff` | `bool` | `true` | Doubles the wait after each failure. |
| `max_retry_delay_ms` | `u64` | `30000` | The longest wait, in milliseconds. |

| Method | Signature | Summary |
|---|---|---|
| `no_retries` | `const fn no_retries() -> Self` | Never tries again. |
| `new` | `const fn new(max_retries: u32) -> Self` | Tries again up to `max_retries` times and waits 1 second each time. It does not double the wait. |
| `with_delay` | `fn with_delay(self, delay_ms: u64) -> Self` | Sets the first wait. |
| `with_exponential_backoff` | `fn with_exponential_backoff(self) -> Self` | Doubles the wait after each failure. |
| `with_max_delay` | `fn with_max_delay(self, max_ms: u64) -> Self` | Sets the longest wait. |
| `delay_for_attempt` | `fn delay_for_attempt(&self, attempt: u32) -> u64` | Returns the wait before a retry, in milliseconds. The first retry is `0`. |
| `should_retry` | `fn should_retry(&self, current_retries: u32) -> bool` | Returns `true` while retries are left. |

Full details: [docs.rs](https://docs.rs/gpui-query/0.3.1/gpui_query/core/struct.RetryPolicy.html).

### `RefetchTrigger`

Says whether an event loads data again. In nsh-query, the options that take it use `IfStale` by default.

**Signature:** `pub enum RefetchTrigger`

| Variant | Summary |
|---|---|
| `Always` | Loads again, even when the data is fresh. |
| `IfStale` | Loads again only when the data is stale. |
| `Never` | Does not load again. |

Full details: [docs.rs](https://docs.rs/gpui-query/0.3.1/gpui_query/core/enum.RefetchTrigger.html).

### `RequestPolicy`

Says what happens when a load starts while another one runs. In nsh-query, queries use `IgnoreWhileLoading` by default.

**Signature:** `pub enum RequestPolicy`

| Variant | Summary |
|---|---|
| `LatestWins` | Cancels the running load and starts the new one. |
| `IgnoreWhileLoading` | Keeps the running load and drops the new one. |

Full details: [docs.rs](https://docs.rs/gpui-query/0.3.1/gpui_query/core/enum.RequestPolicy.html).

### `NetworkMode`

Says what a request does while the device is offline. The default is `Online`.

**Signature:** `pub enum NetworkMode`

| Variant | Summary |
|---|---|
| `Online` | Waits for a connection. |
| `Always` | Ignores the connection and always runs. |
| `OfflineFirst` | Tries once, also offline. A retry waits for a connection. |

Full details: [docs.rs](https://docs.rs/gpui-query/0.3.1/gpui_query/core/enum.NetworkMode.html).

## Load lists page by page

### `use_infinite_query`

Loads a list page by page and keeps all loaded pages under one key.

**Signature:** `pub fn use_infinite_query<P, T, E, F, Fut>(key: impl Into<QueryKey>, options: InfiniteQueryOptions<P, T>, fetch_page: F) -> InfiniteQuery<P, T, E> where P: Clone + 'static, T: 'static, E: 'static, F: Fn(P, QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static`

**Example**

<!-- sample: tests/api_examples.rs#use-infinite-query -->
```rust
fn feed() -> impl IntoElement {
    let feed = use_infinite_query::<u32, TodoPage, String, _, _>(
        "feed",
        InfiniteQueryOptions::new(1, |page: &TodoPage| page.next),
        |page, _ctx| fetch_page(page),
    );
    text(move || {
        let count: usize = feed.pages().iter().map(|page| page.items.len()).sum();
        format!("{count} loaded")
    })
    .on_press(move || feed.fetch_next_page())
}
```

### `InfiniteQueryOptions`

Settings for a list that loads page by page. Client defaults do not apply here. Unused pages stay in memory for 5 minutes, and you cannot change this.

**Signature:** `pub struct InfiniteQueryOptions<P: 'static, T: 'static>`

| Method | Signature | Default | Summary |
|---|---|---|---|
| `new` | `fn new(initial: P, get_next: impl Fn(&T) -> Option<P> + 'static) -> Self` |  | Creates options from the first page parameter and a function that gets the next one from a page. Return `None` when there are no more pages. |
| `stale_time` | `fn stale_time(self, stale: Duration) -> Self` | 60 seconds | Sets how long pages stay fresh. |
| `refetch_on_mount` | `fn refetch_on_mount(self, trigger: RefetchTrigger) -> Self` | `RefetchTrigger::IfStale` | Sets whether to reload when a screen starts using pages that are already cached. |
| `refetch_on_foreground` | `fn refetch_on_foreground(self, trigger: RefetchTrigger) -> Self` | `RefetchTrigger::IfStale` | Sets whether to reload when the app returns from the background. |
| `refetch_on_window_focus` | `fn refetch_on_window_focus(self, trigger: RefetchTrigger) -> Self` | `RefetchTrigger::IfStale` | The same as `refetch_on_foreground`, under the name TanStack Query uses. |
| `refetch_on_reconnect` | `fn refetch_on_reconnect(self, trigger: RefetchTrigger) -> Self` | `RefetchTrigger::IfStale` | Sets whether to reload when the device comes back online. |
| `network_mode` | `fn network_mode(self, mode: NetworkMode) -> Self` | `NetworkMode::Online`, which waits for a connection | Sets what the query does while the device is offline. |
| `meta` | `fn meta(self, meta: JsonValue) -> Self` | none | Adds a JSON value that your fetcher can read from `QueryContext::meta`. |
| `get_previous` | `fn get_previous(self, f: impl Fn(&T) -> Option<P> + 'static) -> Self` | none | Gets the parameter of the page before the first one. Needed only for lists that also load backwards. |
| `max_pages` | `fn max_pages(self, max: usize) -> Self` | no limit | Keeps at most this many pages. Loading one more drops a page from the other end. To load a dropped page again, call `InfiniteQuery::refetch` first and wait until it is done. |
| `unbounded_pages` | `fn unbounded_pages(self) -> Self` | no limit | Removes the page limit. |
| `retry` | `fn retry(self, policy: RetryPolicy) -> Self` | 3 retries, waiting 1, 2, then 4 seconds | Sets how often a failed page load is tried again. |

### `InfiniteQuery`

What `use_infinite_query` returns. Its methods read the loaded pages and load more.

**Signature:** `pub struct InfiniteQuery<P: 'static, T: 'static, E: 'static = QueryError>`

| Method | Signature | Summary |
|---|---|---|
| `pages` | `fn pages(&self) -> Vec<Arc<T>>` | Returns every loaded page, in order. |
| `page_count` | `fn page_count(&self) -> usize` | Returns how many pages are loaded. |
| `page_params` | `fn page_params(&self) -> Vec<P>` | Returns the parameter that loaded each page, in the same order as `pages`. |
| `has_next_page` | `fn has_next_page(&self) -> bool` | Returns `true` when there is a later page to load. |
| `has_previous_page` | `fn has_previous_page(&self) -> bool` | Returns `true` when there is an earlier page to load. |
| `is_fetching_next_page` | `fn is_fetching_next_page(&self) -> bool` | Returns `true` while the first page or the next page loads. |
| `is_fetching_previous_page` | `fn is_fetching_previous_page(&self) -> bool` | Returns `true` while the previous page loads. |
| `is_fetch_next_page_error` | `fn is_fetch_next_page_error(&self) -> bool` | Returns `true` when the last error came from loading the next page. |
| `is_fetch_previous_page_error` | `fn is_fetch_previous_page_error(&self) -> bool` | Returns `true` when the last error came from loading the previous page. |
| `data_updated_at` | `fn data_updated_at(&self) -> u64` | Returns when a page last loaded, in Unix milliseconds. |
| `is_fetching` | `fn is_fetching(&self) -> bool` | Returns `true` while any page loads. It is `false` while the load waits for a connection. |
| `is_paused` | `fn is_paused(&self) -> bool` | Returns `true` while a page load waits for a connection. |
| `status` | `fn status(&self) -> QueryStatus` | Returns the detailed `QueryStatus`. |
| `is_pending` | `fn is_pending(&self) -> bool` | Returns `true` until the first page loads or fails. |
| `error` | `fn error(&self) -> Option<E> where E: Clone` | Returns the error of the last failed page load, if any. |
| `fetch_next_page` | `fn fetch_next_page(&self)` | Loads the next page. Does nothing when there is none, or while the next page or a reload is running. It cancels a running load of the previous page. |
| `fetch_previous_page` | `fn fetch_previous_page(&self)` | Loads the previous page. Does nothing when there is none, or while the previous page is loading. It cancels any other running load of this list. |
| `refetch` | `fn refetch(&self)` | Loads all loaded pages again, one after the other. |
| `reset` | `fn reset(&self)` | Drops all pages and loads the first one again. |

### `PageDirection`

Which way an infinite query is loading.

**Signature:** `pub enum PageDirection`

| Variant | Summary |
|---|---|
| `Next` | Loading a later page. |
| `Previous` | Loading an earlier page. |

## Change data

### `use_mutation`

Sends a change to your server, such as a save or a delete, with default options.

**Signature:** `pub fn use_mutation<V, T, E, F, Fut>(mutator: F) -> Mutation<V, T, E> where V: Clone + 'static, T: 'static, E: 'static, F: Fn(V, QuerySignal) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static`

### `use_mutation_with`

Sends a change to your server, with `MutationOptions`.

**Signature:** `pub fn use_mutation_with<V, T, E, F, Fut>(options: MutationOptions<V, T, E>, mutator: F) -> Mutation<V, T, E> where V: Clone + 'static, T: 'static, E: 'static, F: Fn(V, QuerySignal) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static`

**Example**

<!-- sample: tests/api_examples.rs#use-mutation-with -->
```rust
fn add_todo() -> impl IntoElement {
    let add = use_mutation_with::<String, String, String, _, _>(
        MutationOptions::new().invalidates("todos"),
        |title, _signal| save_todo(title),
    );
    text(move || if add.is_pending() { "Saving..." } else { "Add" })
        .on_press(move || add.mutate("Buy milk".to_owned()))
}
```

### `use_mutation_with_context`

Sends a change with options that use `on_mutate`. The value from `on_mutate` reaches your other callbacks, for example to undo an early screen update.

**Signature:** `pub fn use_mutation_with_context<V, T, E, C, F, Fut>(options: MutationOptions<V, T, E, C>, mutator: F) -> Mutation<V, T, E, C> where V: Clone + 'static, T: 'static, E: 'static, C: 'static, F: Fn(V, QuerySignal) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static`

### `MutationOptions`

Settings for a mutation, such as retries and what to do after it succeeds.

**Signature:** `pub struct MutationOptions<V: 'static, T: 'static, E: 'static = QueryError, C: 'static = ()>`

| Method | Signature | Default | Summary |
|---|---|---|---|
| `new` | `fn new() -> Self` |  | Creates options with every default listed here. |
| `on_mutate` | `fn on_mutate<C: 'static>(self, f: impl Fn(&V) -> C + 'static) -> MutationOptions<V, T, E, C>` | none | Runs `f` with the input before the request. Its result goes to the `_ctx` callbacks. |
| `retry` | `fn retry(self, policy: RetryPolicy) -> Self` | `RetryPolicy::no_retries()` | Sets how often a failed call is tried again. |
| `throw_on_error` | `fn throw_on_error(self) -> Self where E: std::fmt::Debug` | off | Makes `Mutation::error` panic with the error after a failure. Catch it with `catch_error`. Web builds and builds with `panic = "abort"` cannot catch it, so the app stops. |
| `retry_delay` | `fn retry_delay(self, delay: impl Fn(u32, &E) -> Duration + 'static) -> Self` | not set, so `retry` decides | Sets the wait before each retry from the number of earlier failures and the error. |
| `network_mode` | `fn network_mode(self, mode: NetworkMode) -> Self` | `NetworkMode::Online`, which waits for a connection | Sets what the mutation does while the device is offline. |
| `gc_time` | `fn gc_time(self, after: Duration) -> Self` | 5 minutes | Sets how long a finished mutation stays listed after its screen closes. |
| `mutation_key` | `fn mutation_key(self, key: impl Into<QueryKey>) -> Self` | none | Names the mutation, so filters and `set_mutation_defaults` can find it. |
| `scope` | `fn scope(self, id: impl Into<String>) -> Self` | none, so they run at the same time | Runs mutations with the same scope one after the other. |
| `invalidates` | `fn invalidates(self, prefix: impl Into<QueryKey>) -> Self` | none | Marks queries whose key starts with `prefix` as out of date after a success. Call it again to add more. |
| `on_success` | `fn on_success(self, f: impl Fn(&T, &V) + 'static) -> Self` | none | Runs `f` with the result and the input after a success. |
| `on_success_ctx` | `fn on_success_ctx(self, f: impl Fn(&T, &V, &C) + 'static) -> Self` | none | The same as `on_success`, and also passes the value from `on_mutate`. |
| `on_error` | `fn on_error(self, f: impl Fn(&E, &V) + 'static) -> Self` | none | Runs `f` with the error and the input after a failure. |
| `on_error_ctx` | `fn on_error_ctx(self, f: impl Fn(&E, &V, &C) + 'static) -> Self` | none | The same as `on_error`, and also passes the value from `on_mutate`. |
| `on_settled` | `fn on_settled(self, f: impl Fn(&V) + 'static) -> Self` | none | Runs `f` with the input after a success or a failure. |
| `on_settled_ctx` | `fn on_settled_ctx(self, f: impl Fn(&V, &C) + 'static) -> Self` | none | The same as `on_settled`, and also passes the value from `on_mutate`. |

### `Mutation`

What the `use_mutation` hooks return. Its methods start the mutation and read its state.

**Signature:** `pub struct Mutation<V: 'static, T: 'static, E: 'static = QueryError, C: 'static = ()>`

**Example**

<!-- sample: tests/api_examples.rs#mutate-async -->
```rust
fn add_and_report() -> impl IntoElement {
    let add = use_mutation::<String, String, String, _, _>(|title, _signal| save_todo(title));
    let message = signal(String::from("Not saved"));
    text(move || message.get()).on_press(move || {
        spawn(async move {
            match add.mutate_async("Buy milk".to_owned()).await {
                Some(Ok(title)) => message.set(format!("Saved {title}")),
                Some(Err(error)) => message.set(error),
                None => {}
            }
        });
    })
}
```

| Method | Signature | Summary |
|---|---|---|
| `mutate` | `fn mutate(&self, variables: V)` | Starts the mutation and returns at once. Read the result with `data` and `error`. |
| `mutate_by_ref` | `fn mutate_by_ref(&self, variables: &V)` | The same as `mutate`, but copies the input from a reference. |
| `mutate_arc` | `fn mutate_arc(&self, variables: Arc<V>)` | The same as `mutate`, but takes the input from an `Arc`. |
| `mutate_with` | `fn mutate_with(&self, variables: V, options: MutateOptions<V, T, E>)` | Starts the mutation with callbacks for this call only. |
| `mutate_async` | `async fn mutate_async(&self, variables: V) -> Option<Result<T, E>> where T: Clone, E: Clone` | Runs the mutation and waits for its own result, after all retries. Once it finishes, the result is always `Some(Ok(data))` or `Some(Err(error))`. It never returns `None` today. While the device is offline, or while another mutation in the same scope runs, it keeps waiting. |
| `status` | `fn status(&self) -> MutationStatus` | Returns the state of the latest run. |
| `is_loading` | `fn is_loading(&self) -> bool` | Returns `true` while the latest run is not finished. |
| `is_pending` | `fn is_pending(&self) -> bool` | The same as `is_loading`. |
| `is_idle` | `fn is_idle(&self) -> bool` | Returns `true` before the first run and after `reset`. |
| `is_success` | `fn is_success(&self) -> bool` | Returns `true` when the latest run succeeded. |
| `is_failure` | `fn is_failure(&self) -> bool` | Returns `true` when the latest run failed. |
| `is_paused` | `fn is_paused(&self) -> bool` | Returns `true` while it waits for a connection or for another mutation in its scope. |
| `data` | `fn data(&self) -> Option<T> where T: Clone` | Returns the result of the last successful run. It stays while a new run is pending, and is `None` after a failure or `reset`. |
| `error` | `fn error(&self) -> Option<E> where E: Clone` | Returns the error of the latest run, if it failed. |
| `failure_count` | `fn failure_count(&self) -> u32` | Returns how many attempts of the latest run failed. |
| `failure_reason` | `fn failure_reason(&self) -> Option<E> where E: Clone` | Returns the error of the last failed attempt, also while a retry runs. |
| `submitted_at` | `fn submitted_at(&self) -> u64` | Returns when the latest run started, in Unix milliseconds. |
| `context` | `fn context(&self) -> Option<C> where C: Clone` | Returns the value that `on_mutate` made for the latest run. |
| `variables` | `fn variables(&self) -> Option<V> where V: Clone` | Returns the input of the latest run. |
| `reset` | `fn reset(&self)` | Clears the result, the error, and the input. It also sets the cancel signal of running calls, but it does not stop them. |

**Panics** (`error`): When `throw_on_error` is on and the latest run failed.

### `MutateOptions`

Callbacks for one call. Pass them to `Mutation::mutate_with`. They run only if this is still the latest call and the screen is still open.

**Signature:** `pub struct MutateOptions<V, T, E>`

| Field | Type | Default | Summary |
|---|---|---|---|
| `on_success` | `Option<Rc<dyn Fn(&T, &V)>>` | `None` | Runs with the result and the input after this call succeeds. |
| `on_error` | `Option<Rc<dyn Fn(&E, &V)>>` | `None` | Runs with the error and the input after this call fails. |
| `on_settled` | `Option<Rc<dyn Fn(&V)>>` | `None` | Runs with the input after this call succeeds or fails. |

| Method | Signature | Default | Summary |
|---|---|---|---|
| `new` | `fn new() -> Self` |  | Creates an empty set of callbacks. |
| `on_success` | `fn on_success(self, f: impl Fn(&T, &V) + 'static) -> Self` | none | Runs `f` with the result and the input after this call succeeds. |
| `on_error` | `fn on_error(self, f: impl Fn(&E, &V) + 'static) -> Self` | none | Runs `f` with the error and the input after this call fails. |
| `on_settled` | `fn on_settled(self, f: impl Fn(&V) + 'static) -> Self` | none | Runs `f` with the input after this call succeeds or fails. |

### `MutationDefaults`

Default settings for all mutations whose key starts with a prefix. Pass it to `QueryClient::set_mutation_defaults`.

**Signature:** `pub struct MutationDefaults`

| Field | Type | Default | Summary |
|---|---|---|---|
| `retry` | `Option<RetryPolicy>` | `None`, which keeps no retries | How often a failed mutation is tried again. |
| `network_mode` | `Option<NetworkMode>` | `None`, which keeps `NetworkMode::Online` | What mutations do while the device is offline. |
| `gc_time` | `Option<Duration>` | `None`, which keeps 5 minutes | How long a finished mutation stays listed after its screen closes. |

### `MutationStatus`

The state of a mutation. `Mutation::status` returns it.

**Signature:** `pub enum MutationStatus`

| Variant | Summary |
|---|---|
| `Idle` | It has not run, or you called `reset`. |
| `Loading` | It runs, or waits to run. |
| `Success` | The latest run succeeded. |
| `Failure` | The latest run failed. |

| Method | Signature | Summary |
|---|---|---|
| `label` | `fn label(self) -> &'static str` | Returns the state as text. |
| `is_loading` | `fn is_loading(self) -> bool` | Returns `true` for `Loading`. |
| `is_idle` | `fn is_idle(self) -> bool` | Returns `true` for `Idle`. |
| `is_success` | `fn is_success(self) -> bool` | Returns `true` for `Success`. |
| `is_failure` | `fn is_failure(self) -> bool` | Returns `true` for `Failure`. |

Full details: [docs.rs](https://docs.rs/gpui-query/0.3.1/gpui_query/core/enum.MutationStatus.html).

## Read and change the cache

### `query_client` function

Returns the app-wide `QueryClient`. Copies of it share one cache.

**Signature:** `pub fn query_client() -> QueryClient`

**Example**

<!-- sample: tests/api_examples.rs#query-client -->
```rust
fn remove_todo(title: String) {
    let client = query_client();
    client.update_query_data::<Vec<String>, String>("todos", |todos| {
        todos.map(|list| {
            list.iter()
                .filter(|todo| **todo != title)
                .cloned()
                .collect()
        })
    });
    client.invalidate("todos");
}
```

### `QueryClient`

Reads and changes the cache of the whole app. Get it from `query_client`.

**Signature:** `pub struct QueryClient`

**Read and write data**

| Method | Signature | Summary |
|---|---|---|
| `data` | `fn data<T: Clone + 'static, E: 'static>(&self, key: impl Into<QueryKey>) -> Option<T>` | Returns a copy of the cached data. The types must match the ones the query uses. Your view does not update when the data changes. |
| `data_of` | `fn data_of<T: Clone + 'static>(&self, key: impl Into<QueryKey>) -> Option<T>` | The same as `data` for queries with the error type `QueryError`. |
| `get_query_data` | `fn get_query_data<T: Clone + 'static, E: 'static>(&self, key: impl Into<QueryKey>) -> Option<T>` | The same as `data`, under the name TanStack Query uses. |
| `get_queries_data` | `fn get_queries_data<T: Clone + 'static, E: 'static>(&self, filters: impl Into<QueryFilters>) -> Vec<(QueryKey, T)>` | Returns the key and data of every matching query with these data and error types. |
| `with_query_data` | `fn with_query_data<T: 'static, E: 'static, R>(&self, key: impl Into<QueryKey>, f: impl FnOnce(&T) -> R) -> Option<R>` | Runs `f` with the cached data, without copying it. A view that calls it updates when the data changes. |
| `set_data` | `fn set_data<T: 'static, E: 'static>(&self, key: impl Into<QueryKey>, data: T)` | Writes data to the cache and creates the query if needed. The types must match the ones the query uses. |
| `set_data_of` | `fn set_data_of<T: 'static>(&self, key: impl Into<QueryKey>, data: T)` | The same as `set_data` for queries with the error type `QueryError`. |
| `set_query_data` | `fn set_query_data<T: 'static, E: 'static>(&self, key: impl Into<QueryKey>, data: T)` | The same as `set_data`, under the name TanStack Query uses. |
| `update_query_data` | `fn update_query_data<T: Clone + 'static, E: 'static>(&self, key: impl Into<QueryKey>, updater: impl FnOnce(Option<&T>) -> Option<T>) -> bool` | Changes the cached data with your function. Returns `false` when the query is not cached or your function returns `None`. |
| `set_queries_data` | `fn set_queries_data<T: Clone + 'static, E: 'static>(&self, filters: impl Into<QueryFilters>, updater: impl Fn(Option<&T>) -> Option<T>)` | Changes the data of every matching query with your function. Return `None` to leave a query as it is. |
| `get_query_state` | `fn get_query_state(&self, key: impl Into<QueryKey>) -> Option<QueryState>` | Returns the state of the query with exactly this key. |
| `query_states` | `fn query_states(&self, filters: impl Into<QueryFilters>) -> Vec<QueryState>` | Returns the state of every matching query. |
| `mutation_states` | `fn mutation_states(&self, filters: &MutationFilters) -> Vec<MutationState>` | Returns the state of every matching mutation, oldest first. |
| `all_infinite_queries` | `fn all_infinite_queries<P: Clone + 'static, T: 'static, E: 'static>(&self) -> Vec<QueryState>` | Returns the state of every cached infinite query with these page parameter, page, and error types. |

**Panics** (`with_query_data`, `update_query_data`, `set_queries_data`): When your function reads or changes the data of the same query.

**Reload and remove data**

| Method | Signature | Summary |
|---|---|---|
| `invalidate` | `fn invalidate(&self, prefix: impl Into<QueryKey>)` | Marks every query whose key starts with `prefix` as out of date. Queries on screen load again. |
| `invalidate_queries` | `fn invalidate_queries(&self, filters: impl Into<QueryFilters>)` | Marks matching queries as out of date. Queries on screen load again. |
| `refetch_queries` | `fn refetch_queries(&self, filters: impl Into<QueryFilters>)` | Loads matching queries again, even when their data is fresh. Disabled queries are skipped. |
| `cancel` | `fn cancel(&self, prefix: impl Into<QueryKey>)` | Cancels running loads of every query whose key starts with `prefix`. |
| `cancel_queries` | `fn cancel_queries(&self, filters: impl Into<QueryFilters>)` | Cancels running loads of matching queries. Cached data stays. |
| `reset_queries` | `fn reset_queries(&self, filters: impl Into<QueryFilters>)` | Puts matching queries back to their first state. Queries on screen load again. |
| `remove` | `fn remove(&self, prefix: impl Into<QueryKey>)` | Removes every query whose key starts with `prefix` from the cache. |
| `remove_queries` | `fn remove_queries(&self, filters: impl Into<QueryFilters>)` | Removes matching queries from the cache. |
| `clear` | `fn clear(&self)` | Empties the cache: all queries, all restored data, and all mutations. |

**Load data outside a view**

| Method | Signature | Summary |
|---|---|---|
| `fetch_query` | `async fn fetch_query<T, E, F, Fut>(&self, key: impl Into<QueryKey>, options: impl Into<QueryConfig<T, E>>, fetcher: F) -> Result<T, FetchQueryError<E>> where T: Clone + 'static, E: Clone + 'static, F: Fn(QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static` | Returns cached data, or loads it first when it is missing or stale. A failed load is tried again 3 times by default. Prefer `query`, unless you want these retries. |
| `fetch_query_with_policy` | `async fn fetch_query_with_policy<T, E, F, Fut>(&self, key: impl Into<QueryKey>, options: impl Into<QueryConfig<T, E>>, fetcher: F) -> Result<T, FetchQueryError<E>> where T: Clone + 'static, E: Clone + 'static, F: Fn(QueryContext) -> Fut + 'static, Fut: Future<Output = Result<Fetched<T>, E>> + 'static` | The same as `fetch_query` with a fetcher that returns `Fetched`, so the server can say how long data stays fresh. |
| `query` | `async fn query<T, E, F, Fut>(&self, key: impl Into<QueryKey>, config: impl Into<QueryConfig<T, E>>, fetcher: F) -> Result<T, FetchQueryError<E>> where T: Clone + 'static, E: Clone + 'static, F: Fn(QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static` | Returns cached data, or loads it once when it is missing or stale. Prefer it over `fetch_query` to get an error at once. It does not retry, unless the config you pass sets `retry_if` or a `retry` policy that is not the default one. Default options that set `retry` do not count. |
| `query_selected` | `async fn query_selected<T, E, U, F, Fut>(&self, key: impl Into<QueryKey>, config: impl Into<QueryConfig<T, E>>, fetcher: F, select: impl Fn(&T) -> U) -> Result<U, FetchQueryError<E>> where T: Clone + 'static, E: Clone + 'static, F: Fn(QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static` | The same as `query`, but returns only the part of the data you select. |
| `ensure_query_data` | `async fn ensure_query_data<T, E, F, Fut>(&self, key: impl Into<QueryKey>, options: impl Into<QueryConfig<T, E>>, fetcher: F) -> Result<T, FetchQueryError<E>> where T: Clone + 'static, E: Clone + 'static, F: Fn(QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static` | Returns cached data even when it is stale, or loads it when it is missing. A failed load is tried again 3 times by default. |
| `prefetch` | `fn prefetch<T, E, F, Fut>(&self, key: impl Into<QueryKey>, options: QueryOptions, fetcher: F) where T: 'static, E: 'static, F: Fn(QueryContext) -> Fut + 'static, Fut: std::future::Future<Output = Result<T, E>> + 'static` | Starts loading a query in the background when its data is missing or stale. It returns at once. A failed load is tried again 3 times by default. |
| `fetch_infinite_query` | `async fn fetch_infinite_query<P, T, E, F, Fut>(&self, key: impl Into<QueryKey>, options: InfiniteQueryOptions<P, T>, fetch_page: F) -> Result<Vec<Arc<T>>, FetchQueryError<E>> where P: Clone + 'static, T: 'static, E: Clone + 'static, F: Fn(P, QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static` | Loads all cached pages again, or the first page when there are none, and returns them. A failed page load is tried again 3 times by default. |
| `infinite_query` | `async fn infinite_query<P, T, E, F, Fut>(&self, key: impl Into<QueryKey>, options: InfiniteQueryOptions<P, T>, fetch_page: F) -> Result<Vec<Arc<T>>, FetchQueryError<E>> where P: Clone + 'static, T: 'static, E: Clone + 'static, F: Fn(P, QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static` | The same as `fetch_infinite_query`. |
| `ensure_infinite_query_data` | `async fn ensure_infinite_query_data<P, T, E, F, Fut>(&self, key: impl Into<QueryKey>, options: InfiniteQueryOptions<P, T>, fetch_page: F) -> Result<Vec<Arc<T>>, FetchQueryError<E>> where P: Clone + 'static, T: 'static, E: Clone + 'static, F: Fn(P, QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static` | Returns the cached pages, or loads the first page when there are none. A failed load is tried again 3 times by default. |
| `prefetch_infinite_query` | `fn prefetch_infinite_query<P, T, E, F, Fut>(&self, key: impl Into<QueryKey>, options: InfiniteQueryOptions<P, T>, fetch_page: F) where P: Clone + 'static, T: 'static, E: 'static, F: Fn(P, QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static` | Starts loading the first page in the background when no page is cached. It returns at once. A failed load is tried again 3 times by default. |

**Errors** (`fetch_query`, `fetch_query_with_policy`, `query`, `query_selected`, `ensure_query_data`, `fetch_infinite_query`, `infinite_query`): `FetchQueryError::Failed` with your error when the load fails, and `FetchQueryError::Cancelled` when it is cancelled.

**Errors** (`ensure_infinite_query_data`): `FetchQueryError::Failed` with your error when the load fails, and `FetchQueryError::Cancelled` when it is cancelled. An earlier failed load also counts, even when pages are cached.

**Set defaults**

| Method | Signature | Summary |
|---|---|---|
| `set_default_options` | `fn set_default_options(&self, options: QueryOptions)` | Sets the options that every query starts from. An option that a query sets itself wins. Infinite queries do not use them. |
| `get_default_options` | `fn get_default_options(&self) -> QueryOptions` | Returns the options that every query starts from. |
| `set_query_defaults` | `fn set_query_defaults(&self, prefix: impl Into<QueryKey>, options: QueryOptions)` | Sets default options for every query whose key starts with `prefix`. Infinite queries do not use them. |
| `get_query_defaults` | `fn get_query_defaults(&self, prefix: impl Into<QueryKey>) -> Option<QueryOptions>` | Returns the defaults you set for exactly this prefix. |
| `set_mutation_defaults` | `fn set_mutation_defaults(&self, prefix: impl Into<QueryKey>, defaults: MutationDefaults)` | Sets defaults for every mutation whose key starts with `prefix`. |
| `get_mutation_defaults` | `fn get_mutation_defaults(&self, prefix: impl Into<QueryKey>) -> Option<MutationDefaults>` | Returns the defaults you set for exactly this prefix. |
| `set_config` | `fn set_config(&self, config: QueryClientConfig)` | Sets the app-wide callbacks. It replaces the ones you set before. |

**Other**

| Method | Signature | Summary |
|---|---|---|
| `is_fetching` | `fn is_fetching(&self, filters: impl Into<QueryFilters>) -> usize` | Returns the number of matching queries loading right now. |
| `is_mutating` | `fn is_mutating(&self, filters: impl Into<MutationFilters>) -> usize` | Returns the number of matching mutations running right now. |
| `resume_paused_mutations` | `fn resume_paused_mutations(&self)` | Continues mutations that wait for a connection, even when `OnlineManager` still says offline. |
| `get_query_cache` | `fn get_query_cache(&self) -> QueryCache` | Returns the list of cached queries. |
| `get_mutation_cache` | `fn get_mutation_cache(&self) -> MutationCache` | Returns the list of tracked mutations. |
| `diagnostics` | `fn diagnostics(&self) -> ClientDiagnostic` | Returns a report of all queries and mutations right now. For a live report, use `use_diagnostics`. |

### `QueryFilters`

Picks queries for methods such as `invalidate_queries`. A query must match every field you set. A key like `"todos"` also works as a filter.

**Signature:** `pub struct QueryFilters`

| Field | Type | Default | Summary |
|---|---|---|---|
| `query_key` | `Option<QueryKey>` | `None`, any key | Matches keys that start with this key. |
| `exact` | `bool` | `false` | Set `true` to match only the exact key. |
| `query_type` | `QueryType` | `QueryType::All` | Matches by whether a screen uses the query. |
| `stale` | `Option<bool>` | `None`, both | Matches only stale (`true`) or only fresh (`false`) queries. |
| `fetch_status` | `Option<FetchStatus>` | `None`, any state | Matches one fetch state. |
| `predicate` | `Option<KeyPredicate>` | `None` | Your own check on the key. |

### `QueryType`

Picks queries by whether a screen uses them.

**Signature:** `pub enum QueryType`

| Variant | Summary |
|---|---|
| `All` | Every query. |
| `Active` | Only queries that a mounted hook uses. |
| `Inactive` | Only queries that no mounted hook uses. |

### `KeyPredicate`

A function that decides whether a key matches. Use it in `QueryFilters::predicate`.

**Signature:** `pub type KeyPredicate = Rc<dyn Fn(&QueryKey) -> bool>`

### `MutationFilters`

Picks mutations by key and status. A mutation must match every field you set.

**Signature:** `pub struct MutationFilters`

| Field | Type | Default | Summary |
|---|---|---|---|
| `mutation_key` | `Option<QueryKey>` | `None`, any mutation | Matches mutation keys that start with this key. |
| `status` | `Option<MutationStatus>` | `None`, any status | Matches one status. |

### `QueryState`

The state of one cached query, without its data.

**Signature:** `pub struct QueryState`

| Field | Type | Summary |
|---|---|---|
| `key` | `QueryKey` | The key of the query. |
| `status` | `Status` | Whether it has data. |
| `fetch_status` | `FetchStatus` | Whether a request is running. |
| `data_updated_at` | `u64` | When data last loaded, in Unix milliseconds. `0` before the first load. |
| `error_updated_at` | `u64` | When it last failed, in Unix milliseconds. `0` when it never failed. |
| `data_update_count` | `u32` | How many times data was written. |
| `error_update_count` | `u32` | How many loads failed after all retries. |
| `failure_count` | `u32` | How many attempts of the latest load failed. |
| `is_invalidated` | `bool` | Whether you marked it out of date with `invalidate`. |
| `is_stale` | `bool` | Whether its data is out of date. |
| `observers` | `usize` | How many mounted hooks use it. |
| `has_data` | `bool` | Whether data is cached. |

### `MutationState`

The state of one mutation, without its data.

**Signature:** `pub struct MutationState`

| Field | Type | Summary |
|---|---|---|
| `status` | `MutationStatus` | Whether it is idle, running, done, or failed. |
| `is_paused` | `bool` | Whether it waits for a connection or for another mutation in its scope. |
| `submitted_at` | `u64` | When it started, in Unix milliseconds. `0` when it never ran. |
| `failure_count` | `u32` | How many attempts of the latest run failed. |
| `mutation_key` | `Option<QueryKey>` | The key you set, if any. |
| `scope` | `Option<String>` | The scope you set, if any. |

### `match_query`

Returns `true` when a query state matches the filters.

**Signature:** `pub fn match_query(filters: &QueryFilters, state: &QueryState) -> bool`

### `match_mutation`

Returns `true` when a mutation state matches the filters.

**Signature:** `pub fn match_mutation(filters: &MutationFilters, state: &MutationState) -> bool`

### `hash_key`

Returns the key as a JSON array string, for example for a log line.

**Signature:** `pub fn hash_key(key: &QueryKey) -> String`

## Load data early

### `use_prefetch_query`

Starts loading a query before a screen needs it. It returns nothing and does not report errors. A failed load is tried again 3 times by default.

**Signature:** `pub fn use_prefetch_query<T, E, F, Fut>(key: impl Into<QueryKey>, options: QueryOptions, fetcher: F) where T: 'static, E: 'static, F: Fn(QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static`

### `use_prefetch_infinite_query`

Starts loading the first page of an infinite query before a screen needs it. A failed load is tried again 3 times by default.

**Signature:** `pub fn use_prefetch_infinite_query<P, T, E, F, Fut>(key: impl Into<QueryKey>, options: InfiniteQueryOptions<P, T>, fetch_page: F) where P: Clone + 'static, T: 'static, E: 'static, F: Fn(P, QueryContext) -> Fut + 'static, Fut: Future<Output = Result<T, E>> + 'static`

## Handle errors

### `FetchQueryError`

Why a client method such as `QueryClient::fetch_query` returned no data.

**Signature:** `pub enum FetchQueryError<E>`

**Example**

<!-- sample: tests/api_examples.rs#fetch-query -->
```rust
async fn load_todos() -> Result<Vec<String>, FetchQueryError<String>> {
    query_client()
        .fetch_query("loaded-todos", QueryOptions::new(), |_ctx| fetch_todos())
        .await
}
```

| Variant | Shape | Summary |
|---|---|---|
| `Failed` | `Failed(E)` | The load failed with this error. |
| `Cancelled` | `Cancelled` | The load was cancelled before it had data. |

### `QueryError`

A ready-made error type for your fetcher. You can use any error type of your own instead, such as `String`.

**Signature:** `pub struct QueryError`

| Method | Signature | Summary |
|---|---|---|
| `new` | `fn new(kind: QueryErrorKind, message: impl Into<Arc<str>>) -> Self` | Creates an error. |
| `cancelled` | `fn cancelled(message: impl Into<Arc<str>>) -> Self` | Creates an error of the kind `Cancelled`. |
| `response` | `fn response(message: impl Into<Arc<str>>) -> Self` | Creates an error of the kind `Response`. |
| `transport` | `fn transport(message: impl Into<Arc<str>>) -> Self` | Creates an error of the kind `Transport`. |
| `unknown` | `fn unknown(message: impl Into<Arc<str>>) -> Self` | Creates an error of the kind `Unknown`. |
| `kind` | `fn kind(&self) -> QueryErrorKind` | Returns the kind. |
| `message` | `fn message(&self) -> &str` | Returns the message. |
| `message_arc` | `fn message_arc(&self) -> &Arc<str>` | Returns the message as a shared string. |
| `sanitized` | `fn sanitized(&self) -> Self` | Returns a copy that hides secrets, file paths, and email addresses in the message. |

Full details: [docs.rs](https://docs.rs/gpui-query/0.3.1/gpui_query/core/struct.QueryError.html).

### `QueryErrorKind`

What went wrong in a `QueryError`.

**Signature:** `pub enum QueryErrorKind`

| Variant | Summary |
|---|---|
| `Cancelled` | The request was cancelled. |
| `Response` | The server answered with an error. |
| `Transport` | The request did not reach the server. |
| `Unknown` | Anything else. |

Full details: [docs.rs](https://docs.rs/gpui-query/0.3.1/gpui_query/core/enum.QueryErrorKind.html).

### `use_query_error_reset_boundary`

Returns the control that a "Try again" button uses after `throw_on_error`.

**Signature:** `pub fn use_query_error_reset_boundary() -> QueryErrorResetBoundary`

### `QueryErrorResetBoundary`

Restarts failed queries. Get it from `use_query_error_reset_boundary`.

**Signature:** `pub struct QueryErrorResetBoundary`

| Method | Signature | Summary |
|---|---|---|
| `reset` | `fn reset(&self)` | Loads every failed query again. Call it before you reset the error view. |

## Watch activity

### `use_is_fetching`

Returns the number of matching queries loading right now. Use it for an app-wide loading sign.

**Signature:** `pub fn use_is_fetching(filters: impl Into<QueryFilters>) -> Memo<usize>`

### `use_is_mutating`

Returns the number of matching mutations running right now.

**Signature:** `pub fn use_is_mutating(filters: impl Into<MutationFilters>) -> Memo<usize>`

### `use_mutation_state`

Returns one value for every matching mutation. Use it to show a pending change on another screen.

**Signature:** `pub fn use_mutation_state<R>(filters: impl Into<MutationFilters>, select: impl Fn(&MutationState) -> R + 'static) -> Memo<Vec<R>> where R: PartialEq + 'static`

### `use_diagnostics`

Returns a live `ClientDiagnostic` that updates when the cache changes. Use it to build a debug screen.

**Signature:** `pub fn use_diagnostics() -> Memo<ClientDiagnostic>`

### `ClientDiagnostic`

A list of everything in the cache, for a debug screen.

**Signature:** `pub struct ClientDiagnostic`

| Field | Type | Summary |
|---|---|---|
| `query_count` | `usize` | How many queries are cached. |
| `mutation_count` | `usize` | How many mutations are tracked. |
| `queries` | `Vec<QueryDiagnostic>` | Every query, sorted by key. |
| `mutations` | `Vec<MutationDiagnostic>` | Every tracked mutation. |

### `QueryDiagnostic`

One query in the debug report.

**Signature:** `pub struct QueryDiagnostic`

| Field | Type | Summary |
|---|---|---|
| `key` | `String` | The key as one string, with parts joined by `::`. |
| `status` | `QueryStatus` | The detailed state of the query. |
| `cache_policy` | `String` | How long its data stays fresh, as readable text. |
| `cache_age_ms` | `Option<u64>` | Milliseconds since the last load ended, even if it failed, or since you last wrote data with the client. `None` before that, and after `invalidate` or a reset. For an infinite query, only a successful load restarts it, and `invalidate` does not clear it. |
| `cache_hits` | `u64` | How often a load found cached data it could use. |
| `retry_count` | `u32` | How many retries ran since the last successful load. A success sets it back to `0`. |

### `MutationDiagnostic`

One mutation in the debug report.

**Signature:** `pub struct MutationDiagnostic`

| Field | Type | Summary |
|---|---|---|
| `key` | `Option<String>` | The mutation key as one string, if you set one. |
| `status` | `MutationStatus` | The state of the mutation. |
| `retry_count` | `u32` | How many retries the current or last run made. After a failed run, it is one higher, because it also counts the last attempt. |

## React to every query and mutation

### `QueryClientConfig`

App-wide callbacks. Pass it to `QueryClient::set_config`.

**Signature:** `pub struct QueryClientConfig`

| Field | Type | Default | Summary |
|---|---|---|---|
| `query_cache` | `QueryCacheCallbacks` | empty | Callbacks for all queries. |
| `mutation_cache` | `MutationCacheCallbacks` | empty | Callbacks for all mutations. |

| Method | Signature | Default | Summary |
|---|---|---|---|
| `new` | `fn new() -> Self` |  | Creates a config without callbacks. |
| `query_cache` | `fn query_cache(self, callbacks: QueryCacheCallbacks) -> Self` | empty | Sets the callbacks for all queries. |
| `mutation_cache` | `fn mutation_cache(self, callbacks: MutationCacheCallbacks) -> Self` | empty | Sets the callbacks for all mutations. |

### `QueryCacheCallbacks`

Functions that run after any query in the app loads or fails. They do not run for infinite queries.

**Signature:** `pub struct QueryCacheCallbacks`

| Field | Type | Default | Summary |
|---|---|---|---|
| `on_error` | `Option<Rc<dyn Fn(&QueryState)>>` | `None` | Runs after a query fails. |
| `on_success` | `Option<Rc<dyn Fn(&QueryState)>>` | `None` | Runs after a query loads. |
| `on_settled` | `Option<Rc<dyn Fn(&QueryState)>>` | `None` | Runs after a query loads or fails. |

| Method | Signature | Default | Summary |
|---|---|---|---|
| `new` | `fn new() -> Self` |  | Creates an empty set of callbacks. |
| `on_error` | `fn on_error(self, f: impl Fn(&QueryState) + 'static) -> Self` | none | Runs `f` after a query fails, once all retries are used. |
| `on_success` | `fn on_success(self, f: impl Fn(&QueryState) + 'static) -> Self` | none | Runs `f` after a query loads. |
| `on_settled` | `fn on_settled(self, f: impl Fn(&QueryState) + 'static) -> Self` | none | Runs `f` after a query loads or fails. |

### `MutationCacheCallbacks`

Functions that run for every mutation in the app.

**Signature:** `pub struct MutationCacheCallbacks`

| Field | Type | Default | Summary |
|---|---|---|---|
| `on_mutate` | `Option<Rc<dyn Fn(&MutationState)>>` | `None` | Runs when a mutation starts. |
| `on_error` | `Option<Rc<dyn Fn(&MutationState)>>` | `None` | Runs after a mutation fails. |
| `on_success` | `Option<Rc<dyn Fn(&MutationState)>>` | `None` | Runs after a mutation succeeds. |
| `on_settled` | `Option<Rc<dyn Fn(&MutationState)>>` | `None` | Runs after a mutation succeeds or fails. |

| Method | Signature | Default | Summary |
|---|---|---|---|
| `new` | `fn new() -> Self` |  | Creates an empty set of callbacks. |
| `on_mutate` | `fn on_mutate(self, f: impl Fn(&MutationState) + 'static) -> Self` | none | Runs `f` when a mutation starts. |
| `on_error` | `fn on_error(self, f: impl Fn(&MutationState) + 'static) -> Self` | none | Runs `f` after a mutation fails, once all retries are used. |
| `on_success` | `fn on_success(self, f: impl Fn(&MutationState) + 'static) -> Self` | none | Runs `f` after a mutation succeeds. |
| `on_settled` | `fn on_settled(self, f: impl Fn(&MutationState) + 'static) -> Self` | none | Runs `f` after a mutation succeeds or fails. |

### `QueryCache`

The list of cached queries. Get it from `QueryClient::get_query_cache`.

**Signature:** `pub struct QueryCache`

| Method | Signature | Summary |
|---|---|---|
| `find` | `fn find(&self, key: impl Into<QueryKey>) -> Option<QueryState>` | Returns the state of the query with exactly this key. |
| `find_all` | `fn find_all(&self, filters: impl Into<QueryFilters>) -> Vec<QueryState>` | Returns the state of every matching query. |
| `get_all` | `fn get_all(&self) -> Vec<QueryState>` | Returns the state of every cached query. |
| `subscribe` | `fn subscribe(&self, f: impl Fn(&CacheEvent) + 'static) -> CacheSubscription` | Runs `f` each time a query is added or removed. Keep the result to stop later. |
| `clear` | `fn clear(&self)` | Removes every query and all restored data that is not used yet. |
| `remove` | `fn remove(&self, key: impl Into<QueryKey>)` | Removes the query with exactly this key. |

### `MutationCache`

The list of tracked mutations. Get it from `QueryClient::get_mutation_cache`.

**Signature:** `pub struct MutationCache`

| Method | Signature | Summary |
|---|---|---|
| `find` | `fn find(&self, filters: impl Into<MutationFilters>) -> Option<MutationState>` | Returns the oldest matching mutation. |
| `find_all` | `fn find_all(&self, filters: impl Into<MutationFilters>) -> Vec<MutationState>` | Returns every matching mutation, oldest first. |
| `get_all` | `fn get_all(&self) -> Vec<MutationState>` | Returns every tracked mutation, oldest first. |
| `subscribe` | `fn subscribe(&self, f: impl Fn(&MutationCacheEvent) + 'static) -> CacheSubscription` | Runs `f` each time a mutation is added or removed. Keep the result to stop later. |
| `clear` | `fn clear(&self)` | Removes every mutation that is not running. |
| `remove` | `fn remove(&self, filters: impl Into<MutationFilters>)` | Removes every matching mutation that is not running. |

### `CacheSubscription`

What `subscribe` returns. Call `stop` on it to stop listening.

**Signature:** `pub struct CacheSubscription`

| Method | Signature | Summary |
|---|---|---|
| `stop` | `fn stop(self)` | Stops listening. |

### `CacheEvent`

What a `QueryCache` listener receives.

**Signature:** `pub enum CacheEvent`

| Variant | Shape | Summary |
|---|---|---|
| `Added` | `Added(QueryKey)` | A query with this key was added. |
| `Removed` | `Removed(QueryKey)` | The query with this key was removed. |

### `MutationCacheEvent`

What a `MutationCache` listener receives.

**Signature:** `pub enum MutationCacheEvent`

| Variant | Shape | Summary |
|---|---|---|
| `Added` | `Added(MutationState)` | A mutation was added. |
| `Removed` | `Removed(MutationState)` | A mutation was removed. |

## Follow the connection and the app state

### `online_manager` function

Returns the app-wide `OnlineManager`.

**Signature:** `pub fn online_manager() -> OnlineManager`

### `OnlineManager`

Holds whether the device is online. Queries pause while it says offline. nsh-query does not watch the network by itself, so pass each change to `set_online`. On Linux, NSH 0.11.1 does not report the network status, so `network().online()` is always `true` there.

**Signature:** `pub struct OnlineManager`

| Method | Signature | Summary |
|---|---|---|
| `is_online` | `fn is_online(&self) -> bool` | Returns the last value you set. It starts as `true`. |
| `set_online` | `fn set_online(&self, online: bool)` | Tells nsh-query about a connection change. Paused requests continue when you pass `true`. |

### `focus_manager` function

Returns the app-wide `FocusManager`.

**Signature:** `pub fn focus_manager() -> FocusManager`

### `FocusManager`

Tells you whether the app is in the foreground.

**Signature:** `pub struct FocusManager`

| Method | Signature | Summary |
|---|---|---|
| `is_focused` | `fn is_focused(&self) -> bool` | Returns `false` only while the app is in the background. |

## Keep data after a restart

This section needs the `persist` feature.

### `persist_to_storage`

Saves every cached query that uses `QueryConfig::persist` in the app storage under `storage_key`.

**Signature:** `pub fn persist_to_storage(client: &QueryClient, storage_key: &str) -> Result<(), StorageFull>`

**Errors:** `StorageFull` when the app's storage would grow past 5 MB, or when the device or browser refuses the save. The last saved copy stays.

**Example**

<!-- sample: tests/api_examples.rs#persist -->
```rust
fn saved_todos() -> Query<Vec<String>, String> {
    let config = QueryConfig::<Vec<String>, String>::new().persist();
    use_query_config("saved-todos", config, |_ctx| fetch_todos())
}

fn save_cache() -> bool {
    persist_to_storage(&query_client(), "app-cache").is_ok()
}

fn restore_cache() -> bool {
    restore_from_storage(&query_client(), "app-cache")
}
```

### `persist_to_storage_with`

The same as `persist_to_storage`, with your own `PersistOptions`.

**Signature:** `pub fn persist_to_storage_with(client: &QueryClient, storage_key: &str, options: &PersistOptions) -> Result<(), StorageFull>`

**Errors:** `StorageFull` when the app's storage would grow past 5 MB, or when the device or browser refuses the save. The last saved copy stays.

### `restore_from_storage`

Loads the data saved by `persist_to_storage`. Call it before your first query. Returns `false` when there is nothing valid to load.

**Signature:** `pub fn restore_from_storage(client: &QueryClient, storage_key: &str) -> bool`

### `restore_from_storage_with`

The same as `restore_from_storage`, with your own options. It also returns `false` when `buster` differs or the data is older than `max_age`.

**Signature:** `pub fn restore_from_storage_with(client: &QueryClient, storage_key: &str, options: &PersistOptions, hydrate_options: &HydrateOptions) -> bool`

### `PersistOptions`

Settings for how long saved data stays valid.

**Signature:** `pub struct PersistOptions`

| Field | Type | Default | Summary |
|---|---|---|---|
| `max_age` | `Duration` | 24 hours | How old saved data can be. Older data is ignored. |
| `buster` | `String` | empty | A version text. Change it to ignore all data saved before. |

| Method | Signature | Default | Summary |
|---|---|---|---|
| `new` | `fn new() -> Self` |  | Creates options with every default listed here. |
| `max_age` | `fn max_age(self, max_age: Duration) -> Self` | 24 hours | Sets how old saved data can be. Older data is ignored. |
| `buster` | `fn buster(self, buster: impl Into<String>) -> Self` | empty | Sets a version text. Change it to ignore all data saved before. |

### `dehydrate`

Copies every cached query that uses `QueryConfig::persist`, and every paused mutation.

**Signature:** `pub fn dehydrate(client: &QueryClient) -> DehydratedState`

### `dehydrate_with`

The same as `dehydrate`, with options that pick what to copy.

**Signature:** `pub fn dehydrate_with(client: &QueryClient, options: &DehydrateOptions) -> DehydratedState`

### `DehydrateOptions`

Picks what `dehydrate_with` copies.

**Signature:** `pub struct DehydrateOptions`

| Field | Type | Default | Summary |
|---|---|---|---|
| `should_dehydrate_query` | `Rc<dyn Fn(&QueryState) -> bool>` | queries that have data | Returns `true` for each query to copy. |
| `should_dehydrate_mutation` | `Rc<dyn Fn(&MutationState) -> bool>` | paused mutations | Returns `true` for each mutation to copy. |

| Method | Signature | Default | Summary |
|---|---|---|---|
| `new` | `fn new() -> Self` |  | Creates options with every default listed here. |
| `should_dehydrate_query` | `fn should_dehydrate_query(self, f: impl Fn(&QueryState) -> bool + 'static) -> Self` | queries that have data | Sets which queries to copy. |
| `should_dehydrate_mutation` | `fn should_dehydrate_mutation(self, f: impl Fn(&MutationState) -> bool + 'static) -> Self` | paused mutations | Sets which mutations to copy. |

### `hydrate`

Loads a copy made by `dehydrate`. Each query picks up its saved data when a hook first uses it.

**Signature:** `pub fn hydrate(client: &QueryClient, state: DehydratedState)`

### `hydrate_with`

The same as `hydrate`, with options for the loaded queries.

**Signature:** `pub fn hydrate_with(client: &QueryClient, state: DehydratedState, options: &HydrateOptions)`

### `HydrateOptions`

Settings for loading saved data.

**Signature:** `pub struct HydrateOptions`

| Field | Type | Default | Summary |
|---|---|---|---|
| `query_defaults` | `Option<QueryOptions>` | `None` | Options to set as defaults for each loaded query. |

| Method | Signature | Default | Summary |
|---|---|---|---|
| `new` | `fn new() -> Self` |  | Creates options with every default listed here. |
| `query_defaults` | `fn query_defaults(self, options: QueryOptions) -> Self` | none | Sets default options for each loaded query. |

### `DehydratedState`

A copy of the cache that you can save. `dehydrate` makes it and `hydrate` loads it.

**Signature:** `pub struct DehydratedState`

| Field | Type | Summary |
|---|---|---|
| `queries` | `Vec<DehydratedQuery>` | The saved queries. |
| `mutations` | `Vec<DehydratedMutation>` | The saved mutations. |

### `DehydratedQuery`

One saved query.

**Signature:** `pub struct DehydratedQuery`

| Field | Type | Summary |
|---|---|---|
| `key` | `QueryKey` | The key of the query. |
| `value` | `Value` | Its data as JSON. |
| `updated_at` | `u64` | When the data last loaded, in Unix milliseconds. |

### `DehydratedMutation`

One saved paused mutation. It holds no input, so it cannot run again.

**Signature:** `pub struct DehydratedMutation`

| Field | Type | Summary |
|---|---|---|
| `mutation_key` | `Option<QueryKey>` | The key you set, if any. |
| `submitted_at` | `u64` | When it started, in Unix milliseconds. |

### `use_is_restoring`

Always `false` today, because a restore finishes at once. It is there to match the TSX API.

**Signature:** `pub fn use_is_restoring() -> Memo<bool>`

## Follow HTTP cache headers

This section needs the `http-cache` feature.

### `HttpCache`

Fetches a URL and follows the cache headers of the server. It keeps each answer by its exact URL and never deletes old ones. It stores only answers with status `200` that the server allows it to cache.

**Signature:** `pub struct HttpCache<B: HttpBackend>`

**Errors:** `fetch` returns `HttpError::Backend` when your HTTP client fails. It returns `NotModifiedWithoutCachedBody` when the server answers `304` but nothing is cached. It returns `Poisoned` when another thread panicked while it used the cache.

**Panics:** `fetch` panics in web builds, because it reads the system clock.

| Method | Signature | Summary |
|---|---|---|
| `new` | `fn new(backend: B) -> Self` | Creates a cache around your HTTP client. |
| `fetch` | `async fn fetch(&self, url: &str) -> Result<(Bytes, CachePolicy, Option<CacheMeta>), HttpError>` | Returns the body and how long it stays fresh. When the server answers `304`, it returns the body from before. |

Full details: [docs.rs](https://docs.rs/gpui-query-http/0.1.0/gpui_query_http/cache/struct.HttpCache.html).

### `HttpBackend`

Your own HTTP client, as `HttpCache` calls it. You write the two items below.

**Signature:** `pub trait HttpBackend: Send + Sync`

| Item | Signature | Summary |
|---|---|---|
| `Error` | `type Error: std::error::Error + Send + Sync + 'static` | The error type of your HTTP client. |
| `fetch` | `fn fetch(&self, url: &str, conditionals: Conditionals) -> impl Future<Output = Result<BackendResponse, Self::Error>> + MaybeSend` | Sends one request. Add the headers from `conditionals` to it. |

Full details: [docs.rs](https://docs.rs/gpui-query-http/0.1.0/gpui_query_http/backend/trait.HttpBackend.html).

## Types from other crates

Some types on this page come from the crates [gpui-query](https://docs.rs/gpui-query/0.3.1) and [gpui-query-http](https://docs.rs/gpui-query-http/0.1.0). nsh-query exports only the ones with a heading above.

Signatures also use the types below. Import them from the path shown. All other types come from the Rust standard library.

| Name | Import | Summary |
|---|---|---|
| `JsonValue` | `nsh_core::JsonValue` | Any JSON value. It is `serde_json::Value` under another name. |
| `Memo` | `nsh_core::prelude::Memo` | A value that your view follows. Read it with `get()`. |
| `StorageFull` | `nsh_core::storage::StorageFull` | The error when a save would take the app's storage past 5 MB, or the device or browser refuses it. |
| `Value` | `serde_json::Value` | Any JSON value. |
| `Serialize` | `serde::Serialize` | Lets your type be turned into JSON. Add it with `derive`. |
| `DeserializeOwned` | `serde::de::DeserializeOwned` | Lets your type be read from JSON. Derive `serde::Deserialize` to get it. |
| `Bytes` | `bytes::Bytes` | The body of an HTTP response. |
| `Conditionals` | `gpui_query_http::Conditionals` | The `etag` and date to send, so the server can answer that nothing changed. |
| `BackendResponse` | `gpui_query_http::BackendResponse` | The status, headers, and body that your `HttpBackend` returns. |
| `CacheMeta` | `gpui_query_http::CacheMeta` | What `HttpCache` remembers about a response, such as its `etag`. |
| `HttpError` | `gpui_query_http::HttpError` | Why `HttpCache::fetch` failed. |
| `MaybeSend` | `gpui_query_http::MaybeSend` | The same as `Send`, except on the web, where it asks for nothing. |
