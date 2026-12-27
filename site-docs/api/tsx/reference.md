---
title: TSX API
summary: Every public export in the nsh-query TSX adapter and vendored TanStack packages.
---

## Hooks

Covers hooks re-exported from `tsx/index.ts`. Query, mutation, prefetch, and cache-count hooks accept either a plain `QueryClient` or an `Accessor<QueryClient | undefined>` as an optional second argument, or read the client from `QueryClientProvider` (throwing `NshQueryError` with code `ERR_NSH_QUERY_NO_CLIENT` if none exists). `useQueryClient` and `useQueryDiagnostics` take `queryClient` as their first argument (`useQueryClient` accepts either `QueryClient` or `Accessor<QueryClient | undefined>`). `useIsRestoring`, `useQueryErrorResetBoundary`, and the `useSuspense*` stubs take no `queryClient` argument. The client is read once per component. Passing an explicit `queryClient` argument does **not** mount it — focus and reconnect listeners only run when `client.mount()` has been called (for example, by `QueryClientProvider`).

### Query hooks

- `useQuery(options, queryClient?)` / alias `createQuery`
  - `options`: `UseQueryOptions` or `Accessor<UseQueryOptions>`. Supports `DefinedInitialDataOptions` and `UndefinedInitialDataOptions` overloads.
  - Returns: `QueryObserverResult<TData, TError>` (or `DefinedQueryObserverResult<TData, TError>`), wrapped in `reactiveResult` so each property is a getter over its own `computed()` memo.
  - Throws `NshQueryError(ERR_NSH_QUERY_NO_SUSPENSE)` if `suspense: true` (checked reactively when options change).

| Field | Type | Description |
|---|---|---|
| `data` | `TData \| undefined` | Last resolved data (defined for `DefinedInitialDataOptions`) |
| `dataUpdatedAt` | `number` | Unix ms timestamp when `status` last became `"success"` |
| `error` | `TError \| null` | Error object if failed, else `null` |
| `errorUpdatedAt` | `number` | Unix ms timestamp when `status` last became `"error"` |
| `failureCount` | `number` | Failure count for the current attempt cycle; resets to `0` on success |
| `failureReason` | `TError \| null` | Error from the latest retry failure; resets to `null` on success |
| `errorUpdateCount` | `number` | Total number of errors recorded |
| `status` | `QueryStatus` | `"pending"`, `"error"`, or `"success"` |
| `fetchStatus` | `FetchStatus` | `"fetching"`, `"paused"`, or `"idle"` |
| `isPending` | `boolean` | `true` when there is no data and no attempt has finished |
| `isSuccess` | `boolean` | `true` when data is ready with no error |
| `isError` | `boolean` | `true` when the latest attempt errored |
| `isFetching` | `boolean` | `true` whenever `queryFn` is executing |
| `isLoading` | `boolean` | `isFetching && isPending` |
| `isInitialLoading` | `boolean` | Deprecated alias of `isLoading` |
| `isLoadingError` | `boolean` | `true` if the first fetch failed |
| `isRefetchError` | `boolean` | `true` if a refetch failed |
| `isRefetching` | `boolean` | `isFetching && !isPending` |
| `isPaused` | `boolean` | `true` when `fetchStatus === "paused"` |
| `isPlaceholderData` | `boolean` | `true` when showing placeholder data |
| `isFetched` | `boolean` | `true` once the query has been fetched |
| `isFetchedAfterMount` | `boolean` | `true` once fetched after the component mounted |
| `isStale` | `boolean` | `true` if invalidated or older than `staleTime` |
| `isEnabled` | `boolean` | `true` if the observer is enabled |
| `refetch` | `(options?: RefetchOptions) => Promise<QueryObserverResult<TData, TError>>` | Triggers a manual refetch |

- `useInfiniteQuery(options, queryClient?)` / alias `createInfiniteQuery`
  - `options`: `UseInfiniteQueryOptions` or `Accessor<UseInfiniteQueryOptions>`.
  - Returns: `InfiniteQueryObserverResult<TData, TError>`, wrapped in `reactiveResult`. Includes every field from the `useQuery` table above plus:

