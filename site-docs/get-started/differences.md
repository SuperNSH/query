---
title: Differences & Defaults
summary: Coming from TanStack Query, Rust vs TSX differences, and every default value.
---

## Coming from TanStack Query

### What is the same

In TSX, `nsh-query` runs unmodified `@tanstack/query-core` 5.107.1:

- Query keys, prefix matching, invalidation, cancellation, deduplication.
- `staleTime`, `gcTime`, `retry`, `retryDelay`, `networkMode`, `refetchOnWindowFocus`, `refetchOnMount`, `refetchOnReconnect`, `refetchInterval`, `refetchIntervalInBackground`.
- `useQuery`, `useInfiniteQuery`, `useMutation`, `useQueries`, `useIsFetching`, `useIsMutating`, `useMutationState`, `usePrefetchQuery`, `usePrefetchInfiniteQuery`.
- `queryOptions`, `infiniteQueryOptions`, `mutationOptions`.
- `QueryClient`, `QueryCache`, `MutationCache`, `dehydrate`, `hydrate`, `HydrationBoundary`, `PersistQueryClientProvider`.
- Every query-core helper (`hashKey`, `matchQuery`, `matchMutation`, `keepPreviousData`, `skipToken`, `replaceEqualDeep`, `experimental_streamedQuery`).

`createQuery`, `createInfiniteQuery`, `createMutation`, and `createQueries` are aliases of the `use*` names for teams that prefer Solid-style naming.

### What differs in TSX

- **Options are accessors for reactivity**: pass `() => ({ queryKey: ["user", id()], ... })` so changing signals move the query to a new key. A plain object is read once.
- **Result fields are getters over memos**: reading `query.data` inside a binding wakes only when `data` changes. Avoid destructuring the result at the top of the component.
- **`environmentManager.setIsServer(() => false)`**: NSH has no `window`, so `nsh-query` forces client behavior (retries default to 3, `gcTime` defaults to 5 minutes, timers run). The deprecated `isServer` boolean constant still reads `true` because it checks `typeof window === "undefined" || "Deno" in globalThis`. Check `environmentManager.isServer()` instead.
- **Notifications use NSH `batch`**: `notifyManager.setBatchNotifyFunction(batch)` runs updates in one NSH batch.
- **Focus follows NSH lifecycle**: `QueryClientProvider` listens to `lifecycle()`. Both `active` and `inactive` count as focused; only `background` counts as unfocused. Focus tracking is reference-counted across mounted providers, so unmounting one provider leaves tracking active while another remains mounted.
- **Online is manual**: `onlineManager.isOnline()` starts `true` and stays `true` until your app calls `onlineManager.setOnline(false)`. `nsh-query` does not automatically subscribe to NSH's network status API.
- **Client is read once per component**: changing the `client` prop or accessor later does not rebind an existing hook.
- **`useQueries` `combine` presence is read once**: switching between combined and uncombined shapes requires a new component.
- **`mutate` never rejects**: the adapter attaches `.catch(noop)`. Use `mutateAsync` when you need a promise.
- **Adapter errors carry codes**: `NshQueryError` has a `code` property (`ERR_NSH_QUERY_NO_CLIENT`, `ERR_NSH_QUERY_NO_SUSPENSE`).
- **`StoragePersisterOptions` shadows core's type**: the exported `StoragePersisterOptions` is `createStoragePersister`'s options (without `storage`), shadowing the type of the same name from `@tanstack/query-persist-client-core`.

### Two classic React-to-NSH traps

### 1. Early returns never update

NSH components run once. Returning early based on `query.isPending` reads the value once at mount and never switches to the loaded UI:

```text
// Before (broken on NSH — runs once, stuck on "Loading...")
function User() {
  const query = useQuery(() => ({ queryKey: ["user"], queryFn: loadUser }));
  if (query.isPending) return <Text>Loading...</Text>;
  return <Text>{query.data?.name}</Text>;
}

// After (reactive — branch inside JSX)
function User() {
  const query = useQuery(() => ({ queryKey: ["user"], queryFn: loadUser }));
  return (
    <View>
      {query.isPending ? <Text>Loading...</Text> : <Text>{query.data?.name}</Text>}
    </View>
  );
}
```

### 2. Status hooks return functions

`useIsFetching`, `useIsMutating`, `useMutationState`, and `useIsRestoring` return reactive accessor functions, not raw values. A function is always truthy, so omitting `()` silently takes the wrong branch:

```text
// Before (broken — `isRestoring` is a function, always truthy)
const isRestoring = useIsRestoring();
return <Text>{isRestoring ? "Restoring..." : "Ready"}</Text>;

// After (call the accessor inside JSX)
const isRestoring = useIsRestoring();
return <Text>{isRestoring() ? "Restoring..." : "Ready"}</Text>;
```

### What is missing or unsupported

