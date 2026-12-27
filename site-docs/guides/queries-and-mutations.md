---
title: Queries & Mutations
summary: Keys, fetching, status, stale/GC, retries, parallel queries, pagination, mutations, invalidation, optimistic updates, and prefetching.
---

## Query keys

<!-- sample-pair: examples/docs-tsx/src/guide_query_keys.tsx | examples/docs-rust/src/guide_query_keys.rs -->
```tsx
import { Text } from "nsh";
import { createQuery, queryOptions, useQueryClient } from "nsh-query";

export const todoListOptions = (filter: "all" | "open") =>
  queryOptions({
    queryKey: ["todos", { filter }] as const,
    queryFn: ({ signal }) =>
      fetch(`https://api.example.com/todos?filter=${filter}`, { signal }).then((r) =>
        r.json() as Promise<string[]>,
      ),
    staleTime: 30_000,
  });

export function OpenTodoCount() {
  const client = useQueryClient();
  const todos = createQuery(() => todoListOptions("open"));

  return (
    <Text role="button" onPress={() => client.invalidateQueries({ queryKey: ["todos"] })}>
      {`${todos.data?.length ?? 0} open`}
    </Text>
  );
}
```
```rust
use nsh_core::prelude::*;
use nsh_query::{QueryKey, QueryOptions, query_client, use_query_with};

pub fn todo_key(filter: &str) -> QueryKey {
    QueryKey::from(["todos", filter])
}

#[component]
pub fn OpenTodoCount() -> impl IntoElement {
    let client = query_client();
    let todos = use_query_with::<Vec<String>, String, _, _>(
        todo_key("open"),
        QueryOptions::new(),
        |_ctx| async { Ok(vec!["Write docs".to_owned()]) },
    );

    text(move || format!("{} open", todos.with(|list| list.map_or(0, Vec::len))))
        .on_press(move || client.invalidate("todos"))
}
```

### How keys match

- **TSX**: keys are readonly arrays of JSON-serializable values (strings, numbers, plain objects). `query-core` hashes them with `hashKey`, sorting object keys so `{ a: 1, b: 2 }` and `{ b: 2, a: 1 }` produce the same entry.
- **Rust**: keys are `QueryKey` values (string parts, implementing `From` for `&str`, `[&str; N]`, `String`, `Vec<&str>`, and `Vec<String>`, or constructed via `QueryKey::new(...)`). Entries are keyed by `(TypeId::of::<(T, E)>(), QueryKey)` inside the client, so two queries with the same key and different `(T, E)` types are separate entries.

### Prefix matching vs exact matching

By default, `invalidateQueries` / `invalidate_queries`, `refetchQueries` / `refetch_queries`, `cancelQueries` / `cancel_queries`, and `removeQueries` / `remove_queries` match by prefix:

- Prefix `["todos"]` matches `["todos"]`, `["todos", "open"]`, and `["todos", { filter: "open" }]`.
- Set `exact: true` in `QueryFilters` (TSX or Rust) to match only the exact key.

### Hashing keys

- **TSX**: `hashKey(queryKey)` returns the canonical JSON hash string used by `QueryCache`. You can pass a custom `queryKeyHashFn` per query or client default.
- **Rust**: `hash_key(&key)` returns a JSON array string such as `["a","b"]` for logs or external storage. Rust cache lookups compare `QueryKey` by value (`Eq`), so there is no `queryKeyHashFn`.

### Reactive keys

When a key depends on a signal or prop:

- **TSX**: wrap options in an accessor `() => ({ queryKey: ["users", id()], ... })`.
- **Rust**: use `use_query_by` or `use_query_by_config` with a closure `move || QueryKey::new(["users".to_owned(), id.get()])`.

### Reuse options with `queryOptions` (TSX)

In TSX, `queryOptions` returns its argument unchanged while preserving TypeScript data and error tags across `useQuery`, `prefetchQuery`, `getQueryData`, and `setQueryData`.

---

## Query functions & cancellation

<!-- sample-pair: examples/docs-tsx/src/guide_query_fn.tsx | examples/docs-rust/src/guide_query_fn.rs -->
```tsx
import { Text, View } from "nsh";
import { createQuery, useQueryClient } from "nsh-query";

interface User {
  id: string;
  name: string;
}

async function fetchUser(id: string, signal: AbortSignal): Promise<User> {
  const res = await fetch(`https://api.example.com/users/${id}`, { signal });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.json() as Promise<User>;
}

export function UserProfile(props: { id: string }) {
  const client = useQueryClient();
  const user = createQuery<User, Error>(() => ({
    queryKey: ["users", props.id],
    queryFn: ({ signal }) => fetchUser(props.id, signal),
  }));

  return (
    <View>
      <Text>{user.isError ? user.error.message : (user.data?.name ?? "Loading...")}</Text>
      <Text role="button" onPress={() => client.cancelQueries({ queryKey: ["users", props.id] })}>
        Cancel
      </Text>
    </View>
  );
}
```
```rust
use nsh_core::prelude::*;
use nsh_query::{QueryContext, QueryKey, QueryOptions, query_client, use_query_by};

async fn fetch_user(ctx: QueryContext) -> Result<String, String> {
    if ctx.signal.is_cancelled() {
        return Err("cancelled".to_owned());
    }
    let id = ctx.key.parts().get(1).map_or("0", |part| part.as_ref());
    Ok(format!("User {id}"))
}