| Field | Type | Description |
|---|---|---|
| `fetchNextPage` | `(options?: FetchNextPageOptions) => Promise<InfiniteQueryObserverResult<TData, TError>>` | Fetches the next page |
| `fetchPreviousPage` | `(options?: FetchPreviousPageOptions) => Promise<InfiniteQueryObserverResult<TData, TError>>` | Fetches the previous page |
| `hasNextPage` | `boolean` | `true` if `getNextPageParam` returned a next param |
| `hasPreviousPage` | `boolean` | `true` if `getPreviousPageParam` returned a previous param |
| `isFetchingNextPage` | `boolean` | `true` while fetching the next page |
| `isFetchingPreviousPage` | `boolean` | `true` while fetching the previous page |
| `isFetchNextPageError` | `boolean` | `true` if fetching the next page failed |
| `isFetchPreviousPageError` | `boolean` | `true` if fetching the previous page failed |

  - Throws `NshQueryError(ERR_NSH_QUERY_NO_SUSPENSE)` if `suspense: true` (checked reactively when options change).
- `useQueries(options, queryClient?)` / alias `createQueries`
  - `options`: `UseQueriesOptions<T, TCombinedResult>` (`{ queries, combine? }`) or accessor.
  - Without `combine`: returns an array-like proxy with one memo per index and field.
  - With `combine`: returns a `Proxy` wrapping the whole combined value — `combine` **must return an object or array, not a primitive** (JavaScript `Proxy` / `Reflect` traps fail on primitive values).
  - Checks `suspense: true` (throws `NshQueryError(ERR_NSH_QUERY_NO_SUSPENSE)`) and `throwOnError` reactively.
  - Presence of `combine` is read once when the hook is called.

### Mutation hooks

- `useMutation(options, queryClient?)` / alias `createMutation`
  - `options`: `UseMutationOptions<TData, TError, TVariables, TOnMutateResult>` or accessor.
  - Returns: `UseMutationResult<TData, TError, TVariables, TOnMutateResult>` wrapped in `reactiveResult`.
  - `mutate(...)` attaches `.catch(noop)` and never rejects; `mutateAsync(...)` returns the underlying `Promise`.

| Field | Type | Description |
|---|---|---|
| `data` | `TData \| undefined` | Last successfully resolved mutation result |
| `error` | `TError \| null` | Error from the last failed attempt, else `null` |
| `variables` | `TVariables \| undefined` | Variables passed to the last call |
| `context` | `TOnMutateResult \| undefined` | Value returned by `onMutate`, if defined |
| `status` | `MutationStatus` | `"idle"`, `"pending"`, `"error"`, or `"success"` |
| `isIdle` | `boolean` | `true` before running or after `reset()` |
| `isPending` | `boolean` | `true` while executing |
| `isSuccess` | `boolean` | `true` after succeeding |
| `isError` | `boolean` | `true` after failing |
| `isPaused` | `boolean` | `true` when paused offline or waiting on `scope` |
| `failureCount` | `number` | Failure count for the current attempt |
| `failureReason` | `TError \| null` | Error reported by the latest retry failure |
| `submittedAt` | `number` | Unix ms timestamp when submitted |
| `mutate` | `UseMutateFunction<TData, TError, TVariables, TOnMutateResult>` | Triggers mutation; swallows rejections |
| `mutateAsync` | `MutateFunction<TData, TError, TVariables, TOnMutateResult>` | Triggers mutation; returns the underlying `Promise` |
| `reset` | `() => void` | Resets mutation state back to `"idle"` |

### Cache observer hooks

- `useIsFetching(filters?, queryClient?) -> Accessor<number>`
  - `filters`: `QueryFilters` or `Accessor<QueryFilters>`.
- `useIsMutating(filters?, queryClient?) -> Accessor<number>`
  - `filters`: `MutationFilters` or `Accessor<MutationFilters>`.
- `useMutationState(options?, queryClient?) -> Accessor<Array<TResult>>`
  - `options`: `MutationStateOptions<TResult>` (`{ filters?, select? }`) or accessor. Uses `replaceEqualDeep` to avoid redundant updates.

### Prefetch hooks

- `usePrefetchQuery(options, queryClient?) -> void`
  - Calls `client.prefetchQuery` inside an `effect` whenever `options` changes.
- `usePrefetchInfiniteQuery(options, queryClient?) -> void`
  - Calls `client.prefetchInfiniteQuery` inside an `effect` whenever `options` changes.

### Context, reset, restoring, and diagnostics hooks

- `useQueryClient(queryClient?) -> QueryClient`
  - Returns explicit client or provider client; throws `NshQueryError(ERR_NSH_QUERY_NO_CLIENT)` if none exists.
- `useIsRestoring() -> Accessor<boolean>`
  - Reads `IsRestoringProvider` context (default `() => false`).