- **Suspense hooks**: `useSuspenseQuery`, `useSuspenseInfiniteQuery`, and `useSuspenseQueries` exist only to throw `NshQueryError` with code `ERR_NSH_QUERY_NO_SUSPENSE`. Passing `suspense: true` to `useQuery`, `useInfiniteQuery`, or `useQueries` (including via a reactive options update) throws the same error. NSH has no Suspense boundary; check `isPending` instead.
- **Built-in DevTools UI**: there is no floating DevTools panel. Use `useQueryDiagnostics()` (TSX) or `use_diagnostics()` (Rust) to build your own.
- **Automatic network detection**: call `onlineManager.setOnline(...)` / `online_manager().set_online(...)` from your app's connectivity listener.
- **SSR / streaming hydration**: NSH apps run on the client; `environmentManager.isServer()` is forced to `false`.

### Coming to Rust from TanStack Query

The Rust crate ports the behavior in `snake_case`, with differences documented on [Rust and TSX differences](/query/latest/docs/get-started/differences/).

---

## Rust vs TSX

### Side-by-side differences

| Behavior | TSX (`@tanstack/query-core`) | Rust |
|---|---|---|
| Default `staleTime` / `stale_time` | `0` (immediately stale) | **60 seconds** (kept from pre-TanStack `gpui-query` default). Pass `stale_time(Duration::ZERO)` for TanStack behavior. |
| Default `retry` (queries) | `3` (4 attempts total) | `RetryPolicy::default()` from `gpui-query` |
| Default `retry` (`client.query`) | `false` (0 retries) | `RetryPolicy::no_retries()` when `options.retry == RetryPolicy::default()` (checked before resolving client/prefix defaults) |
| Query client ownership | `QueryClientProvider` (or explicit `client` arg) | Per-surface `query_client()` (one per NSH surface, not per OS process) |
| `Query::status()` | TanStack `status` (`"pending" \| "error" \| "success"`) | `gpui-query`'s `QueryStatus`. Use `status_v5()` for TanStack's `Status::Pending \| Error \| Success`. |
| `fetch_query` / `ensure_query_data` error | Throws error or `CancelledError` | Returns `Result<T, FetchQueryError<E>>` (`Failed(E)` or `Cancelled`) |
| `mutate_async` return | `Promise<TData>` (rejects on error) | `Option<Result<T, E>>` (always `Some(...)`, kept for older callers) |
| Typed query options | All on one options object | Untyped options on `QueryOptions`; value-typed options (`retry_if`, `retry_delay`, `initial_data`, `placeholder_data`, `structural_sharing`, `throw_on_error`, `persist`) live on `QueryConfig<T, E>` via `use_query_config` / `use_query_by_config` |
| Structural sharing | Enabled by default (`replaceEqualDeep`) | Off by default; opt in with `QueryConfig::structural_sharing(equal)` |
| `skipToken` | `queryFn: skipToken` | `QueryOptions::enabled(|| false)` |
| `queryKeyHashFn` | Supported | Not applicable (`QueryKey: Eq` compares by value) |
| `throwOnError` / `throw_on_error` | Throws in effect when error arrives | `Query::with()`, `data()`, `select()`, and `error()` panic; `Mutation::error()` also panics. |
| `is_fetched_after_mount()` | Distinct from `isFetched` when seeded | Returns `self.is_fetched()` |
| `is_failure()` / `is_error()` on `Mutation` | `isError` | `is_failure()` (there is no `is_error()` on `Mutation`) |
| `use_queries` fetcher | Separate `queryFn` per entry | Single shared fetcher across `Vec<(K, QueryOptions)>` |
| Infinite query options | Full `QueryObserverOptions` (`staleTime`, `gcTime`, `enabled`, etc.) | `meta`, `get_previous`, `max_pages`, `unbounded_pages`, `retry`, `stale_time`, `refetch_on_mount`, `refetch_on_window_focus`, `refetch_on_reconnect`, `network_mode`; `gc` is fixed at 300 seconds |
| Infinite persistence | Dehydrated like any query | Never persisted by `persist_to_storage` |
| Persistence API | Async `PersistQueryClientProvider` + `createStoragePersister` (throttled at 1000 ms) | Synchronous `persist_to_storage` / `restore_from_storage` behind `persist` feature; only queries with `QueryConfig::persist()` are saved |
| `hydrate` mutations | Restores paused mutations as state | `hydrate_with` ignores persisted mutations |
| `use_is_restoring()` | `true` while async restore runs; queries wait before subscribing | Always `false` in practice because Rust restores are synchronous |
| `QueryErrorResetBoundary` | Context provider tracking a reset boolean | `use_query_error_reset_boundary().reset()` refetches every query in `Status::Error` |
| Resetting boolean options | Pass `false` / `undefined` | `refetch_interval_in_background` can be reset to `false`; `keep_previous_data()` takes no argument so it cannot be turned back off on an existing options value |
| `Mutation::mutate_with` callbacks | Run while observer has a listener | Run only for the latest generation and only while the component is still mounted |
| `Query::rollback()` | Manual via `onMutate` context + `setQueryData` | Built-in `query.rollback()` helper restores the previous value stored by `gpui-query` |
| `fetch_query` / `use_query_with_policy` `Fetched` | Not applicable | `Fetched::with_policy` replaces the entry's `CachePolicy` on success; `Fetched::meta` is not read |
| HTTP caching | Not included | Optional `http-cache` Cargo feature re-exporting `HttpBackend` and `HttpCache` |
| `diagnostics` fields | `queryHash`, `queryKey`, `status`, `fetchStatus`, `observers`, `stale`, `dataUpdatedAt`, `failureCount` | `key`, `status`, `cache_policy`, `cache_age_ms`, `cache_hits`, `retry_count` (and `query_count` / `mutation_count`) |
| `errorCodes` / `NshQueryError` | Exported | Not applicable (typed `Result` / `FetchQueryError<E>`) |