pub fn user_profile(id: String) -> impl IntoElement {
    let key = QueryKey::new(["users".to_owned(), id]);
    let cancel_key = key.clone();
    let client = query_client();
    let user = use_query_by::<String, String, _, _, _>(
        move || key.clone(),
        QueryOptions::new(),
        fetch_user,
    );

    view()
        .child(text(move || match user.error() {
            Some(err) => err,
            None => user.data().unwrap_or_else(|| "Loading...".to_owned()),
        }))
        .child(text("Cancel").on_press(move || client.cancel_queries(cancel_key.clone())))
}
```

### Return errors explicitly

`fetch` does not reject on HTTP 4xx or 5xx responses. Check `res.ok` and throw (TSX) or return `Err(error)` (Rust) so `nsh-query` enters its retry and error flow.

### What the fetcher receives

- **TSX (`QueryFunctionContext`)**: `{ queryKey, signal, meta, client, pageParam, direction }`.
- **Rust (`QueryContext`)**: `{ key, signal, meta, client, direction }`. For infinite queries, `page_param` is the first argument of the fetcher and `direction` is `Some(PageDirection::Next)` or `Some(PageDirection::Previous)`. For normal queries, `direction` is `None`.

### Request policy (Rust)

Rust exposes `QueryOptions::request(RequestPolicy)`:

- `RequestPolicy::IgnoreWhileLoading` (default): calling `refetch()` while a request is already running drops the new request.
- `RequestPolicy::LatestWins`: cancels the in-flight request and starts the new one.

`QueryClient::invalidate_queries` temporarily uses `LatestWins` when reloading an observed query so the invalidated request always replaces a stale in-flight load.

### Cancellation

- **TSX**: pass `signal` directly to `fetch(..., { signal })`. Calling `client.cancelQueries({ queryKey })` aborts the signal and rejects the underlying retryer with `CancelledError`. Check `error instanceof CancelledError` or `isCancelledError(error)` if awaiting `fetchQuery`.
- **Rust**: `ctx.signal` is a `QuerySignal` from `gpui-query`. Cancelling via `client.cancel_queries(filters)` cancels the running task, cancels `ctx.signal`, clears `fetch_status`, keeps existing cached data, and drops late responses. Calling `client.fetch_query(...)` on a cancelled load with no data returns `Err(FetchQueryError::Cancelled)`. Note that changing a reactive query key in Rust does **not** automatically abort the previous key's request — call `client.cancel_queries(old_key)` if needed.

### Passing `meta`

Attach arbitrary metadata via `meta` on `QueryOptions` (TSX or Rust) or `InfiniteQueryOptions::meta` (Rust). It arrives on `ctx.meta` inside the fetcher (`Option<nsh_core::JsonValue>` in Rust).

### Fetchers without context (Rust)

Use `use_query_unsignalled` or `use_query_unsignalled_opts` when your fetcher takes `|| async { ... }` with no `QueryContext`.

### Manual queries (Rust)

Use `use_query_manual` or `use_query_manual_opts` when you want to observe a key without fetching on mount or key changes. The fetcher runs only when you call `query.refetch()`.

---

## Status & fetch status

<!-- sample-pair: examples/docs-tsx/src/guide_status.tsx | examples/docs-rust/src/guide_status.rs -->
```tsx
import { Text, View } from "nsh";
import { createQuery } from "nsh-query";

export function StatusScreen() {
  const items = createQuery<string[], Error>(() => ({
    queryKey: ["items"],
    queryFn: ({ signal }) =>
      fetch("https://api.example.com/items", { signal }).then((r) => r.json() as Promise<string[]>),
  }));

  return (
    <View class="gap-2">
      <Text>
        {items.isPending
          ? items.isPaused
            ? "Waiting for network..."
            : "Loading..."
          : items.isError
            ? `Error: ${items.error.message}`
            : items.data.length === 0
              ? "No items yet."
              : `${items.data.length} items`}
      </Text>
      <Text>{items.isRefetching ? "Refreshing..." : ""}</Text>
    </View>
  );
}
```
```rust
use nsh_core::prelude::*;
use nsh_query::{Status, use_query};

#[component]
pub fn StatusScreen() -> impl IntoElement {
    let items = use_query::<Vec<String>, String, _, _>("items", |_ctx| async {
        Ok(vec!["one".to_owned()])
    });

    view()
        .gap_2()
        .child(text(move || match items.status_v5() {
            Status::Pending => {
                if items.is_paused() {
                    "Waiting for network...".to_owned()
                } else {
                    "Loading...".to_owned()
                }
            }
            Status::Error => match items.error() {
                Some(err) if !err.is_empty() => format!("Error: {err}"),
                _ => "Request failed".to_owned(),
            },
            Status::Success => items.with(|list| match list {
                Some(v) if v.is_empty() => "No items yet.".to_owned(),
                Some(v) => format!("{} items", v.len()),
                None => "No items yet.".to_owned(),
            }),
        }))
        .child(text(move || {
            if items.is_refetching() {
                "Refreshing..."
            } else {
                ""
            }
        }))
}
```

### Two independent axes

A query has two separate state values:

1. **Data status** (`status` in TSX, `status_v5()` in Rust):
   - `pending`: no data yet.
   - `success`: data is present (stays `success` during background refetches).
   - `error`: the last fetch failed (existing data remains if it was a refetch error).
2. **Fetch status** (`fetchStatus` in TSX, `fetch_status()` in Rust):
   - `fetching`: a request is running now.
   - `paused`: a request wants to run, but is waiting for connectivity (`onlineManager`).
   - `idle`: nothing is running.

### Mapping states to UI

| Condition | UI to render |
|---|---|
| `isPending && isPaused` | Offline message ("Waiting for network...") |
| `isLoading` (`isPending && isFetching`) | Full-screen or inline loading spinner |
| `isLoadingError` (`isError && !hasData`) | Blocking error with retry button |
| `isSuccess` and empty array | Empty state ("No items yet.") |
| `isRefetching` (`isFetching && !isPending`) | Keep cached data visible; show subtle refresh indicator |
| `isRefetchError` (`isError && hasData`) | Keep cached data visible; show non-blocking warning banner |

### Rust caveat: `status()` vs `status_v5()`

In Rust, `Query::status()` still returns `gpui-query`'s `QueryStatus` for backward compatibility. Use `query.status_v5()` when you want exact TanStack v5 semantics (`Status::Pending`, `Status::Success`, `Status::Error`).

`Query::is_pending()`, `Query::is_success()`, `Query::is_error()`, `Query::is_failure()`, `Query::is_loading()`, `Query::is_loading_error()`, `Query::is_refetch_error()`, and `Query::is_refetching()` all read `status_v5()`.

---

## Stale time, GC & refetching

<!-- sample-pair: examples/docs-tsx/src/guide_stale_refetch.tsx | examples/docs-rust/src/guide_stale_refetch.rs -->
```tsx
import { Text } from "nsh";
import { createQuery } from "nsh-query";

export function LiveMetrics() {
  const metrics = createQuery<{ activeUsers: number }>(() => ({
    queryKey: ["metrics"],
    queryFn: ({ signal }) =>
      fetch("https://api.example.com/metrics", { signal }).then(
        (r) => r.json() as Promise<{ activeUsers: number }>,
      ),
    staleTime: 30_000,
    gcTime: 5 * 60_000,
    refetchOnWindowFocus: true,
    refetchOnReconnect: true,
    refetchInterval: 15_000,
    refetchIntervalInBackground: false,
  }));

  return <Text>{`${metrics.data?.activeUsers ?? 0} active`}</Text>;
}
```
```rust
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{QueryOptions, RefetchTrigger, use_query_with};

