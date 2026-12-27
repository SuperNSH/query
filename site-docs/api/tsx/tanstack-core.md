---
title: TSX API — Vendored @tanstack/query-core
summary: Every value, constant, and type re-exported unchanged from @tanstack/query-core 5.107.1.
---

Every export on this page is **TanStack's own export**, re-exported via `export * from "./vendor/query-core/index.js"` from unmodified `@tanstack/query-core` **5.107.1**.

## Clients, caches, observers, and managers (values)

- `QueryClient`, `QueryCache`, `MutationCache`
- `Query`, `Mutation`
- `QueryObserver`, `InfiniteQueryObserver`, `MutationObserver`, `QueriesObserver`
- `focusManager`, `onlineManager`, `notifyManager`, `environmentManager`, `timeoutManager`, `defaultScheduler`
- `CancelledError`, `isCancelledError`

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
