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
- **Fix:** Wrap your app root in `<QueryClientProvider client={client}>` (where `client = new QueryClient()`). Passing `client` manually with `client.mount()` and `client.unmount()` skips app lifecycle tracking, so focus refetching and pausing background polling stop working.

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
- **Cause:** Either you returned early before reading query state (which runs once on mount), or you cancelled the query before its first load returned any data.
- **Fix:** Branch inside the returned view instead of returning early, and call `refetch` after cancelling an initial load.

:::tsx
### Component never updates when data arrives

- **Symptom:** Reading a destructured field like `data` stays stuck at its initial value.
- **Cause:** Destructuring `const { data } = createQuery(...)` at the top of a component reads once and stops reactive updates.
- **Fix:** Read properties directly on the query object inside your view, such as `query.data`.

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
- **Fix:** Call `query.status_v5()`. See the [Rust API](/query/latest/docs/api/rust/) for matching boolean helpers.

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
- **Cause:** Only queries built with `QueryConfig::persist()` that currently hold data are saved (errored queries with cached data are saved too). Infinite queries are never persisted, and `hydrate_with` (the function that restores a saved cache snapshot) ignores persisted mutations.
- **Fix:** Build persistent queries with `use_query_config` and `QueryConfig::from(...).persist()` (see [Handle offline mode and persistence](/query/latest/docs/guides/persistence/)), and do not rely on paused mutations surviving restarts in Rust.
:::

:::tsx
### `isServer` evaluates to `true`

- **Symptom:** Importing `isServer` from `nsh-query` returns `true` even though timers and retries run in client mode.
- **Cause:** `isServer` checks `typeof window`, and Native Shell has no `window`.
- **Fix:** Check `environmentManager.isServer()` instead; it is configured to return `false`.
:::

## Inspect live state with a diagnostics panel

Add a debug panel to watch active fetches, mutations, and cache totals on screen.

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

Both panels display active fetch and mutation counts plus total cached queries and mutations.

:::tsx
`QueryDebugPanel` also lists each query's hash, status, fetch status, and how many mounted screens are subscribed to it (`obs`). Use `useQueryClient().getQueryCache().subscribe(listener)` for event logging, or see the [TSX API](/query/latest/docs/api/tsx/).
:::

:::rust
`use_diagnostics()` returns a `Memo<ClientDiagnostic>` driven by cache activity, so its `cache_age_ms` field (not displayed in this panel) updates on activity rather than every millisecond. Use `query_client().get_query_cache().subscribe(listener)` for event logging, or see the [Rust API](/query/latest/docs/api/rust/).
:::

## Next steps

- [Retry failed requests](/query/latest/docs/guides/errors/)
- [Handle offline mode and persistence](/query/latest/docs/guides/persistence/)
- [Fetching data](/query/latest/docs/guides/fetching-data/)