#[component]
pub fn LiveMetrics() -> impl IntoElement {
    let metrics = use_query_with::<u32, String, _, _>(
        "metrics",
        QueryOptions::new()
            .stale_time(Duration::from_secs(30))
            .gc_time(Duration::from_secs(300))
            .refetch_on_window_focus(RefetchTrigger::IfStale)
            .refetch_on_reconnect(RefetchTrigger::IfStale)
            .refetch_interval(Duration::from_secs(15))
            .refetch_interval_in_background(false),
        |_ctx| async { Ok(42) },
    );

    text(move || format!("{} active", metrics.data().unwrap_or(0)))
}
```

### Stale time vs GC time

- **`staleTime` / `stale_time`** controls **freshness**: while data is fresh, mounting a new observer or refocusing the app reuses the cached value without fetching. Once stale, the cached value is still shown immediately while a background refetch runs. Each observer judges freshness by its own `stale_time`, in both languages. In Rust, a policy returned with `Fetched::with_policy` applies to every observer of that key.
- **During a refetch**, `error()` keeps the last error while cached data exists. Without data, the status returns to pending and `error()` is empty. Cancelling the refetch restores the previous state.
- **`gcTime` / `gc_time`** controls **retention**: while at least one observer is mounted, the entry stays in memory forever. When the last observer unmounts (or for unobserved `set_data`, `prefetch`, `fetch_query`, or infinite entries immediately upon creation), a timer removes it after `gcTime` (default 5 minutes).

### Focus refetching

Both TSX (`QueryClientProvider`) and Rust (`focus_manager()`) follow NSH's `lifecycle()`:

- `Active` and `Inactive` (visible without input focus) both count as **focused**.
- Only `Background` counts as **unfocused**.

When the app returns from `Background`, queries refetch according to `refetchOnWindowFocus` (TSX) or `refetch_on_foreground` / alias `refetch_on_window_focus` (Rust: `RefetchTrigger::IfStale`, `Always`, or `Never`).

In TSX, focus tracking on the global `focusManager` is reference-counted across mounted `QueryClientProvider` instances, so unmounting one provider leaves focus tracking active while another remains mounted.

### Mount and reconnect refetching

- **`refetchOnMount` / `refetch_on_mount`**: defaults to `true` / `IfStale` when data exists. When there is no data yet, mount loads unless `retryOnMount` / `retry_on_mount` is `false` and the previous attempt ended in error.
- **`refetchOnReconnect` / `refetch_on_reconnect`**: defaults to `true` / `IfStale`. Runs when `onlineManager` transitions from offline (`false`) to online (`true`).

### Polling with `refetchInterval`

- Pass a fixed duration (`15_000` ms in TSX, `Duration::from_secs(15)` in Rust) or a function (`refetchInterval: (query) => ...` in TSX, `refetch_interval_fn(|| Some(Duration))` in Rust).
- In Rust, `refetch_interval_fn` is called again after each fetch settles and stops permanently when it returns `None`.
- By default, polling pauses while the app is in `Background` and continues while `Inactive` or `Active`. Set `refetchIntervalInBackground: true` / `refetch_interval_in_background(true)` to keep polling in the background.

### Server-driven freshness (Rust)

In Rust, `use_query_with_policy` and `QueryClient::fetch_query_with_policy` let the fetcher return `Fetched::with_policy(data, CachePolicy)`, replacing the entry's cache policy on success. `CachePolicy::StaleWhileRevalidate { ttl_ms, stale_ms }` is also supported via `QueryOptions::stale_while_revalidate(ttl, stale)`.

---

## Retries & backoff

<!-- sample-pair: examples/docs-tsx/src/guide_retries.tsx | examples/docs-rust/src/guide_retries.rs -->
```tsx
import { Text } from "nsh";
import { createQuery } from "nsh-query";

class HttpError extends Error {
  constructor(readonly status: number) {
    super(`HTTP ${status}`);
  }
}

export function ResilientProfile(props: { id: string }) {
  const profile = createQuery<{ name: string }, HttpError>(() => ({
    queryKey: ["profile", props.id],
    queryFn: async ({ signal }) => {
      const res = await fetch(`https://api.example.com/users/${props.id}`, { signal });
      if (!res.ok) throw new HttpError(res.status);
      return res.json() as Promise<{ name: string }>;
    },
    retry: (failureCount, error) => error.status !== 404 && failureCount < 3,
    retryDelay: (attempt) => Math.min(1000 * 2 ** attempt, 10_000),
  }));

  return (
    <Text>
      {profile.isError
        ? profile.error.message
        : profile.data?.name ?? `Attempt ${profile.failureCount + 1}`}
    </Text>
  );
}
```
```rust
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{QueryConfig, QueryOptions, RetryPolicy, use_query_config};

pub fn resilient_profile(id: String) -> impl IntoElement {
    let config =
        QueryConfig::<String, String>::from(QueryOptions::new().retry(RetryPolicy::new(3)))
            .retry_if(|failure_count, error: &String| error != "not-found" && failure_count < 3)
            .retry_delay(|attempt, _error: &String| {
                let ms = (1_000_u64.saturating_mul(1_u64 << attempt.min(4))).min(10_000);
                Duration::from_millis(ms)
            });

    let profile =
        use_query_config::<String, String, _, _>(["profile", id.as_str()], config, |_ctx| async {
            Ok("Ada".to_owned())
        });

    text(move || match profile.error() {
        Some(err) => err,
        None => profile
            .data()
            .unwrap_or_else(|| format!("Attempt {}", profile.failure_count() + 1)),
    })
}
```

### Defaults

- **TSX queries**: retries 3 times (4 total attempts) with delay `Math.min(1000 * 2 ** failureCount, 30_000)`.
- **Rust queries**: uses `RetryPolicy::default()` from `gpui-query`.
- **Mutations (both)**: no retries by default.
- **`client.query` (both)**: no retries by default unless `retry` is explicitly set (in Rust, `RetryPolicy::no_retries()` replaces `RetryPolicy::default()`).

### Stopping retries early

Both languages pass the **number of failures before this attempt** (`0` on the first failure) and the error:

- **TSX**: `retry: (failureCount, error) => boolean`, or `retry: false` / a number.
- **Rust**: `QueryConfig::retry_if(|failure_count, error: &E| bool)`, or `QueryOptions::retry(RetryPolicy::no_retries())` / `RetryPolicy::new(n).with_delay(ms)`.

In TSX, `retry` and `retryDelay` can live directly on `useQuery` options. In Rust, `retry_if` and `retry_delay` carry the error type `E`, so they live on `QueryConfig<T, E>` (passed to `use_query_config` or `use_query_by_config`).

> [!WARNING]
> In Rust, `retry_if` **replaces** the retry count limit completely — `RetryPolicy::new(3)` is ignored once a `retry_if` predicate is set. Always check `failure_count < max` inside the predicate, or transient errors will retry forever.

### Custom retry delay

- **TSX**: `retryDelay: (attemptIndex, error) => ms` (or a fixed number in ms).
- **Rust**: `QueryConfig::retry_delay(|attempt, error: &E| Duration)` (queries) or `MutationOptions::retry_delay(|attempt, error: &E| Duration)` (mutations).

### Tracking failures in the UI

While retries are running:

- `status` / `status_v5()` remains `pending` (for an initial load with no data yet).
- `failureCount` / `failure_count()` increments after each failed attempt and resets on success or the start of a new load.
- `failureReason` / `failure_reason()` holds the latest attempt's error during retries and the final error once retries are exhausted.
- In Rust, `Query::retry_count()` reads `gpui-query`'s retry counter.

---

## Dependent & parallel queries

<!-- sample-pair: examples/docs-tsx/src/guide_dependent_parallel.tsx | examples/docs-rust/src/guide_dependent_parallel.rs -->
```tsx
import { Text, View } from "nsh";
import { createQueries, createQuery, skipToken } from "nsh-query";