### Watch out for these two traps

1. **Default stale time**: if you port a screen from TSX to Rust without setting `stale_time`, Rust caches data as fresh for 60 seconds instead of immediately marking it stale.
2. **Rust `Query::status()` vs `status_v5()`**: `Query::status()` still returns `gpui-query`'s `QueryStatus`. If you need TanStack v5 parity on a Rust screen, check `query.status_v5()` (or `query.is_pending()`, which reads `status_v5()`).

---

## Important defaults

### Query defaults

| Option | TSX (`@tanstack/query-core`) | Rust |
|---|---|---|
| `staleTime` / `stale_time` | `0` (always stale immediately) | `CachePolicy::default()` (**60 seconds**) |
| `gcTime` / `gc_time` | `300_000` ms (5 minutes) | `Duration::from_secs(300)` (5 minutes) |
| `retry` (queries) | `3` (4 attempts total) | `RetryPolicy::default()` (from `gpui-query`) |
| `retry` (`client.query`) | `false` (0 retries) | `RetryPolicy::no_retries()` when `retry` equals default |
| `retryDelay` / `retry_delay` | `Math.min(1000 * 2 ** failureCount, 30_000)` | From `RetryPolicy::default()` unless overridden |
| `retryOnMount` / `retry_on_mount` | `true` | `true` |
| `refetchOnMount` / `refetch_on_mount` | `true` (if stale) | `RefetchTrigger::IfStale` |
| `refetchOnWindowFocus` / `refetch_on_foreground` | `true` (if stale) | `RefetchTrigger::IfStale` |
| `refetchOnReconnect` / `refetch_on_reconnect` | `true` (if stale) | `RefetchTrigger::IfStale` |
| `refetchInterval` / `refetch_interval` | `false` (disabled) | `None` (disabled) |
| `refetchIntervalInBackground` / `refetch_interval_in_background` | `false` | `false` |
| `networkMode` / `network_mode` | `"online"` (`"offlineFirst"` when a per-query `persister` is set) | `NetworkMode::Online` |
| `subscribed` (Rust only) | Not applicable | `true` |
| `request` (Rust only) | Not applicable | `RequestPolicy::IgnoreWhileLoading` |
| `keep_previous_data` (Rust only) | Use `placeholderData: keepPreviousData` | `false` |
| `structuralSharing` | Enabled (`replaceEqualDeep`) | Off until `QueryConfig::structural_sharing` is set |

### Mutation defaults

| Option | TSX | Rust |
|---|---|---|
| `retry` | `0` (no retries) | `RetryPolicy::no_retries()` |
| `gcTime` / `gc_time` | `300_000` ms (5 minutes) | `Duration::from_secs(300)` (5 minutes) |
| `networkMode` / `network_mode` | `"online"` | `NetworkMode::Online` |

### Infinite query defaults

| Option | TSX | Rust |
|---|---|---|
| `maxPages` / `max_pages` | `undefined` (unbounded) | `None` (unbounded; overrides `gpui-query` core's 50-page default) |
| `gcTime` / `gc` | `300_000` ms (configurable) | Fixed `Duration::from_secs(300)` (not configurable) |
| `retry` | `3` | `RetryPolicy::default()` |
| `staleTime` / `stale_time` | `0` | 60 seconds |
| Refetch on mount, focus, reconnect | when stale | `RefetchTrigger::IfStale` |
| `networkMode` / `network_mode` | `"online"` | `NetworkMode::Online` |

### Persistence defaults

| Option | TSX | Rust (`persist` feature) |
|---|---|---|
| Storage key | `"nsh-query-client"` (`createStoragePersister`) | Caller-supplied `&str` |
| `throttleTime` | `1000` ms | Not applicable (synchronous manual save) |
| `maxAge` / `max_age` | `86_400_000` ms (24 hours) | `Duration::from_secs(24 * 60 * 60)` (24 hours) |
| `buster` | `""` | `""` |
| Default query filter | `state.status === "success"` | `state.status == Status::Success` (and query opted in with `.persist()`) |
| Default mutation filter | `defaultShouldDehydrateMutation` (`isPaused`) | `state.is_paused` (listed only; not restored) |

### Manager defaults

- **Focus**: `active` and `inactive` count as focused; only `background` counts as unfocused.
- **Online**: starts `true` in both TSX and Rust until your app calls `onlineManager.setOnline(false)` or `online_manager().set_online(false)`.
- **Server detection (TSX)**: `nsh-query` calls `environmentManager.setIsServer(() => false)` so client defaults apply even though NSH has no `window`.
