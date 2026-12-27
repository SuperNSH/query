---
title: Vendored @tanstack/query-core
summary: Every value, constant, and type re-exported unchanged from @tanstack/query-core 5.107.1.
---

Every export on this page is **TanStack's own export**, re-exported via `export * from "./vendor/query-core/index.js"` from unmodified `@tanstack/query-core` **5.107.1**.

## Clients, caches, observers, and managers (values)

- `QueryClient`, `QueryCache`, `MutationCache`
- `Query`, `Mutation`
- `QueryObserver`, `InfiniteQueryObserver`, `MutationObserver`, `QueriesObserver`
- `focusManager`, `onlineManager`, `notifyManager`, `environmentManager`, `timeoutManager`, `defaultScheduler`
- `CancelledError`, `isCancelledError`

### `QueryClient` methods

Full upstream documentation: [TanStack `QueryClient` reference](https://tanstack.com/query/latest/docs/reference/QueryClient).

| Method | Signature | Behavior | Default |
|---|---|---|---|
| `constructor` | `new QueryClient(config?: QueryClientConfig)` | Creates a client owning a `QueryCache` and `MutationCache` and storing default options | `config = {}`, new caches, `defaultOptions = {}` |
| `cancelQueries` | `cancelQueries(filters?, cancelOptions?) => Promise<void>` | Cancels outgoing fetches matching `filters`; never rejects | `cancelOptions.revert = true` |
| `clear` | `clear() => void` | Clears both `QueryCache` and `MutationCache` | — |
| `defaultMutationOptions` | `defaultMutationOptions(options?) => T` | Merges `defaultOptions.mutations`, `getMutationDefaults(mutationKey)`, and `options`; no-op if `_defaulted` | — |
| `defaultQueryOptions` | `defaultQueryOptions(options) => DefaultedQueryObserverOptions` | Merges `defaultOptions.queries`, `getQueryDefaults(queryKey)`, and `options`; sets `queryHash`, `refetchOnReconnect`, `throwOnError`, `networkMode` (if `persister`), and `enabled: false` (if `skipToken`) | `refetchOnReconnect`: `networkMode !== "always"`; `throwOnError`: `!!suspense` |
| `ensureInfiniteQueryData` | `ensureInfiniteQueryData(options) => Promise<InfiniteData>` | Deprecated (`infiniteQuery({ ...options, staleTime: "static" })`). Returns cached pages if present, else fetches; prefetches if `revalidateIfStale` is set and stale | — |
| `ensureQueryData` | `ensureQueryData(options) => Promise<TData>` | Deprecated (`query({ ...options, staleTime: "static" })`). Returns cached data if present, else fetches; prefetches if `revalidateIfStale` is set and stale | — |
| `fetchInfiniteQuery` | `fetchInfiniteQuery(options) => Promise<InfiniteData>` | Deprecated (`infiniteQuery`). Fetches and caches an infinite query or returns fresh cached data | `retry = false` |
| `fetchQuery` | `fetchQuery(options) => Promise<TData>` | Deprecated (`query`). Fetches and caches a query or returns fresh cached data | `retry = false` |
| `getDefaultOptions` | `getDefaultOptions() => DefaultOptions` | Returns the client's current default options | `{}` |
| `getMutationCache` | `getMutationCache() => MutationCache` | Returns the owned `MutationCache` | — |
| `getMutationDefaults` | `getMutationDefaults(mutationKey) => OmitKeyof<MutationObserverOptions, "mutationKey">` | Merges all partially matching mutation defaults in registration order | `{}` if none match |
| `getQueriesData` | `getQueriesData(filters) => Array<[QueryKey, TQueryFnData \| undefined]>` | Imperative snapshot of matching `[queryKey, data]` pairs | — |
| `getQueryCache` | `getQueryCache() => QueryCache` | Returns the owned `QueryCache` | — |
| `getQueryData` | `getQueryData(queryKey) => T \| undefined` | Imperative read of cached data for `queryKey` | `undefined` if missing |
| `getQueryDefaults` | `getQueryDefaults(queryKey) => OmitKeyof<QueryObserverOptions, "queryKey">` | Merges all partially matching query defaults in registration order | `{}` if none match |
| `getQueryState` | `getQueryState(queryKey) => QueryState \| undefined` | Imperative read of an existing query's state | `undefined` if missing |
| `infiniteQuery` | `infiniteQuery(options) => Promise<InfiniteData \| TData>` | Fetches and caches an infinite query or returns fresh cached data; applies `select` if provided | `retry = false` |
| `invalidateQueries` | `invalidateQueries(filters?, options?) => Promise<void>` | Marks matching queries invalidated and refetches matching queries (skipped if `refetchType === "none"`) | `filters.refetchType ?? filters.type ?? "active"` |
| `isFetching` | `isFetching(filters?) => number` | Counts matching queries whose `fetchStatus` is `"fetching"` | All queries |
| `isMutating` | `isMutating(filters?) => number` | Counts matching mutations whose `status` is `"pending"` | All mutations |
| `mount` | `mount() => void` | Ref-counted start of `focusManager` and `onlineManager` subscriptions and paused-mutation resumption | `mountCount` starts at `0` |
| `prefetchInfiniteQuery` | `prefetchInfiniteQuery(options) => Promise<void>` | Deprecated (`infiniteQuery(options).catch(noop)`). Fetches into cache and ignores results/errors | Never rejects |
| `prefetchQuery` | `prefetchQuery(options) => Promise<void>` | Deprecated (`query(options).catch(noop)`). Fetches into cache and ignores results/errors | Never rejects |
| `query` | `query(options) => Promise<TData>` | Returns fresh cached data or fetches; applies `select` if provided | `retry = false` |
| `refetchQueries` | `refetchQueries(filters?, options?) => Promise<void>` | Refetches matching queries (skips disabled and static queries); ignores initially paused errors in returned promise | `cancelRefetch = true`; `throwOnError` falsy |
| `removeQueries` | `removeQueries(filters?) => void` | Removes matching queries from the cache | All queries |
| `resetQueries` | `resetQueries(filters?, options?) => Promise<void>` | Resets matching queries to initial state and refetches active ones | All queries |
| `resumePausedMutations` | `resumePausedMutations() => Promise<unknown>` | Resumes paused mutations when `onlineManager.isOnline()` is `true`; resolves immediately if offline | — |
| `setDefaultOptions` | `setDefaultOptions(options: DefaultOptions) => void` | Overwrites the client's default options | — |
| `setMutationDefaults` | `setMutationDefaults(mutationKey, options) => void` | Registers defaults for mutations partially matching `mutationKey` (keyed by `hashKey`) | — |
| `setQueriesData` | `setQueriesData(filters, updater, options?) => Array<[QueryKey, T \| undefined]>` | Synchronously updates matching existing queries only (creates no new entries) | — |
| `setQueryData` | `setQueryData(queryKey, updater, options?) => T \| undefined` | Synchronously writes data (creates entry if missing unless updater resolves to `undefined`) | `manual: true` |
| `setQueryDefaults` | `setQueryDefaults(queryKey, options) => void` | Registers defaults for queries partially matching `queryKey` (keyed by `hashKey`) | — |
| `unmount` | `unmount() => void` | Decrements mount count; tears down focus/online listeners when count reaches `0` | — |

## Hydration, matching, and utility functions (values)

- `dehydrate`, `dehydrateQuery`, `hydrate`, `defaultShouldDehydrateQuery`, `defaultShouldDehydrateMutation`
- `hashKey`, `matchQuery`, `matchMutation`, `partialMatchKey`, `replaceEqualDeep`
- `keepPreviousData`, `shouldThrowError`, `noop`
- `experimental_streamedQuery` (aliased from `streamedQuery`)

## Constants and tokens (values)

- `skipToken`, `isServer` (reads `true` on NSH because there is no `window`; core follows `environmentManager.isServer()`, which `tsx/nsh.ts` sets to `false`)
- `dataTagSymbol`, `dataTagErrorSymbol`, `unsetMarker`

## Types

### Client, cache, and manager types

- `QueryClientConfig`, `DefaultOptions`, `QueryCacheConfig`, `QueryCacheNotifyEvent`, `MutationCacheConfig`, `MutationCacheNotifyEvent`
- `FocusManager`, `OnlineManager`, `TimeoutManager`, `TimeoutProvider`, `TimeoutCallback`, `ManagedTimerId`
- `NotifyEvent`, `NotifyEventType`, `NotifyOnChangeProps`

### Query, filter, and option types

- `QueryKey`, `QueryKeyHashFunction`, `QueryKeyWithDataTag`, `QueryMeta`, `QueryOptions`, `QueryObserverOptions`, `DefaultedQueryObserverOptions`, `QueryExecuteOptions`, `FetchQueryOptions`, `EnsureQueryDataOptions`, `QueryBooleanOption`, `QueryPersister`, `QueryFunction`, `QueryFunctionContext`
- `QueryFilters`, `InvalidateQueryFilters`, `RefetchQueryFilters`, `InvalidateOptions`, `RefetchOptions`, `ResetOptions`, `CancelOptions`, `SetDataOptions`, `ResultOptions`
- `StaleTime`, `StaleTimeFunction`, `InitialDataFunction`, `PlaceholderDataFunction`, `QueriesPlaceholderDataFunction`, `QueriesObserverOptions`
- `NetworkMode`, `ThrowOnError`, `SkipToken`, `DefaultError`, `Register`, `Updater`
- `QueryState`, `QueryStatus`, `FetchStatus`

### Query result types

- `QueryObserverBaseResult`, `QueryObserverPendingResult`, `QueryObserverLoadingResult`, `QueryObserverLoadingErrorResult`, `QueryObserverRefetchErrorResult`, `QueryObserverSuccessResult`, `QueryObserverPlaceholderResult`, `DefinedQueryObserverResult`, `QueryObserverResult`

### Infinite query types

- `InfiniteData`, `InitialPageParam`, `InfiniteQueryPageParamsOptions`, `InfiniteQueryObserverOptions`, `DefaultedInfiniteQueryObserverOptions`, `InfiniteQueryExecuteOptions`, `FetchInfiniteQueryOptions`, `EnsureInfiniteQueryDataOptions`, `FetchNextPageOptions`, `FetchPreviousPageOptions`, `GetNextPageParamFunction`, `GetPreviousPageParamFunction`
- `InfiniteQueryObserverBaseResult`, `InfiniteQueryObserverPendingResult`, `InfiniteQueryObserverLoadingResult`, `InfiniteQueryObserverLoadingErrorResult`, `InfiniteQueryObserverRefetchErrorResult`, `InfiniteQueryObserverSuccessResult`, `InfiniteQueryObserverPlaceholderResult`, `DefinedInfiniteQueryObserverResult`, `InfiniteQueryObserverResult`

### Mutation types

- `MutationKey`, `MutationStatus`, `MutationScope`, `MutationMeta`, `MutationFunction`, `MutationFunctionContext`, `MutationOptions`, `MutationObserverOptions`, `MutateOptions`, `MutateFunction`, `MutateFunctionRest`, `MutationFilters`, `MutationState`
- `MutationObserverBaseResult`, `MutationObserverIdleResult`, `MutationObserverLoadingResult`, `MutationObserverErrorResult`, `MutationObserverSuccessResult`, `MutationObserverResult`

### Hydration and helper types

- `DehydratedState`, `DehydrateOptions`, `HydrateOptions`
- `AnyDataTag`, `DataTag`, `InferDataFromTag`, `InferErrorFromTag`, `UnsetMarker`
- `NonUndefinedGuard`, `DistributiveOmit`, `OmitKeyof`, `Override`, `WithRequired`
