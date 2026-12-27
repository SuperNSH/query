---
title: Errors, Testing & Ops
summary: Error boundaries, manual-clock testing, diagnostics, performance tips, and troubleshooting.
---

## Error boundaries & reset

<!-- sample-pair: examples/docs-tsx/src/guide_error_boundary.tsx | examples/docs-rust/src/guide_error_boundary.rs -->
```tsx
import { ErrorBoundary, Text, View } from "nsh";
import {
  createQuery,
  QueryErrorResetBoundary,
  useQueryErrorResetBoundary,
} from "nsh-query";

function UserPanel() {
  const user = createQuery<{ name: string }, Error>(() => ({
    queryKey: ["profile"],
    queryFn: async ({ signal }) => {
      const res = await fetch("https://api.example.com/profile", { signal });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      return res.json() as Promise<{ name: string }>;
    },
    retry: false,
    throwOnError: true,
  }));

  return user.isError ? (
    <View class="gap-2">
      <Text>{user.error.message}</Text>
      <Text role="button" onPress={() => void user.refetch()}>
        Retry
      </Text>
    </View>
  ) : (
    <Text>{user.data?.name ?? "Loading..."}</Text>
  );
}

function RetryButton(props: { reset: () => void }) {
  const boundary = useQueryErrorResetBoundary();
  return (
    <Text
      role="button"
      onPress={() => {
        boundary.reset();
        props.reset();
      }}
    >
      Try again
    </Text>
  );
}

export function ProfileWithBoundary() {
  return (
    <QueryErrorResetBoundary>
      <ErrorBoundary
        fallback={(error, reset) => (
          <View class="gap-2">
            <Text>{`Failed: ${(error as Error).message}`}</Text>
            <RetryButton reset={reset} />
          </View>
        )}
      >
        <UserPanel />
      </ErrorBoundary>
    </QueryErrorResetBoundary>
  );
}
```
```rust
use nsh_core::prelude::*;
use nsh_query::{
    QueryConfig, QueryOptions, RetryPolicy, use_query_config, use_query_error_reset_boundary,
};

#[component]
pub fn ProfileWithBoundary() -> impl IntoElement {
    let attempts = signal(0_u32);
    let profile = use_query_config::<String, String, _, _>(
        "profile",
        QueryConfig::<String, String>::from(QueryOptions::new().retry(RetryPolicy::no_retries()))
            .throw_on_error(),
        move |_ctx| async move {
            let next = attempts.get_untracked() + 1;
            attempts.set(next);
            if next == 1 {
                Err("boom".to_owned())
            } else {
                Ok("Ada".to_owned())
            }
        },
    );
    let boundary = use_query_error_reset_boundary();

    catch_error(
        move || text(move || profile.data().unwrap_or_else(|| "Loading...".to_owned())),
        move |error, reset| {
            view()
                .gap_2()
                .child(text(move || format!("Failed: {}", error.message)))
                .child(text("Try again").on_press(move || {
                    boundary.reset();
                    reset.reset();
                }))
        },
    )
}
```

### TSX

- Set `throwOnError: true` on `createQuery`, `createInfiniteQuery`, or `createMutation`. For predicates, `createQuery` / `createInfiniteQuery` pass `(error, query)`, while `createMutation` passes `(error)` only.
- Wrap the subtree in `<QueryErrorResetBoundary>` outside NSH's `<ErrorBoundary>`.
- In the fallback's retry handler, call `boundary.reset()` **and** the boundary's `reset()`. Without `boundary.reset()`, the query's throw effect may immediately re-throw the previous error before a new fetch succeeds.
- TSX calls `clearReset()` automatically once the reset boundary re-renders, so a second failure after `boundary.reset()` throws to `<ErrorBoundary>` again and subsequent retries keep working.
- Note: `useMutation` does not check `useQueryErrorResetBoundary()`. `useQueries` checks both `suspense` and `throwOnError`.

### Rust