interface User {
  id: string;
  name: string;
}

export function UserProjects(props: { userId: string | null }) {
  const user = createQuery<User>(() => ({
    queryKey: ["user", props.userId],
    queryFn: props.userId
      ? ({ signal }) =>
          fetch(`https://api.example.com/users/${props.userId}`, { signal }).then(
            (r) => r.json() as Promise<User>,
          )
      : skipToken,
  }));

  const details = createQueries(() => ({
    queries: ["summary", "settings"].map((section) => ({
      queryKey: ["user", user.data?.id, section],
      queryFn: ({ signal }: { signal: AbortSignal }) =>
        fetch(`https://api.example.com/users/${user.data?.id}/${section}`, { signal }).then(
          (r) => r.json() as Promise<{ label: string }>,
        ),
      select: (data: { label: string }) => data.label,
      enabled: Boolean(user.data?.id),
    })),
  }));

  return (
    <View>
      <Text>{user.data?.name ?? "No user"}</Text>
      <Text>{details[0]?.data ?? "..."}</Text>
      <Text>{details[1]?.data ?? "..."}</Text>
    </View>
  );
}
```
```rust
use nsh_core::prelude::*;
use nsh_query::{QueryOptions, use_queries, use_query_with};

pub fn user_projects(user_id: Signal<Option<String>>) -> impl IntoElement {
    let user = use_query_with::<String, String, _, _>(
        "user",
        QueryOptions::new().enabled(move || user_id.get().is_some()),
        move |_ctx| {
            let id = user_id.get_untracked();
            async move {
                let Some(id) = id else {
                    return Err("missing user id".to_owned());
                };
                Ok(format!("Ada ({id})"))
            }
        },
    );

    let details = use_queries::<String, String, _, _, _>(
        vec![
            (
                "summary",
                QueryOptions::new().enabled(move || user.data().is_some()),
            ),
            (
                "settings",
                QueryOptions::new().enabled(move || user.data().is_some()),
            ),
        ],
        |ctx| async move { Ok(ctx.key.parts()[0].to_string()) },
    );
    let (summary, settings) = (details[0], details[1]);

    view()
        .child(text(move || {
            user.data().unwrap_or_else(|| "No user".to_owned())
        }))
        .child(text(move || {
            summary.data().unwrap_or_else(|| "...".to_owned())
        }))
        .child(text(move || {
            settings.data().unwrap_or_else(|| "...".to_owned())
        }))
}
```

### Dependent and conditional queries

Wait for prerequisite data or user input before firing a request:

- **TSX**: pass `enabled: Boolean(id())` or pass `queryFn: id() ? (...) => ... : skipToken` (type-safe when `id` may be nullish).
- **Rust**: pass `QueryOptions::new().enabled(move || id.get().is_some())`. Reading a signal inside the `enabled` closure makes it reactive — the query starts as soon as the closure returns `true`. Disabled queries report `is_enabled() == false` and `is_stale() == false`. Note that `enabled(false)` in Rust gates automatic triggers (invalidation, reset, `refetch_queries`, reconnect, foreground, and interval); keep your fetcher safe when prerequisite IDs are missing in case of manual `refetch()` or a race right as inputs change.

If you want to observe a cache entry and **never** fetch automatically (even when enabled), use:

- **TSX**: `enabled: false` with manual `refetch()`.
- **Rust**: `use_query_manual` / `use_query_manual_opts` (runs its fetcher only when `refetch()` is called), or `QueryOptions::new().subscribed(false)` (reads the cache without observing or stopping cache-map eviction, though it holds the entry from disposal until unmount).

### Parallel queries

- **TSX (`createQueries` / `useQueries`)**: accepts an array of independent query options (each with its own `queryKey` and `queryFn`). Without `combine`, it returns an array-like proxy where `results[i].field` tracks only that index and field. With `combine`, `combine` must return an **object or array** (returning a primitive throws `NshQueryError` with code `ERR_NSH_QUERY_COMBINE_VALUE`), and reads subscribe to the whole combined result. The presence of `combine` is read once when the hook is called.
- **Rust (`use_queries` / `use_queries_combined`)**: accepts `Vec<(K, QueryOptions)>` and one shared fetcher that inspects `context.key`. Each `Query<T, E>` in the returned `Vec` is tracked independently. Use `use_queries_combined` to derive a `Memo<R>` across all results.

---

## Select & fine-grained updates

<!-- sample-pair: examples/docs-tsx/src/guide_select_fine.tsx | examples/docs-rust/src/guide_select_fine.rs -->
```tsx
import { Text, View } from "nsh";
import { createQuery } from "nsh-query";

interface Profile {
  id: string;
  name: string;
  bio: string;
}

export function ProfileNameOnly(props: { id: string }) {
  const name = createQuery<Profile, Error, string>(() => ({
    queryKey: ["profile", props.id],
    queryFn: ({ signal }) =>
      fetch(`https://api.example.com/users/${props.id}`, { signal }).then(
        (r) => r.json() as Promise<Profile>,
      ),
    select: (profile) => profile.name,
  }));

  return (
    <View>
      <Text>{name.data ?? "Loading..."}</Text>
      <Text>{name.isFetching ? "Syncing..." : "Idle"}</Text>
    </View>
  );
}
```
```rust
use nsh_core::prelude::*;
use nsh_query::{QueryOptions, use_query_select, use_query_with};

#[derive(Clone, PartialEq)]
pub struct Profile {
    pub id: String,
    pub name: String,
}