- `useQueryErrorResetBoundary() -> QueryErrorResetValue`
  - Reads `QueryErrorResetBoundary` context; returns no-op object if no boundary is mounted.
- `useQueryDiagnostics(queryClient?) -> Accessor<QueryDiagnostics>`
  - Subscribes to both caches and updates via `replaceEqualDeep` only when the snapshot actually changes.

### Suspense stubs (unsupported)

NSH has no Suspense boundary. These three hooks exist solely to throw `NshQueryError` with code `ERR_NSH_QUERY_NO_SUSPENSE`:

- `useSuspenseQuery(): never`
- `useSuspenseInfiniteQuery(): never`
- `useSuspenseQueries(): never`

---

## Providers, options & errors

Covers adapter components, helpers, errors, and types exported from `tsx/index.ts` and `tsx/types.ts`.

### Providers and boundaries

- `QueryClientProvider(props: QueryClientProviderProps)`
  - Props: `{ client: QueryClient; children?: JSX.Element }`.
  - Calls `props.client.mount()`, reference-counts the global `focusManager` lifecycle listener (`followLifecycle`), and unmounts/releases on cleanup (stopping focus tracking only when the last provider unmounts).
- `PersistQueryClientProvider(props: PersistQueryClientProviderProps)`
  - Props: `{ client: QueryClient; persistOptions: Omit<PersistQueryClientOptions, "queryClient">; onSuccess?: () => unknown; onError?: (error: unknown) => unknown; children?: JSX.Element }`.
  - Wraps `QueryClientProvider` (so it installs and releases the reference-counted global `focusManager` lifecycle listener) and `IsRestoringProvider`. Restores before subscribing queries and passes the caught `error` to `onError`. In `.finally()`, it sets `restoring` to `false` and subscribes via `persistQueryClientSubscribe` even if restore failed.
- `HydrationBoundary(props: HydrationBoundaryProps)`
  - Props: `{ state?: DehydratedState | null; options?: HydrateOptions; children?: JSX.Element }`.
  - Hydrates synchronously before rendering children and re-hydrates when `props.state` changes identity.
- `IsRestoringProvider`
  - Context provider accepting `{ value: Accessor<boolean>; children?: JSX.Element }`.
- `QueryErrorResetBoundary(props: { children?: JSX.Element })`
  - Provides `QueryErrorResetValue`: `{ isReset(): boolean; reset(): void; clearReset(): void }`.

### Option helpers

All three return their argument unchanged while preserving TypeScript inference and data tags:

- `queryOptions(options)` — preserves `QueryKeyWithDataTag` for `useQuery`, `getQueryData`, `setQueryData`, and `prefetchQuery`.
- `infiniteQueryOptions(options)` — preserves `QueryKeyWithDataTag` for `InfiniteData`.
- `mutationOptions(options)` — typed helper for `useMutation`.

### Persistence helper

- `createStoragePersister(options?: StoragePersisterOptions) -> Persister`
  - Wraps TanStack's `createAsyncStoragePersister` over NSH's `Storage`.
  - Default `key`: `"nsh-query-client"`.
  - Default `throttleTime`: `1000` ms.
  - Default `serialize`: `JSON.stringify`; default `deserialize`: `JSON.parse`.
- `StoragePersisterOptions`: `Omit<Parameters<typeof createAsyncStoragePersister>[0], "storage">`. Note that this adapter type shadows the `StoragePersisterOptions` type exported by `@tanstack/query-persist-client-core`.

### Errors and error codes

- `NshQueryError`: extends `Error`, sets `name = "NshQueryError"`, adds `readonly code: string`.
- `errorCodes`:
  - `errorCodes.noClient`: `"ERR_NSH_QUERY_NO_CLIENT"`
  - `errorCodes.noSuspense`: `"ERR_NSH_QUERY_NO_SUSPENSE"`
  - `errorCodes.combineValue`: `"ERR_NSH_QUERY_COMBINE_VALUE"` (thrown when `useQueries` `combine` returns a primitive instead of an object or array)

Match on `error.code`, not `error.message`.

### Adapter TypeScript types

### From `tsx/types.ts`