> [!WARNING]
> Rust `throw_on_error` relies on panics and unwinding. Under `panic = "abort"`, throwing a query or mutation error ends the app instead of triggering `catch_error`. NSH's web builds set `panic = "abort"`, so do not use `throw_on_error` in an app that ships to the web. Read `error()` and render it instead.

- Call `.throw_on_error()` on `QueryConfig<T, E>` (requires `E: Debug`) or `MutationOptions<V, T, E, C>` (requires `E: Debug`).
- Wrap the view reading the query or mutation in NSH's `catch_error(...)`.
- For queries, `Query::with()`, `Query::data()`, `Query::select()`, and `Query::error()` panic with `format!("{error:?}")` when `status_v5() == Error && !fetching`.
- For mutations, `Mutation::error()` panics with `format!("{error:?}")` when an error is stored.
- Calling `use_query_error_reset_boundary().reset()` refetches every query currently in `Status::Error`. Call it before `reset.reset()` in `catch_error`'s fallback handler.

---

## Testing with a manual clock

<!-- sample-pair: examples/docs-tsx/tests/guide_testing.test.tsx | examples/docs-rust/tests/docs.rs -->
```tsx
import { expect, open, test } from "nsh/test";

test("advances a manual clock to test staleTime and refetch", async () => {
  let count = 0;
  const app = await open("../App.tsx", {
    clock: {},
    network: {
      "GET https://api.example.com/todos": () => ({ body: [`item-${++count}`] }),
    },
  });
  await app.press("id:open-quick-start-fetch");
  await app.waitFor("text:item-1");
  await app.setLifecycle("background");
  await app.clock!.runFor(31_000);
  await app.setLifecycle("active");
  await app.waitFor("text:item-2");
  expect(app.requests().length).toBe(2);
});
```
```rust
use std::time::{Duration, SystemTime};

use nsh_core::prelude::*;
use nsh_engine::{Clock, EngineConfig, Root};
use nsh_query::{QueryOptions, use_query_with};
use nsh_testing::Headless;

fn start(root: Root) -> Headless {
    let config = EngineConfig {
        clock: Clock::manual(SystemTime::UNIX_EPOCH + Duration::from_secs(1_767_258_000)),
        ..EngineConfig::new(root)
    };
    Headless::start(config).expect("engine starts")
}

#[test]
fn quick_start_loads_todos() {
    let mut app = start(Root::of::<docs_rust::quick_start::TodoList>());
    app.wait_for("text:Ship docs, Verify samples").unwrap();
}

#[test]
fn todo_app_creates_edits_and_deletes() {
    let mut app = start(Root::of::<docs_rust::todo_app::TodoApp>());
    app.wait_for("text:[ ] Read the docs").unwrap();
    app.press("text:Toggle first").unwrap();
    app.wait_for("text:[x] Read the docs").unwrap();
    app.press("text:Rename first").unwrap();
    app.wait_for("text:[x] Updated").unwrap();
    app.press("text:Add").unwrap();
    app.wait_for("text:[ ] Write examples | [x] Updated")
        .unwrap();
    app.press("text:Delete first").unwrap();
    app.wait_for("text:[ ] Write examples").unwrap();
}

#[test]
fn infinite_feed_loads_pages() {
    let mut app = start(Root::of::<docs_rust::infinite_feed::InfiniteFeed>());
    app.run_for(Duration::from_millis(25)).unwrap();
    app.wait_for("text:Post 1").unwrap();
    app.press("text:Load more").unwrap();
    app.run_for(Duration::from_millis(25)).unwrap();
    app.wait_for("text:Post 1, Post 2").unwrap();
    app.press("text:Refresh").unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    app.wait_for("text:Post 1, Post 2").unwrap();
}

#[component]
pub fn DebouncedSearchRoot() -> impl IntoElement {
    let input = signal(String::new());
    view()
        .child(text("Search").on_press(move || input.set("nsh".to_owned())))
        .child(docs_rust::debounced_search::debounced_search(input))
}

#[test]
fn debounced_search_waits_for_debounce_window() {
    let mut app = start(Root::of::<DebouncedSearchRoot>());
    app.wait_for("text:Type to search").unwrap();
    app.press("text:Search").unwrap();
    app.run_for(Duration::from_millis(250)).unwrap();
    app.run_for(Duration::from_millis(25)).unwrap();
    app.wait_for("text:Result for nsh").unwrap();
}

#[test]
fn auth_refresh_loads_and_signs_out() {
    let mut app = start(Root::of::<docs_rust::auth_refresh::AuthenticatedProfile>());
    app.wait_for("text:Ada").unwrap();
    app.press("text:Sign out").unwrap();
    app.wait_for("text:Signed out").unwrap();
}

fn counted_item(requests: Signal<u32>) -> impl IntoElement {
    let item = use_query_with::<u32, String, _, _>(
        "testing-remount",
        QueryOptions::new().stale_time(Duration::from_secs(30)),
        move |_| async move {
            requests.update(|n| *n += 1);
            Ok(requests.get_untracked())
        },
    );
    text(move || format!("item {}", item.data().unwrap_or(0)))
}

#[component]
pub fn RemountApp() -> impl IntoElement {
    let requests = signal(0_u32);
    let shown = signal(true);
    view()
        .child(text(move || format!("requests {}", requests.get())))
        .child(text("toggle").on_press(move || shown.update(|s| *s = !*s)))
        .child(when(move || shown.get(), move || counted_item(requests)))
}

#[test]
fn a_stale_query_refetches_on_remount() {
    let mut app = start(Root::of::<RemountApp>());
    app.wait_for("text:item 1").unwrap();
    app.press("text:toggle").unwrap();
    app.run_for(Duration::from_secs(31)).unwrap();
    app.press("text:toggle").unwrap();
    app.wait_for("text:item 2").unwrap();
    assert!(app.shows("requests 2"));
}
```