pub fn profile_name_only(id: String) -> impl IntoElement {
    let name = use_query_select::<Profile, String, String, _, _>(
        ["profile", id.as_str()],
        QueryOptions::new(),
        |_ctx| async {
            Ok(Profile {
                id: "1".to_owned(),
                name: "Ada".to_owned(),
            })
        },
        |profile| profile.name.clone(),
    );

    let status = use_query_with::<Profile, String, _, _>(
        ["profile", id.as_str()],
        QueryOptions::new(),
        |_ctx| async {
            Ok(Profile {
                id: "1".to_owned(),
                name: "Ada".to_owned(),
            })
        },
    );

    view()
        .child(text(move || {
            name.get().unwrap_or_else(|| "Loading...".to_owned())
        }))
        .child(text(move || {
            if status.is_fetching() {
                "Syncing..."
            } else {
                "Idle"
            }
        }))
}
```

### How fine-grained tracking works

- **TSX**: each result property is a getter backed by its own `computed()` memo. Reading `query.data` in one `<Text>` and `query.isFetching` in another keeps the `data` binding asleep when a background refetch starts. Do not destructure `const { data } = createQuery(...)` at the top of a component, or you read once and lose reactivity.
- **Rust**: each `Query`, `Mutation`, and `InfiniteQuery` field reads its own memo, so changing fetch status does not wake a binding reading `data()`.

This behavior is verified by run counters in `tests/fine_grained.rs` (Rust) and `examples/tsx-app/tests/fine.test.tsx` (TSX).

### Transforming data with `select`

- **TSX**: pass `select: (data) => derived` to `createQuery` / `useQuery`. The full response stays in the cache, and `query.data` returns the selected value.
- **Rust**: use `query.select(|data| derived)` or `use_query_select(key, options, fetcher, |data| derived)`. Both return a `Memo<Option<U>>` (`U: PartialEq`), so downstream bindings wake only when the selected value actually changes.

For `QueryClient` imperative calls in Rust, `client.query_selected(key, config, fetcher, select)` applies `select` before returning.

### Structural sharing

- **TSX**: `@tanstack/query-core` runs `replaceEqualDeep` by default so unchanged objects keep their identity across refetches.
- **Rust**: structural sharing is off by default because `T` is not required to implement `PartialEq`. Opt in via `QueryConfig::structural_sharing(|old: &T, new: &T| old == new)`. When equal, `data()` bindings stay asleep.

### Reading non-`Clone` values in Rust

Use `query.with(|opt| ...)` or `client.with_query_data::<T, E, _>(key, |data| ...)` to borrow cached data by reference without cloning `T`.

---

## Placeholder & initial data

Seed a query with `initialData` (stored in cache) when you already have a valid value:

<!-- sample-pair: examples/docs-tsx/src/guide_initial_data.tsx | examples/docs-rust/src/guide_initial_data.rs -->
```tsx
import { Text, View } from "nsh";
import { createQuery } from "nsh-query";

interface Article {
  id: string;
  title: string;
}

export function ArticleInitialDataView(props: { id: string; seededAt: number }) {
  const article = createQuery<Article>(() => ({
    queryKey: ["article", props.id],
    queryFn: ({ signal }) =>
      fetch(`https://api.example.com/articles/${props.id}`, { signal }).then(
        (r) => r.json() as Promise<Article>,
      ),
    initialData: { id: props.id, title: "Draft title" },
    initialDataUpdatedAt: props.seededAt,
    staleTime: 60_000,
  }));

  return (
    <View>
      <Text>{article.data.title}</Text>
      <Text>{article.isStale ? "Stale" : "Fresh"}</Text>
    </View>
  );
}
```
```rust
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{QueryConfig, QueryKey, QueryOptions, use_query_by_config};

pub fn article_initial_data_view(id: Signal<String>, seeded_at_ms: u64) -> impl IntoElement {
    let config = QueryConfig::<String, String>::from(
        QueryOptions::new()
            .stale_time(Duration::from_secs(60))
            .initial_data_updated_at(seeded_at_ms),
    )
    .initial_data(|| "Draft title".to_owned());

    let article = use_query_by_config::<String, String, _, _, _>(
        move || QueryKey::new(["article".to_owned(), id.get()]),
        config,
        |ctx| async move { Ok(format!("Article {}", ctx.key.parts()[1])) },
    );

    view()
        .child(text(move || article.data().unwrap_or_default()))
        .child(text(
            move || {
                if article.is_stale() { "Stale" } else { "Fresh" }
            },
        ))
}
```

Keep the previous key's value on screen with `placeholderData: keepPreviousData` (TSX) or `.keep_previous_data()` (Rust) while the next key loads:

<!-- sample-pair: examples/docs-tsx/src/guide_placeholder_initial.tsx | examples/docs-rust/src/guide_placeholder_initial.rs -->
```tsx
import { Text, View } from "nsh";
import { createQuery, keepPreviousData } from "nsh-query";

interface Article {
  id: string;
  title: string;
}

export function ArticleView(props: { id: string }) {
  const article = createQuery<Article>(() => ({
    queryKey: ["article", props.id],
    queryFn: ({ signal }) =>
      fetch(`https://api.example.com/articles/${props.id}`, { signal }).then(
        (r) => r.json() as Promise<Article>,
      ),
    staleTime: 60_000,
    placeholderData: keepPreviousData,
  }));

  return (
    <View>
      <Text>{article.data?.title ?? "Loading..."}</Text>
      <Text>{article.isPlaceholderData ? "Previous page" : "Current"}</Text>
    </View>
  );
}
```
```rust
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{QueryKey, QueryOptions, use_query_by};

pub fn article_view(id: Signal<String>) -> impl IntoElement {
    let article = use_query_by::<String, String, _, _, _>(
        move || QueryKey::new(["article".to_owned(), id.get()]),
        QueryOptions::new()
            .stale_time(Duration::from_secs(60))
            .keep_previous_data(),
        |ctx| async move { Ok(format!("Article {}", ctx.key.parts()[1])) },
    );

    view()
        .child(text(move || article.data().unwrap_or_default()))
        .child(text(move || {
            if article.is_placeholder_data() {
                "Previous page"
            } else {
                "Current"
            }
        }))
}
```

### `initialData` vs `placeholderData`

| Property | `initialData` / `initial_data` | `placeholderData` / `placeholder_data` |
|---|---|---|
| Written to cache? | Yes | No (display only) |
| Persisted by `dehydrate`? | Yes (if status is `success`) | No |
| Treated as fresh? | Yes, until `staleTime` elapses from `initialDataUpdatedAt` | Always treated as not yet loaded |
| `isPlaceholderData` | `false` | `true` |
| When used | Only when the cache has no data | Whenever the entry has no real data and is still `pending` |

### Controlling initial freshness

Pass `initialDataUpdatedAt` (TSX) or `initial_data_updated_at(ms)` (Rust) to record when your seed data was created. If `now - initialDataUpdatedAt` exceeds `staleTime`, `nsh-query` shows the seed immediately and refetches in the background.

### Keeping previous key data during transitions

When switching between keys (such as page 1 to page 2 or search query A to B):

- **TSX**: pass `placeholderData: keepPreviousData`.
- **Rust**: call `QueryOptions::new().keep_previous_data()`, or use `QueryConfig::placeholder_data(|prev: Option<&T>| ...)`, which receives the previous key's data.

While the new key loads, `isPlaceholderData` / `is_placeholder_data()` is `true`. In Rust, `status_v5()` reports `Status::Success` while placeholder data is active.

---

## Infinite queries

<!-- sample-pair: examples/docs-tsx/src/guide_infinite.tsx | examples/docs-rust/src/guide_infinite.rs -->
```tsx
import { Text, View } from "nsh";
import { createInfiniteQuery, type InfiniteData } from "nsh-query";

interface FeedPage {
  items: string[];
  nextCursor: number | null;
}

