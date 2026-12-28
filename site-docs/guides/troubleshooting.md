---
title: Troubleshooting
summary: Fix common errors, stuck loading states, unexpected caching defaults, and inspect live query state.
kind: troubleshooting
---

Find your symptom below to see why it happens and how to fix it.

:::tsx
## Runtime errors

### `ERR_NSH_QUERY_NO_CLIENT`

- **Symptom:** `"No QueryClient set, use QueryClientProvider to set one"` is thrown on mount.
- **Cause:** A hook ran without an ancestor `<QueryClientProvider>` or an explicit `client` argument.
- **Fix:** Wrap your app root in `<QueryClientProvider client={client}>`. Passing `client` manually with `client.mount()` and `client.unmount()` loses NSH focus tracking because only `QueryClientProvider` registers app lifecycle tracking, so focus refetching and background polling pause stops working.

### `ERR_NSH_QUERY_NO_SUSPENSE`

- **Symptom:** Calling `useSuspenseQuery`, `useSuspenseInfiniteQuery`, `useSuspenseQueries`, or passing `suspense: true` throws `ERR_NSH_QUERY_NO_SUSPENSE`.
- **Cause:** Native Shell has no Suspense boundary.
- **Fix:** Use `createQuery` or `useQuery` and check `query.isPending` instead.

### `ERR_NSH_QUERY_COMBINE_VALUE`

- **Symptom:** `useQueries` or `createQueries` throws `ERR_NSH_QUERY_COMBINE_VALUE`.
- **Cause:** Your `combine` callback returned a primitive instead of an object or array.
- **Fix:** Return a plain object or array from `combine`, for example `combine: (results) => ({ items: results })`.
:::

## UI and reactivity issues

### Screen stays stuck on `"Loading..."`

- **Symptom:** The screen shows `Loading...` after data arrives or after pressing `Cancel`.
- **Cause:** An early return before reading query state ran once on mount, or the query was cancelled on its first load before any data existed.
- **Fix:** Branch inside the returned view instead of returning early, and call `refetch` after cancelling an initial load.

:::tsx
Destructuring `const { data } = createQuery(...)` at the top of a component also reads once and stops updates. Read properties directly on the query object inside your view.

### Status hooks always take the truthy branch

- **Symptom:** `useIsFetching`, `useIsMutating`, `useMutationState`, or `useIsRestoring` always evaluates to `true`.
- **Cause:** These hooks return accessor functions, not raw values, and functions are always truthy.
- **Fix:** Call the accessor inside your view, such as `isRestoring() ? "Restoring..." : "Ready"`.
:::

## Caching, retries, and offline behavior

:::rust
### Data stays cached for a minute after remount

- **Symptom:** Remounting a screen reuses cached data for 60 seconds without refetching.
- **Cause:** Rust defaults `stale_time` to 60 seconds instead of `0`.
- **Fix:** Pass `.stale_time(Duration::ZERO)` on `QueryOptions` or via `query_client().set_default_options(...)`.

### `status()` does not match the three-state status

- **Symptom:** Checking `query.status()` gives the older `QueryStatus` enum instead of `Pending`, `Error`, or `Success`.
- **Cause:** `Query::status()` keeps the legacy enum for compatibility.
- **Fix:** Call `query.status_v5()` (or `is_pending()`, `is_error()`, `is_loading()`, and `is_refetching()`, which all read `status_v5()`).

### Queries retry forever on failure

- **Symptom:** A failing query keeps retrying past the limit set in `RetryPolicy::new(n)`.
- **Cause:** Setting `retry_if` replaces the retry count limit completely.
- **Fix:** Check `failure_count < max` inside your `retry_if` predicate.
:::

### Queries do not pause offline

- **Symptom:** Queries with online mode still attempt fetches when connectivity drops.
- **Cause:** The online manager starts as online and does not subscribe to device connectivity on its own.
- **Fix:** Wire `network().online` into the online manager at your app root; see [Handle offline mode and persistence](/query/latest/docs/guides/persistence/).

## Persistence and environment quirks

:::rust
### Persisted cache is empty or mutations vanish after restart

- **Symptom:** `persist_to_storage` omits succeeded queries, or paused mutations are gone after restarting the app.
- **Cause:** Only queries built with `QueryConfig::persist()` that currently have data are saved (the default predicate checks `has_data`, not `Status::Success`, so errored queries with cached data are saved too). Infinite queries are never persisted, and `hydrate_with` ignores persisted mutations.
- **Fix:** Build persistent queries with `use_query_config` and `QueryConfig::from(...).persist()`, and do not rely on paused mutations surviving restarts in Rust.
:::

:::tsx
### `isServer` evaluates to `true`

- **Symptom:** Importing `isServer` from `nsh-query` returns `true` even though timers and retries run in client mode.
- **Cause:** `isServer` checks `typeof window`, and Native Shell has no `window`.
- **Fix:** Check `environmentManager.isServer()` instead; it is configured to return `false`.
:::

## Inspect live state with a diagnostics panel

Add a debug panel to watch active fetches, mutations, and cache entries directly on screen.

Put `QueryDebugPanel` in `src/screens/debug.tsx` or `src/screens/debug.rs`.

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

Both panels display live fetching and mutating counts plus total queries and mutations.

:::tsx
`QueryDebugPanel` also lists each query's hash, status, fetch status, and observer count. Use `client.getQueryCache().subscribe(listener)` for event logging, or see the [TSX API reference](/query/latest/docs/api/tsx/).
:::

:::rust
`use_diagnostics()` returns a `Memo<ClientDiagnostic>` driven by cache activity, so `cache_age_ms` updates on activity rather than every millisecond. Use `client.get_query_cache().subscribe(listener)` for event logging, or see the [Rust API reference](/query/latest/docs/api/rust/).
:::

## Next steps

- Review retry rules and error boundaries in [Retries and errors](/query/latest/docs/guides/errors/).
- Wire offline status and persistence in [Handle offline mode and persistence](/query/latest/docs/guides/persistence/).
- Check fetching, keys, and cancellation in [Fetching data](/query/latest/docs/guides/fetching-data/).