### Rules for reliable tests

- **No real network**: pass `network: { "GET https://api.example.com/...": ... }` in TSX (`nsh/test`), or use fake async fetchers / fake `HttpBackend` in Rust.
- **No real time**: pass `clock: {}` in TSX `open(...)` or `Clock::manual(SystemTime::UNIX_EPOCH + ...)` in Rust `EngineConfig`. Advance time explicitly with `app.clock!.runFor(ms)` (TSX) or `app.run_for(Duration)` (Rust).
- **Test through the UI**: assert rendered text (`app.waitFor("text:...")` / `app.wait_for("text:...")`) and press controls (`app.press(...)`) instead of peeking at internal state.
- **Test lifecycle changes**: use `app.setLifecycle("background")` / `"active"` / `"inactive"` in TSX, or `app.set_environment("background", |e| e.lifecycle = Lifecycle::Background)` in Rust. To verify focus refetching on return from background, transition to `background`, advance the manual clock past `staleTime` / `stale_time`, transition back to `active`, and assert the new request count or updated text.
- **Test persistence across restarts**: in TSX, capture `const stored = app.storage();` from the first `open(...)` and pass `{ storage: stored }` into a second `open(...)`.
- **Keep each test isolated**: in Rust, `query_client()` is scoped to the NSH surface; use unique query keys or call `query_client().clear()` when tests share a surface.

---

## Diagnostics