export function PagedFeed() {
  const feed = createInfiniteQuery<FeedPage, Error, InfiniteData<FeedPage, number>, readonly string[], number>(() => ({
    queryKey: ["feed"],
    initialPageParam: 1,
    queryFn: ({ pageParam, signal }) =>
      fetch(`https://api.example.com/feed?page=${pageParam}`, { signal }).then(
        (r) => r.json() as Promise<FeedPage>,
      ),
    getNextPageParam: (lastPage) => lastPage.nextCursor ?? undefined,
    maxPages: 5,
  }));

  return (
    <View class="gap-2">
      {feed.data?.pages.flatMap((page) => page.items).map((item) => (
        <Text>{item}</Text>
      ))}
      <Text
        role="button"
        onPress={() => {
          if (feed.hasNextPage && !feed.isFetchingNextPage) {
            void feed.fetchNextPage();
          }
        }}
      >
        {feed.isFetchingNextPage ? "Loading more..." : feed.hasNextPage ? "Load more" : "End"}
      </Text>
    </View>
  );
}
```
```rust
use nsh_core::prelude::*;
use nsh_query::{InfiniteQueryOptions, use_infinite_query};

#[derive(Clone)]
pub struct FeedPage {
    pub items: Vec<String>,
    pub next_cursor: Option<u32>,
}

#[component]
pub fn PagedFeed() -> impl IntoElement {
    let feed = use_infinite_query::<u32, FeedPage, String, _, _>(
        "feed",
        InfiniteQueryOptions::new(1_u32, |page: &FeedPage| page.next_cursor).max_pages(5),
        |page, _ctx| async move {
            Ok(FeedPage {
                items: vec![format!("Item {page}")],
                next_cursor: (page < 3).then_some(page + 1),
            })
        },
    );

    view()
        .gap_2()
        .child(text(move || {
            feed.pages()
                .iter()
                .flat_map(|page| page.items.clone())
                .collect::<Vec<_>>()
                .join(", ")
        }))
        .child(
            text(move || {
                if feed.is_fetching_next_page() {
                    "Loading more..."
                } else if feed.has_next_page() {
                    "Load more"
                } else {
                    "End"
                }
            })
            .on_press(move || {
                if feed.has_next_page() && !feed.is_fetching_next_page() {
                    feed.fetch_next_page();
                }
            }),
        )
}
```

### Required options

- **TSX**: `queryKey`, `initialPageParam`, `queryFn: ({ pageParam, direction, signal }) => ...`, and `getNextPageParam: (lastPage, allPages, lastPageParam, allPageParams) => nextParam | undefined`.
- **Rust**: `InfiniteQueryOptions::new(initial_param, |page: &T| Option<P>)` and fetcher `|page_param: P, context: QueryContext| async { ... }`. Add `.get_previous(|page: &T| Option<P>)` for bidirectional scrolling.

### Page limits (`maxPages`)

Both TSX and Rust are **unbounded by default**. In Rust, `nsh-query` explicitly clears `gpui-query` core's default 50-page limit.

To cap memory on long feeds, set `maxPages` (TSX) or `.max_pages(n)` (Rust). Adding a page past the cap drops a page from the opposite end. In Rust, `.unbounded_pages()` removes an earlier limit.

### Refetch vs reset (Rust)

- `feed.refetch()` reloads every currently loaded page in order, using each page's stored param from `page_params()`, keeping existing pages on screen until the new pages finish. Once `max_pages` trims page 1, `refetch()` reloads only the remaining stored `page_params()` and will **not** bring back the newest posts.
- `feed.reset()` drops all loaded pages and starts over from `initial`.

### Error flags

When a next-page or previous-page load fails, already loaded pages stay on screen:

- `isFetchNextPageError` / `is_fetch_next_page_error()` is `true` only when the next-page fetch failed.
- `isFetchPreviousPageError` / `is_fetch_previous_page_error()` is `true` only when the previous-page fetch failed.

### Automatic refresh and offline (Rust)

When pages are older than `stale_time` (default 60 seconds), a Rust infinite query reloads them when it mounts again, when the app returns from the background, and when the network returns. Set `.stale_time(...)`, `.refetch_on_mount(...)`, `.refetch_on_window_focus(...)`, or `.refetch_on_reconnect(...)` to change this.

With the default `NetworkMode::Online`, page loads pause while offline. `is_paused()` is `true` until the network returns. `.network_mode(...)` changes this.

### Rust-specific limits on infinite queries

- `InfiniteQueryOptions` has no `gc_time`, `enabled`, `refetch_interval`, `initial_data`, `placeholder_data`, or `persist`.
- Infinite entries are cached in the client with a fixed `gc` of 300 seconds.
- Infinite queries are never persisted by `persist_to_storage` in Rust.
- `QueryClient::fetch_infinite_query` and `QueryClient::infinite_query` always reload all pages. Use `QueryClient::ensure_infinite_query_data` to reuse cached pages when present.

---

## Mutations

<!-- sample-pair: examples/docs-tsx/src/guide_mutations.tsx | examples/docs-rust/src/guide_mutations.rs -->
```tsx
import { Text, View } from "nsh";
import { createMutation } from "nsh-query";

export function RenameUser(props: { id: string }) {
  const rename = createMutation<{ name: string }, Error, string>(() => ({
    mutationFn: (name) =>
      fetch(`https://api.example.com/users/${props.id}`, {
        method: "PATCH",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ name }),
      }).then((r) => {
        if (!r.ok) throw new Error(`HTTP ${r.status}`);
        return r.json() as Promise<{ name: string }>;
      }),
    scope: { id: `user-${props.id}` },
  }));

  return (
    <View class="gap-2">
      <Text role="button" onPress={() => rename.mutate("Ada")}>
        {rename.isPending ? "Saving..." : "Rename"}
      </Text>
      <Text>{rename.isError ? rename.error.message : (rename.data?.name ?? "")}</Text>
      <Text role="button" onPress={() => rename.reset()}>
        Reset
      </Text>
    </View>
  );
}
```
```rust
use nsh_core::prelude::*;
use nsh_query::{MutationOptions, use_mutation_with};