- `UseQueryOptions<TQueryFnData, TError, TData, TQueryKey>`
- `DefinedInitialDataOptions<TQueryFnData, TError, TData, TQueryKey>`
- `UndefinedInitialDataOptions<TQueryFnData, TError, TData, TQueryKey>`
- `UseInfiniteQueryOptions<TQueryFnData, TError, TData, TQueryKey, TPageParam>`
- `UseMutationOptions<TData, TError, TVariables, TOnMutateResult>`
- `UseMutateFunction<TData, TError, TVariables, TOnMutateResult>`
- `UseMutationResult<TData, TError, TVariables, TOnMutateResult>`

### From component and hook modules

- `QueryClientProviderProps`
- `PersistQueryClientProviderProps`
- `HydrationBoundaryProps`
- `QueryErrorResetValue`
- `UseQueriesOptions<T, TCombinedResult>`
- `QueriesResults<T>`
- `MutationStateOptions<TResult>` (`{ filters?: MutationFilters; select?: (mutation) => TResult }`)
- `QueryDiagnostics`: `{ queries: QueryDiagnosticEntry[]; mutations: MutationDiagnosticEntry[] }`
- `QueryDiagnosticEntry`: `{ queryHash, queryKey, status, fetchStatus, observers, stale, dataUpdatedAt, failureCount }`
- `MutationDiagnosticEntry`: `{ mutationId, mutationKey, status, failureCount }`

---

## Vendored @tanstack/query-core

Every export on this page is **TanStack's own export**, re-exported via `export * from "./vendor/query-core/index.js"` from unmodified `@tanstack/query-core` **5.107.1**.

### Clients, caches, observers, and managers (values)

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

### Hydration, matching, and utility functions (values)

- `dehydrate`, `dehydrateQuery`, `hydrate`, `defaultShouldDehydrateQuery`, `defaultShouldDehydrateMutation`
- `hashKey`, `matchQuery`, `matchMutation`, `partialMatchKey`, `replaceEqualDeep`
- `keepPreviousData`, `shouldThrowError`, `noop`
- `experimental_streamedQuery` (aliased from `streamedQuery`)

### Constants and tokens (values)

- `skipToken`, `isServer` (reads `true` on NSH because there is no `window`; core follows `environmentManager.isServer()`, which `nsh-query` sets to `false`)
- `dataTagSymbol`, `dataTagErrorSymbol`, `unsetMarker`

### Types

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

---

## Vendored persistence packages

Every export on this page is **TanStack's own export**, re-exported from unmodified vendored builds at version **5.107.1**.

### From `@tanstack/query-persist-client-core`

Re-exported via `export * from "./vendor/query-persist-client-core/index.js"`.

### Values

- `persistQueryClient` — restores persisted state and subscribes to cache changes; returns `[unsubscribe, restorePromise]`.
- `persistQueryClientRestore` — restores persisted client into `queryClient` (`maxAge` default `86_400_000` ms, `buster` default `""`). Calls `persister.removeClient()` if a stored client is truthy and has a falsy `timestamp`, is expired, is busted, or if restore throws.
- `persistQueryClientSave` — dehydrates and saves through `persister.persistClient`.
- `persistQueryClientSubscribe` — subscribes to query and mutation caches and calls `persistQueryClientSave` on `added`, `removed`, or `updated` events.
- `experimental_createQueryPersister` — per-query persister passed as a query's `persister` option.
- `removeOldestQuery` — `PersistRetryer` helper that drops the query with the oldest `dataUpdatedAt`.
- `PERSISTER_KEY_PREFIX` — `"tanstack-query"` prefix for per-query keys (joined as `` `${prefix}-${queryHash}` ``).

### Types

- `Persister`, `PersistedClient`, `PersistedQuery`
- `PersistQueryClientOptions`, `PersistQueryClientRootOptions`, `PersistedQueryClientRestoreOptions`, `PersistedQueryClientSaveOptions`
- `PersistRetryer`, `AsyncStorage`, `MaybePromise`, `Promisable`
- `StoragePersisterOptions` (shadowed at the package root by `nsh-query`'s own `StoragePersisterOptions` for `createStoragePersister`)

### From `@tanstack/query-async-storage-persister`

Re-exported explicitly in `tsx/index.ts`.

- `createAsyncStoragePersister` — creates a throttled `Persister` over any `AsyncStorage<string>` (default `key: "REACT_QUERY_OFFLINE_CACHE"`, `throttleTime: 1000`, `serialize: JSON.stringify`, `deserialize: JSON.parse`). Passing `null` or `undefined` as `storage` returns a no-op persister.
- `AsyncPersistRetryer` (type) — `({ persistedClient, error, errorCount }) => Promisable<PersistedClient | undefined>`.