<!-- sample-pair: examples/docs-tsx/src/guide_diagnostics.tsx | examples/docs-rust/src/guide_diagnostics.rs -->
```tsx
import { Text, View } from "nsh";
import { useIsFetching, useIsMutating, useQueryDiagnostics } from "nsh-query";

export function QueryDebugPanel() {
  const diagnostics = useQueryDiagnostics();
  const fetching = useIsFetching();
  const mutating = useIsMutating();

  return (
    <View class="gap-1">
      <Text>{`Fetching: ${fetching()}, Mutating: ${mutating()}`}</Text>
      <Text>{`${diagnostics().queries.length} queries, ${diagnostics().mutations.length} mutations`}</Text>
      {diagnostics().queries.map((entry) => (
        <Text>{`${entry.queryHash}: ${entry.status}/${entry.fetchStatus} (obs=${entry.observers})`}</Text>
      ))}
    </View>
  );
}
```
```rust
use nsh_core::prelude::*;
use nsh_query::{QueryFilters, use_diagnostics, use_is_fetching, use_is_mutating};

#[component]
pub fn QueryDebugPanel() -> impl IntoElement {
    let diagnostics = use_diagnostics();
    let fetching = use_is_fetching(QueryFilters::default());
    let mutating = use_is_mutating(nsh_query::MutationFilters::default());

    view()
        .gap_1()
        .child(text(move || {
            format!("Fetching: {}, Mutating: {}", fetching.get(), mutating.get())
        }))
        .child(text(move || {
            let snapshot = diagnostics.get();
            format!(
                "{} queries, {} mutations",
                snapshot.query_count, snapshot.mutation_count
            )
        }))
}
```

### Snapshot shape differences

| Field | TSX (`useQueryDiagnostics`) | Rust (`use_diagnostics` / `client.diagnostics()`) |
|---|---|---|
| Top-level | `{ queries, mutations }` (use `.length`) | `ClientDiagnostic { query_count, mutation_count, queries, mutations }` |
| Query key | `queryHash: string`, `queryKey: readonly unknown[]` | `key: String` (`QueryKey::to_path()`) |
| Query status | `status: string`, `fetchStatus: string` | `status: QueryStatus` (`gpui-query`) |
| Cache info | `observers: number`, `stale: boolean`, `dataUpdatedAt: number` | `cache_policy: String`, `cache_age_ms: Option<u64>`, `cache_hits: u64` |
| Retry count | `failureCount: number` | `retry_count: u32` |
| Mutation entry | `mutationId`, `mutationKey`, `status`, `failureCount` | `key: Option<String>`, `status: MutationStatus`, `retry_count: u32` |

In TSX, `useQueryDiagnostics` uses `replaceEqualDeep` so identical snapshots do not wake bindings. In Rust, `use_diagnostics()` returns a `Memo<ClientDiagnostic>` driven by `client.activity()`, so `cache_age_ms` reflects the timestamp of the last cache activity rather than ticking every millisecond.

### Cache event subscriptions

For logging or custom tooling:

- **TSX**: `client.getQueryCache().subscribe(listener)` and `client.getMutationCache().subscribe(listener)` return an unsubscribe function.
- **Rust**: `client.get_query_cache().subscribe(listener)` and `client.get_mutation_cache().subscribe(listener)` return a `CacheSubscription`. Call `.stop()` to unsubscribe.

You can also register global callbacks in Rust via `client.set_config(QueryClientConfig::new().query_cache(...).mutation_cache(...))`.

---

## Performance

### 1. Never destructure query results (TSX)

`reactiveResult` creates one `computed()` memo per field. Destructuring at the top of a component reads every value once and breaks fine-grained reactivity:

```text
// Bad: reads once, never updates
const { data, isPending } = createQuery(() => ({ ... }));

// Good: each binding tracks only the field it reads
const todos = createQuery(() => ({ ... }));
<Text>{todos.data?.length ?? 0}</Text>
```

### 2. Select narrow values

- **TSX**: use `select` on `createQuery` so components that display one field do not wake when unrelated fields change.
- **Rust**: use `query.select(|t| ...)` or `use_query_select(...)` (returns `Memo<Option<U>>` requiring `U: PartialEq`). Bindings wake only when the selected value changes.

### 3. Enable structural sharing in Rust when `T: PartialEq`

TSX enables `replaceEqualDeep` by default. Rust does not assume `PartialEq`, so refetches returning equal data still notify data readers. Add `QueryConfig::structural_sharing(|a, b| a == b)` on frequently refetched Rust queries.

### 4. Borrow without cloning in Rust