pub fn rename_user(id: String) -> impl IntoElement {
    let rename = use_mutation_with::<String, String, String, _, _>(
        MutationOptions::new().scope(format!("user-{id}")),
        |name, _signal| async move { Ok(name) },
    );

    view()
        .gap_2()
        .child(
            text(move || {
                if rename.is_pending() {
                    "Saving..."
                } else {
                    "Rename"
                }
            })
            .on_press(move || rename.mutate("Ada".to_owned())),
        )
        .child(text(move || match rename.error() {
            Some(err) => err,
            None => rename.data().unwrap_or_default(),
        }))
        .child(text("Reset").on_press(move || rename.reset()))
}
```

### `mutate` vs `mutateAsync`

- **TSX**: `mutate(variables, options)` never rejects (the adapter attaches `.catch(noop)`). Use `mutateAsync(variables, options)` when the caller needs a `Promise` to `await` or catch.
- **Rust**: `mutate(variables)` spawns on the mutation's owner. `mutate_by_ref(&variables)` borrows and clones once; `mutate_arc(arc)` unwraps without cloning when uniquely owned. `mutate_async(variables)` returns `Option<Result<T, E>>` (always `Some(...)`, kept for older callers).

### Per-call callbacks

- **TSX**: pass `{ onSuccess, onError, onSettled }` as the second argument to `mutate`. Per-call callbacks run only for the latest call and only while the component is still mounted.
- **Rust**: call `mutation.mutate_with(variables, MutateOptions::new().on_success(...).on_error(...).on_settled(...))`. Per-call callbacks in Rust run only for the latest call and only while the component is still mounted.

### Mutation context in Rust

In Rust, `MutationOptions::on_mutate` changes the context type parameter `C` from `()` to `C`. Call `on_mutate` **before** calling `on_success_ctx`, `on_error_ctx`, or `on_settled_ctx`, because `on_mutate` resets those hooks. Pass the resulting options to `use_mutation_with_context`.

### Serial execution with `scope`

Pass `scope: { id: "..." }` (TSX) or `.scope("...")` (Rust) so mutations sharing that scope ID execute one at a time in start order.

### Lifetime and garbage collection

An in-flight mutation finishes even if its component unmounts before the request resolves. Once settled and unobserved, it stays in the mutation cache for `gcTime` / `gc_time` (default 5 minutes) and is then removed.

### Superseded calls

If you call `mutate` twice before the first finishes:

- **Rust**: every call runs the `MutationOptions` callbacks and `.invalidates(...)` with its own variables and context. Only the latest call updates the mutation handle's state and runs `mutate_with` callbacks. A newer call does not cancel the older call's signal. `reset()` cancels the signals of all running calls, and their `MutationOptions` callbacks still run. Note that `.invalidates(...)` runs only on `Ok`; use `.on_settled(...)` to invalidate on both success and failure. A replaced `mutate_async` call still resolves with its own `Result`.
- **TSX**: `MutationObserver` similarly surfaces the latest call's state and runs per-call callbacks only for the latest call while mounted.

### Resetting state

Call `mutation.reset()` to clear `data`, `error`, `variables`, `context`, and return the mutation to `idle`.

---

## Invalidation & cache updates

<!-- sample-pair: examples/docs-tsx/src/guide_invalidation.tsx | examples/docs-rust/src/guide_invalidation.rs -->
```tsx
import { Text } from "nsh";
import { createMutation, useQueryClient } from "nsh-query";

interface Todo {
  id: string;
  title: string;
}

export function AddAndPatchTodo() {
  const client = useQueryClient();

  const add = createMutation<Todo, Error, string>(() => ({
    mutationFn: (title) =>
      fetch("https://api.example.com/todos", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ title }),
      }).then((r) => r.json() as Promise<Todo>),
    onSuccess: (created) => {
      client.setQueryData<Todo[]>(["todos"], (old) => (old ? [created, ...old] : [created]));
      void client.invalidateQueries({ queryKey: ["todos"], refetchType: "active" });
    },
  }));

  return (
    <Text role="button" onPress={() => add.mutate("Write docs")}>
      Add
    </Text>
  );
}
```
```rust
use nsh_core::prelude::*;
use nsh_query::{MutationOptions, query_client, use_mutation_with};

#[component]
pub fn AddAndPatchTodo() -> impl IntoElement {
    let client = query_client();
    let add = use_mutation_with::<String, String, String, _, _>(
        MutationOptions::new()
            .on_success(move |created: &String, _| {
                let created = created.clone();
                client.update_query_data::<Vec<String>, String>("todos", |old| {
                    let mut next = old.cloned().unwrap_or_default();
                    next.insert(0, created);
                    Some(next)
                });
            })
            .invalidates("todos"),
        |title, _signal| async move { Ok(title) },
    );

    text("Add").on_press(move || add.mutate("Write docs".to_owned()))
}
```

### Invalidating queries

Invalidation marks matching queries stale and refetches observed ones:

- **TSX**: `queryClient.invalidateQueries({ queryKey: ["todos"], exact, type, stale, predicate, refetchType })`.
- **Rust**: `query_client().invalidate("todos")` (shorthand for prefix) or `query_client().invalidate_queries(QueryFilters { ... })`. On a mutation, `MutationOptions::new().invalidates("todos")` invalidates that prefix automatically after `on_success`.

`QueryFilters` supports:
- `query_key` / `queryKey`
- `exact` (`true` for exact match, `false` for prefix match)
- `query_type` / `type` (`All`, `Active`, `Inactive`)
- `stale` (`Some(true)` / `Some(false)`)
- `fetch_status` / `fetchStatus`
- `predicate`

Note on in-flight loads: in TSX (`query-core`), `invalidateQueries` does not cancel a first load that has no data yet. In Rust, `invalidate_queries` temporarily switches the entry to `RequestPolicy::LatestWins` and replaces the in-flight load.

### Direct cache writes

Skip a round trip when the mutation response already contains the updated item:

- **TSX**: `queryClient.setQueryData(key, updater)` (single entry) or `queryClient.setQueriesData(filters, updater)` (multiple entries). Returning `undefined` leaves the entry unchanged.
- **Rust**: `client.set_query_data(key, value)` / `set_data(key, value)` (replaces), `client.update_query_data::<T, E>(key, |opt| Option<T>)` (returns `false` when missing or updater returns `None`), and `client.set_queries_data::<T, E>(filters, updater)`.

Remember that in Rust, cache entries created by `set_data` / `set_query_data` with no observers start their `gc_time` timer immediately and are removed after 5 minutes unless observed. Also, `set_data` skips reconfiguring existing entries, and subsequent configuration preserves existing `persist`, `retry_if`, `retry_delay`, `equal`, and `meta` settings.

### Reading cache entries

- **TSX**: `getQueryData(key)`, `getQueriesData(filters)`, `getQueryState(key)`.
- **Rust**: `get_query_data::<T, E>(key)` / `data::<T, E>(key)` / `data_of::<T>(key)`, `get_queries_data::<T, E>(filters)`, `with_query_data::<T, E, R>(key, |&T| R)` (no `Clone` needed), `get_query_state(key)`.

---

## Optimistic updates

<!-- sample-pair: examples/docs-tsx/src/guide_optimistic.tsx | examples/docs-rust/src/guide_optimistic.rs -->
```tsx
import { Text } from "nsh";
import { createMutation, useQueryClient } from "nsh-query";

interface Todo {
  id: string;
  title: string;
  done: boolean;
}

export function ToggleTodo(props: { todo: Todo }) {
  const client = useQueryClient();

  const toggle = createMutation<void, Error, string, { previous?: Todo[] }>(() => ({
    mutationFn: async (id) => {
      const res = await fetch(`https://api.example.com/todos/${id}`, { method: "PATCH" });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
    },
    onMutate: async (id) => {
      await client.cancelQueries({ queryKey: ["todos"] });
      const previous = client.getQueryData<Todo[]>(["todos"]);
      client.setQueryData<Todo[]>(["todos"], (old) =>
        old?.map((item) => (item.id === id ? { ...item, done: !item.done } : item)),
      );
      return { previous };
    },
    onError: (_error, _id, context) => {
      if (context?.previous) {
        client.setQueryData(["todos"], context.previous);
      }
    },
    onSettled: () => {
      void client.invalidateQueries({ queryKey: ["todos"] });
    },
  }));

  return (
    <Text role="button" onPress={() => toggle.mutate(props.todo.id)}>
      {props.todo.done ? "Done" : "Open"}
    </Text>
  );
}
```
```rust
use nsh_core::prelude::*;
use nsh_query::{MutationOptions, query_client, use_mutation_with, use_query};

