---
title: Troubleshooting
summary: Fix common errors, screens stuck on loading, and data that does not reload, and see what the cache is doing.
kind: troubleshooting
---

Find your symptom below.

:::tsx
## Runtime errors

### `ERR_NSH_QUERY_NO_CLIENT`

- **Symptom:** `"No QueryClient set, use QueryClientProvider to set one"` is thrown on mount.
- **Cause:** A component used a query, but there is no `QueryClientProvider` above it.
- **Fix:** Wrap your app root in `<QueryClientProvider client={client}>`, where `client` is `new QueryClient()`. If you only pass the client to each hook, data does not load again when the app returns from the background.

### `ERR_NSH_QUERY_NO_SUSPENSE`

- **Symptom:** Calling `useSuspenseQuery`, `useSuspenseInfiniteQuery`, `useSuspenseQueries`, or passing `suspense: true` throws `ERR_NSH_QUERY_NO_SUSPENSE`.
- **Cause:** Native Shell does not support Suspense, which is React's way to show a loading screen.
- **Fix:** Use `createQuery` and check `query.isPending` instead.

### `ERR_NSH_QUERY_COMBINE_VALUE`

- **Symptom:** `useQueries` or `createQueries` throws `ERR_NSH_QUERY_COMBINE_VALUE`.
- **Cause:** Your `combine` callback returned a plain value, such as a number, instead of an object or array.
- **Fix:** Return a plain object or array from `combine`, for example `combine: (results) => ({ items: results })`.
:::

## Screens that show the wrong thing

### My list still shows old data after I add or edit an item

- **Symptom:** The change reaches your server, but the list on screen stays the same.
- **Cause:** The list comes from the cache. The library does not know that your change affects it.
- **Fix:** Invalidate the list's key when the change ends, so the list loads again. Use the same key as the list, or its first part. See [Create, update, and delete data](/query/latest/docs/guides/mutations/) for a sample.

### Screen stays stuck on `"Loading..."`

- **Symptom:** The screen keeps showing `Loading...`.
- **Cause:** The component returned early while the query was loading. Components run once, so the screen never changes. It can also happen if you cancel the first load. The query may also be waiting for the network, or turned off with `enabled`.
- **Fix:** Check the state inside the returned view. After you cancel a first load, call `refetch` to start again. Check the paused state, as shown in [Fetch data](/query/latest/docs/guides/fetching-data/).

:::tsx
### Component never updates when data arrives

- **Symptom:** The data arrives, but the screen keeps showing the first value.
- **Cause:** `const { data } = createQuery(...)` at the top of a component reads the value once, so the screen never changes.
- **Fix:** Read properties directly on the query object inside your view, such as `query.data`.

### Status hooks always look true

- **Symptom:** `useIsFetching`, `useIsMutating`, `useMutationState`, or `useIsRestoring` always counts as true in a condition.
- **Cause:** These hooks return a function, not a value. In a condition, a function always counts as true.
- **Fix:** Call the function inside your view, such as `isRestoring() ? "Restoring..." : "Ready"`.
:::

## Caching, retries, and offline behavior

:::rust
### Data does not load again when I reopen a screen

- **Symptom:** You reopen a screen within a minute, and no request starts.
- **Cause:** In Rust, data counts as fresh for 60 seconds by default.
- **Fix:** Pass `.stale_time(Duration::ZERO)` on `QueryOptions` or via `query_client().set_default_options(...)`.

### `status()` does not match the three-state status

- **Symptom:** Checking `query.status()` gives the older `QueryStatus` enum instead of `Pending`, `Error`, or `Success`.
- **Cause:** `status()` returns an older, more detailed type.
- **Fix:** Call `query.status_v5()`. See the [Rust API](/query/latest/docs/api/rust/) for matching boolean helpers.

### Queries retry forever on failure

- **Symptom:** A failing query keeps retrying past the limit set in `RetryPolicy::new(n)`.
- **Cause:** Setting `retry_if` replaces the retry count limit completely.
- **Fix:** Check `failure_count < max` inside your `retry_if` function.
:::

### Queries do not pause offline

- **Symptom:** Requests still start while the device is offline.
- **Cause:** The library starts as online and does not watch the network by itself.
- **Fix:** Pass NSH's network status to the online manager at your app root. On Linux, NSH `0.11.1` does not report the network status, so this has no effect there. See [Handle offline mode and persistence](/query/latest/docs/guides/persistence/).

## Saved data and server checks

:::rust
### Saved data is missing after a restart

- **Symptom:** Some queries load from the server again after a restart, or changes made offline are lost.
- **Cause:** Rust saves only queries that hold data and were built with `.persist()`. It never saves infinite queries, or changes that wait for the network.
- **Fix:** Add `.persist()` to the query, as shown in [Handle offline mode and persistence](/query/latest/docs/guides/persistence/). Tell the user to stay online until an important change is sent.
:::

:::tsx
### `isServer` is `true` in the app

- **Symptom:** `isServer` from `nsh-query` is `true`, although your code runs in an app and not on a server.
- **Cause:** `isServer` checks `typeof window`, and Native Shell has no `window`.
- **Fix:** Check `environmentManager.isServer()` instead. It returns `false`.
:::

## Inspect live state with a diagnostics panel

Add a debug panel to watch active fetches, mutations, and cache totals on screen.

Put `QueryDebugPanel` in `src/query_debug_panel.tsx` or `src/query_debug_panel.rs`.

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

The panel shows how many requests and mutations are running, and how many queries and mutations are in the cache.

:::tsx
The TSX panel also lists each query with its key, its status, and the number of open components that use it (`obs`).

To log every cache event, use `useQueryClient().getQueryCache().subscribe(listener)`. See the [TSX API](/query/latest/docs/api/tsx/).
:::

:::rust
`use_diagnostics()` also lists each query. The `cache_age_ms` field on an entry in `queries` is the time since its last load, even if that load failed. Writing its data with `query_client()` also restarts the time. It is `None` after you invalidate the query. Infinite queries differ: only a successful load restarts the time, and invalidating keeps it. The field updates when the cache changes.

To log queries as they come and go, use `query_client().get_query_cache().subscribe(listener)`. It reports only when a query is added or removed. Call `stop()` on the value it returns to end the subscription. See the [Rust API](/query/latest/docs/api/rust/).
:::

## Next steps

- [Retry failed requests](/query/latest/docs/guides/errors/)
- [Handle offline mode and persistence](/query/latest/docs/guides/persistence/)
- [Fetch data](/query/latest/docs/guides/fetching-data/)