`query.data()` and `client.get_query_data()` clone `T`. For large structs or non-`Clone` types, use `query.with(|opt| ...)` or `client.with_query_data::<T, E, _>(key, |value| ...)`.

### 5. Pass `mutate_arc` for large payloads in Rust

`Mutation::mutate_arc(arc)` unwraps the `Arc` without cloning when it is uniquely owned (`Arc::unwrap_or_clone`).

### 6. Tune `staleTime`, `gcTime`, and `maxPages`

- Raise `staleTime` / `stale_time` to avoid redundant focus and mount refetches on slow-changing data.
- Set `maxPages` / `max_pages(n)` on infinite feeds. Neither TSX nor Rust caps page count by default.
- In Rust, `InfiniteQueryOptions` has no `gc_time` option; infinite entries live for a fixed 300 seconds after their last observer unmounts.

### 7. Use `useQueries` without `combine` for independent rows (TSX)

Without `combine`, `useQueries` creates one memo per index and field so updating query 1 does not wake bindings reading query 0. With `combine`, bindings subscribe to the whole combined result.

---

## Troubleshooting

### `NshQueryError: ERR_NSH_QUERY_NO_CLIENT`

- **Symptom**: `"No QueryClient set, use QueryClientProvider to set one"` thrown on mount in TSX.
- **Cause**: a hook ran without an ancestor `<QueryClientProvider>` and without an explicit `client` second argument.
- **Fix**: wrap your app root in `<QueryClientProvider client={client}>`, or pass `client` as the second argument to the hook. Note that an explicit `client` argument does **not** mount the client — call `client.mount()` on startup and `client.unmount()` on teardown if you need focus or reconnect refetches without a provider.

### `NshQueryError: ERR_NSH_QUERY_NO_SUSPENSE`

- **Symptom**: calling `useSuspenseQuery`, `useSuspenseInfiniteQuery`, `useSuspenseQueries`, or passing `suspense: true` throws `ERR_NSH_QUERY_NO_SUSPENSE`.
- **Cause**: NSH has no Suspense boundary.
- **Fix**: use `createQuery` / `useQuery` and check `query.isPending` (or `query.status`).

### Rust query does not refetch on remount or focus

- **Symptom**: data stays cached for a minute after remounting, unlike TSX.
- **Cause**: Rust's default `stale_time` is **60 seconds**, whereas TSX defaults to `0`.
- **Fix**: pass `.stale_time(Duration::ZERO)` on `QueryOptions` (or via `query_client().set_default_options(...)`) for TanStack's default behavior.

### Rust query is not persisted by `persist_to_storage`

- **Symptom**: `dehydrate(&client)` returns empty or omits a query that already succeeded.
- **Cause**: either the query was not built with `QueryConfig::persist()` (only opted-in queries serialize), its status is not `Status::Success`, or it is an infinite query (infinite queries are never persisted).
- **Fix**: build the query with `use_query_config` and `QueryConfig::from(...).persist()`.

### Rust `use_is_restoring()` is always `false`

- **Symptom**: loading fallback guarded by `use_is_restoring()` never shows in Rust.
- **Cause**: `restore_from_storage` is synchronous, so Rust never enters an async restoring state.
- **Fix**: call `restore_from_storage` before mounting your root screen.

### Queries never pause when the device loses connectivity

- **Symptom**: `networkMode: "online"` still attempts fetches while offline.
- **Cause**: `onlineManager` starts `true` and `nsh-query` does not automatically subscribe to NSH's network status API.
- **Fix**: call `onlineManager.setOnline(false)` (TSX) or `online_manager().set_online(false)` (Rust) from your app's connectivity handler.

### TSX `isServer` constant reads `true`

- **Symptom**: importing `isServer` from `"nsh-query"` returns `true` even though retries and timers behave like a client.
- **Cause**: `isServer` checks `typeof window`, and NSH has no `window`. `nsh-query` configures `environmentManager.setIsServer(() => false)` so `query-core` itself uses client mode.
- **Fix**: check `environmentManager.isServer()` instead of the `isServer` constant.