#[component]
pub fn LikeButton() -> impl IntoElement {
    let liked = use_query::<bool, String, _, _>("liked", |_ctx| async { Ok(false) });

    let toggle = use_mutation_with::<bool, bool, String, _, _>(
        MutationOptions::new()
            .on_mutate(move |next: &bool| {
                query_client().cancel("liked");
                liked.set_data(*next);
            })
            .on_error(move |_err: &String, _next: &bool| {
                liked.rollback();
            })
            .on_settled(|_| query_client().invalidate("liked")),
        |_next, _signal| async { Err("offline".to_owned()) },
    );

    text(move || {
        if liked.data().unwrap_or(false) {
            "Liked"
        } else {
            "Like"
        }
    })
    .on_press(move || toggle.mutate(!liked.data().unwrap_or(false)))
}
```

### The four-step pattern

1. **Cancel in-flight reads** (TSX: `await client.cancelQueries({ queryKey })`; Rust: `client.cancel_queries(key)`) so a slow background response does not overwrite the optimistic value.
2. **Snapshot and write**: save the previous value in `onMutate` context (TSX) or write via `query.set_data(...)` / `client.update_query_data(...)` (Rust, where `gpui-query` retains the previous value internally).
3. **Roll back on error**: restore `context.previous` in TSX `onError`, or call `query.rollback()` in Rust `on_error` (runs after the last retry fails).
4. **Re-sync when settled**: use `onSettled` in TSX. In Rust, `.invalidates(...)` runs only on `Ok` — use `.on_settled(...)` to invalidate on both success and failure.

### Rust note on `rollback()`

`Query::rollback()` restores the single previous value saved by `gpui-query`'s `QueryResource::set_data`. If you need multi-step rollback across concurrent mutations, snapshot your own previous value in `MutationOptions::on_mutate` and pass it through `use_mutation_with_context` with `on_error_ctx` and `on_settled_ctx`, or serialize writes with `.scope(...)`. Every call runs its own `on_mutate`, `on_error`, `on_settled` and `.invalidates(...)`, and each gets its own context. With `.scope(...)`, `on_mutate` runs when the call reaches its turn.

---

## Prefetching

<!-- sample-pair: examples/docs-tsx/src/guide_prefetch.tsx | examples/docs-rust/src/guide_prefetch.rs -->
```tsx
import { Text } from "nsh";
import { createQuery, usePrefetchQuery, useQueryClient } from "nsh-query";

interface Article {
  id: string;
  title: string;
}

export function ArticleListItem(props: { id: string }) {
  const client = useQueryClient();

  usePrefetchQuery(() => ({
    queryKey: ["article", props.id],
    queryFn: ({ signal }) =>
      fetch(`https://api.example.com/articles/${props.id}`, { signal }).then(
        (r) => r.json() as Promise<Article>,
      ),
    staleTime: 60_000,
  }));

  const article = createQuery<Article>(() => ({
    queryKey: ["article", props.id],
    queryFn: ({ signal }) =>
      fetch(`https://api.example.com/articles/${props.id}`, { signal }).then(
        (r) => r.json() as Promise<Article>,
      ),
    staleTime: 60_000,
  }));

  return (
    <Text
      role="button"
      onPress={() =>
        void client.prefetchQuery({
          queryKey: ["article-comments", props.id],
          queryFn: ({ signal }) =>
            fetch(`https://api.example.com/articles/${props.id}/comments`, { signal }).then((r) =>
              r.json(),
            ),
        })
      }
    >
      {article.data?.title ?? "Loading..."}
    </Text>
  );
}
```
```rust
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{QueryKey, QueryOptions, query_client, use_prefetch_query, use_query_with};

pub fn article_list_item(id: String) -> impl IntoElement {
    let key = QueryKey::new(["article".to_owned(), id.clone()]);
    let comments_key = QueryKey::new(["article-comments".to_owned(), id]);
    use_prefetch_query(
        key.clone(),
        QueryOptions::new().stale_time(Duration::from_secs(60)),
        |_ctx| async { Ok::<String, String>("Loaded article".to_owned()) },
    );

    let article = use_query_with::<String, String, _, _>(
        key,
        QueryOptions::new().stale_time(Duration::from_secs(60)),
        |_ctx| async { Ok("Loaded article".to_owned()) },
    );

    text(move || article.data().unwrap_or_else(|| "Loading...".to_owned())).on_press(move || {
        query_client().prefetch(comments_key.clone(), QueryOptions::new(), |_ctx| async {
            Ok::<Vec<String>, String>(vec!["First comment".to_owned()])
        });
    })
}
```

### Prefetch hooks

Start loading while a component is mounted, without creating an observer:

- **TSX**: `usePrefetchQuery(options)` and `usePrefetchInfiniteQuery(options)`. Both re-run inside an `effect` whenever the options accessor changes.
- **Rust**: `use_prefetch_query(key, options, fetcher)` and `use_prefetch_infinite_query(key, options, fetch_page)`. Both run once when the component is built.

### Imperative prefetching

Inside press handlers or async workflows:

- **TSX**: `client.prefetchQuery(options)`, `client.prefetchInfiniteQuery(options)`, `client.ensureQueryData(options)`, `client.ensureInfiniteQueryData(options)`.
- **Rust**: `client.prefetch(key, options, fetcher)`, `client.prefetch_infinite_query(key, options, fetch_page)`, `client.ensure_query_data(key, options, fetcher)`, `client.ensure_infinite_query_data(key, options, fetch_page)`.

### Cache lifetime of prefetched entries

Prefetched entries have no observer. They start their `gcTime` / `gc_time` timer immediately (5 minutes by default). If the user opens the target screen before `gcTime` expires, the observer attaches, cancels the GC timer, and uses the cached data. If not, the entry is evicted automatically.

### `prefetch` vs `ensureQueryData`

- `prefetch` / `prefetchQuery` returns nothing (or `Promise<void>` in TSX) and ignores errors.
- `ensureQueryData` / `ensure_query_data` returns cached data immediately if present (in Rust, regardless of staleness; in TSX, it returns cached data immediately and fires a background `prefetchQuery` if `revalidateIfStale` is truthy and data is stale), otherwise fetches and returns `Result<T, FetchQueryError<E>>` (Rust) or `Promise<T>` (TSX).
- In `@tanstack/query-core` 5.107.1 (TSX), `fetchQuery` and `ensureQueryData` are deprecated in favor of `client.query(...)` (pass `staleTime: "static"` to match `ensureQueryData`), and `ensureInfiniteQueryData` is deprecated in favor of `client.infiniteQuery({ ...options, staleTime: "static" })`.
