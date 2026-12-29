---
title: TSX API
summary: Reference of public exports in the nsh-query TSX adapter and vendored TanStack packages.
kind: api
---

## Adapter exports

| Export | Kind | Signature | Summary |
|---|---|---|---|
| `DefinedInitialDataOptions` | type | `type DefinedInitialDataOptions<TQueryFnData, TError, TData, TQueryKey extends QueryKey>` | Query options whose `initialData` is always defined. |
| `HydrationBoundary` | value | `function HydrationBoundary(props: HydrationBoundaryProps): JSX.Element` | Hydrates a dehydrated query state snapshot into the active `QueryClient`. |
| `HydrationBoundaryProps` | type | `interface HydrationBoundaryProps` | Props for `HydrationBoundary`. |
| `IsRestoringProvider` | value | `const IsRestoringProvider = IsRestoringContext.Provider` | Context provider signaling whether a persisted cache is currently restoring. |
| `MutationDiagnosticEntry` | type | `interface MutationDiagnosticEntry` | Diagnostic snapshot of a single cached mutation entry. |
| `MutationStateOptions` | type | `interface MutationStateOptions<TResult = MutationState>` | Options for filtering and projecting mutation cache entries in `useMutationState`. |
| `NshQueryError` | value | `class NshQueryError extends Error` | Error thrown by the nsh-query adapter with a stable string error code. |
| `PersistQueryClientProvider` | value | `function PersistQueryClientProvider(props: PersistQueryClientProviderProps): JSX.Element` | Provides a `QueryClient` while restoring from and subscribing to a persister. |
| `PersistQueryClientProviderProps` | type | `interface PersistQueryClientProviderProps` | Props for `PersistQueryClientProvider`. |
| `QueriesResults` | type | `type QueriesResults<T extends readonly unknown[]>` | Maps a tuple of query options types to their corresponding result types. |
| `QueryClientProvider` | value | `function QueryClientProvider(props: QueryClientProviderProps): JSX.Element` | Mounts a `QueryClient`, links app lifecycle focus tracking, and provides it via context. |
| `QueryClientProviderProps` | type | `interface QueryClientProviderProps` | Props for `QueryClientProvider`. |
| `QueryDiagnosticEntry` | type | `interface QueryDiagnosticEntry` | Diagnostic snapshot of a single cached query entry. |
| `QueryDiagnostics` | type | `interface QueryDiagnostics` | Diagnostic snapshot of all queries and mutations in a `QueryClient`. |
| `QueryErrorResetBoundary` | value | `function QueryErrorResetBoundary(props: QueryErrorResetBoundaryProps): JSX.Element` | Provides a boundary controller for resetting queries after an error. |
| `QueryErrorResetBoundaryProps` | type | `interface QueryErrorResetBoundaryProps` | Props for `QueryErrorResetBoundary`. |
| `QueryErrorResetValue` | type | `interface QueryErrorResetValue` | Controller returned by `useQueryErrorResetBoundary` to reset thrown query errors. |
| `StoragePersisterOptions` | type | `type StoragePersisterOptions` | Options for `createStoragePersister`, omitting the NSH `Storage` binding. |
| `UndefinedInitialDataOptions` | type | `type UndefinedInitialDataOptions<TQueryFnData, TError, TData, TQueryKey extends QueryKey>` | Query options whose `initialData` may be undefined. |
| `UseInfiniteQueryOptions` | type | `type UseInfiniteQueryOptions<TQueryFnData, TError, TData, TQueryKey extends QueryKey, TPageParam>` | Options passed to `useInfiniteQuery` and `infiniteQueryOptions`. |
| `UseMutateFunction` | type | `type UseMutateFunction<TData, TError, TVariables, TOnMutateResult>` | Fire-and-forget mutation trigger function returned by `useMutation`. |
| `UseMutationOptions` | type | `type UseMutationOptions<TData, TError, TVariables, TOnMutateResult>` | Options passed to `useMutation` and `mutationOptions`. |
| `UseMutationResult` | type | `type UseMutationResult<TData, TError, TVariables, TOnMutateResult>` | Reactive result object returned by `useMutation`. |
| `UseQueriesOptions` | type | `interface UseQueriesOptions<T extends readonly unknown[], TCombinedResult = QueriesResults<T>>` | Options for `useQueries`, including an optional `combine` projection. |
| `UseQueryOptions` | type | `type UseQueryOptions<TQueryFnData, TError, TData, TQueryKey extends QueryKey>` | Options passed to `useQuery` and `queryOptions`. |
| `createInfiniteQuery` | value | `const createInfiniteQuery = useInfiniteQuery` | Alias for `useInfiniteQuery`. |
| `createMutation` | value | `const createMutation = useMutation` | Alias for `useMutation`. |
| `createQueries` | value | `const createQueries = useQueries` | Alias for `useQueries`. |
| `createQuery` | value | `const createQuery = useQuery` | Alias for `useQuery`. |
| `createStoragePersister` | value | `function createStoragePersister(options: StoragePersisterOptions = {})` | Creates an async storage persister backed by NSH `Storage`. |
| `errorCodes` | value | `const errorCodes` | Stable error code constants used by `NshQueryError`. |
| `infiniteQueryOptions` | value | `function infiniteQueryOptions<...>(options: UseInfiniteQueryOptions<TQueryFnData, TError, TData, TQueryKey, TPageParam> & { ... }): UseInfiniteQueryOptions<TQueryFnData, TError, TData, TQueryKey, TPageParam> & QueryKeyWithDataTag<TQueryKey, InfiniteData<TQueryFnData>, TError>` | Identity helper that preserves type inference and data tags for infinite query options. |
| `mutationOptions` | value | `function mutationOptions<TData = unknown, TError = DefaultError, TVariables = void, TOnMutateResult = unknown>(options: UseMutationOptions<TData, TError, TVariables, TOnMutateResult>): UseMutationOptions<TData, TError, TVariables, TOnMutateResult>` | Identity helper that preserves type inference for mutation options. |
| `queryOptions` | value | `function queryOptions<...>(options: DefinedInitialDataOptions<...>): DefinedInitialDataOptions<...> & QueryKeyWithDataTag<...>`<br>`function queryOptions<...>(options: UndefinedInitialDataOptions<...>): UndefinedInitialDataOptions<...> & QueryKeyWithDataTag<...>` | Identity helper that preserves type inference and data tags for query options. |
| `useInfiniteQuery` | value | `function useInfiniteQuery<...>(options: Accessor<...> \| UseInfiniteQueryOptions<...>, queryClient?: QueryClient \| Accessor<...>): InfiniteQueryObserverResult<TData, TError>` | Subscribes to a paginated infinite query and returns a reactive result object. |
| `useIsFetching` | value | `function useIsFetching(filters?: QueryFilters \| Accessor<QueryFilters>, queryClient?: QueryClient \| Accessor<QueryClient \| undefined>): Accessor<number>` | Returns a reactive count of currently fetching queries matching `filters`. |
| `useIsMutating` | value | `function useIsMutating(filters?: MutationFilters \| Accessor<MutationFilters>, queryClient?: QueryClient \| Accessor<QueryClient \| undefined>): Accessor<number>` | Returns a reactive count of currently pending mutations matching `filters`. |
| `useIsRestoring` | value | `function useIsRestoring(): Accessor<boolean>` | Returns a reactive boolean accessor indicating whether cache restoration is in progress. |
| `useMutation` | value | `function useMutation<...>(options: Accessor<...> \| UseMutationOptions<...>, queryClient?: QueryClient \| Accessor<...>): UseMutationResult<TData, TError, TVariables, TOnMutateResult>` | Creates a mutation observer and returns reactive status fields with `mutate` and `mutateAsync`. |
| `useMutationState` | value | `function useMutationState<TResult = MutationState>(options?: Accessor<MutationStateOptions<TResult>> \| MutationStateOptions<TResult>, queryClient?: QueryClient \| Accessor<QueryClient \| undefined>): Accessor<Array<TResult>>` | Returns a reactive array of mutation states or projected values matching `options.filters`. |
| `usePrefetchInfiniteQuery` | value | `function usePrefetchInfiniteQuery<...>(options: Accessor<UseInfiniteQueryOptions<TQueryFnData, TError, TData, TQueryKey, TPageParam>> \| UseInfiniteQueryOptions<TQueryFnData, TError, TData, TQueryKey, TPageParam>, queryClient?: QueryClient \| Accessor<QueryClient \| undefined>): void` | Triggers a reactive infinite query prefetch whenever `options` updates. |
| `usePrefetchQuery` | value | `function usePrefetchQuery<TQueryFnData, TError, TData, TQueryKey extends QueryKey>(options: Accessor<UseQueryOptions<TQueryFnData, TError, TData, TQueryKey>> \| UseQueryOptions<TQueryFnData, TError, TData, TQueryKey>, queryClient?: QueryClient \| Accessor<QueryClient \| undefined>): void` | Triggers a reactive query prefetch whenever `options` updates. |
| `useQueries` | value | `function useQueries<T extends AnyOptions[], TCombinedResult = QueriesResults<T>>(options: Accessor<UseQueriesOptions<T, TCombinedResult>> \| UseQueriesOptions<T, TCombinedResult>, queryClient?: QueryClient \| Accessor<QueryClient \| undefined>): TCombinedResult` | Subscribes to multiple queries in parallel and returns a reactive array or combined object view. |
| `useQuery` | value | `function useQuery<...>(options, queryClient?): DefinedQueryObserverResult<...>`<br>`function useQuery<...>(options, queryClient?): QueryObserverResult<...>` | Subscribes to a query and returns a reactive observer result object. |
| `useQueryClient` | value | `function useQueryClient(queryClient?: QueryClient \| Accessor<QueryClient \| undefined>): QueryClient` | Returns the provided or context `QueryClient`, throwing if none is set. |
| `useQueryDiagnostics` | value | `function useQueryDiagnostics(queryClient?: QueryClient \| Accessor<QueryClient \| undefined>): Accessor<QueryDiagnostics>` | Returns a reactive `QueryDiagnostics` snapshot updated on cache changes. |
| `useQueryErrorResetBoundary` | value | `function useQueryErrorResetBoundary(): QueryErrorResetValue` | Returns the nearest `QueryErrorResetValue` controller from context. |
| `useSuspenseInfiniteQuery` | value | `function useSuspenseInfiniteQuery(): never` | Always throws `NshQueryError` because NSH does not support Suspense boundaries. |
| `useSuspenseQueries` | value | `function useSuspenseQueries(): never` | Always throws `NshQueryError` because NSH does not support Suspense boundaries. |
| `useSuspenseQuery` | value | `function useSuspenseQuery(): never` | Always throws `NshQueryError` because NSH does not support Suspense boundaries. |

### `HydrationBoundaryProps` fields

| Field | Type |
|---|---|
| `state?` | `DehydratedState \| null` |
| `options?` | `HydrateOptions` |
| `children?` | `JSX.Element` |

### `MutationDiagnosticEntry` fields

| Field | Type |
|---|---|
| `mutationId` | `number` |
| `mutationKey` | `readonly unknown[] \| undefined` |
| `status` | `string` |
| `failureCount` | `number` |

### `MutationStateOptions` fields

| Field | Type |
|---|---|
| `filters?` | `MutationFilters` |
| `select?` | `(mutation: Mutation<any, any, any, any>) => TResult` |

### `PersistQueryClientProviderProps` fields

| Field | Type |
|---|---|
| `client` | `QueryClient` |
| `persistOptions` | `Omit<PersistQueryClientOptions, "queryClient">` |
| `onSuccess?` | `() => unknown` |
| `onError?` | `(error: unknown) => unknown` |
| `children?` | `JSX.Element` |

### `QueryClientProviderProps` fields

| Field | Type |
|---|---|
| `client` | `QueryClient` |
| `children?` | `JSX.Element` |

### `QueryDiagnosticEntry` fields

| Field | Type |
|---|---|
| `queryHash` | `string` |
| `queryKey` | `readonly unknown[]` |
| `status` | `string` |
| `fetchStatus` | `string` |
| `observers` | `number` |
| `stale` | `boolean` |
| `dataUpdatedAt` | `number` |
| `failureCount` | `number` |

### `QueryDiagnostics` fields

| Field | Type |
|---|---|
| `queries` | `QueryDiagnosticEntry[]` |
| `mutations` | `MutationDiagnosticEntry[]` |

### `QueryErrorResetBoundaryProps` fields

| Field | Type |
|---|---|
| `children?` | `JSX.Element` |

### `QueryErrorResetValue` fields

| Field | Type |
|---|---|
| `isReset` | `(): boolean` |
| `reset` | `(): void` |
| `clearReset` | `(): void` |

### `UseQueriesOptions` fields

| Field | Type |
|---|---|
| `queries` | `readonly [...T]` |
| `combine?` | `(results: QueriesResults<T>) => TCombinedResult` |

### `errorCodes` values

| Key | Value |
|---|---|
| `noClient` | `"ERR_NSH_QUERY_NO_CLIENT"` |
| `noSuspense` | `"ERR_NSH_QUERY_NO_SUSPENSE"` |
| `combineValue` | `"ERR_NSH_QUERY_COMBINE_VALUE"` |

## Vendored `@tanstack/query-core` (upstream)

Upstream re-exports from `@tanstack/query-core` 5.107.1. See [TanStack Query core docs](https://tanstack.com/query/latest/docs/reference/QueryClient).

- `AnyDataTag`
- `CancelOptions`
- `CancelledError`
- `DataTag`
- `DefaultError`
- `DefaultOptions`
- `DefaultedInfiniteQueryObserverOptions`
- `DefaultedQueryObserverOptions`
- `DefinedInfiniteQueryObserverResult`
- `DefinedQueryObserverResult`
- `DehydrateOptions`
- `DehydratedState`
- `DistributiveOmit`
- `EnsureInfiniteQueryDataOptions`
- `EnsureQueryDataOptions`
- `FetchInfiniteQueryOptions`
- `FetchNextPageOptions`
- `FetchPreviousPageOptions`
- `FetchQueryOptions`
- `FetchStatus`
- `FocusManager`
- `GetNextPageParamFunction`
- `GetPreviousPageParamFunction`
- `HydrateOptions`
- `InferDataFromTag`
- `InferErrorFromTag`
- `InfiniteData`
- `InfiniteQueryExecuteOptions`
- `InfiniteQueryObserver`
- `InfiniteQueryObserverBaseResult`
- `InfiniteQueryObserverLoadingErrorResult`
- `InfiniteQueryObserverLoadingResult`
- `InfiniteQueryObserverOptions`
- `InfiniteQueryObserverPendingResult`
- `InfiniteQueryObserverPlaceholderResult`
- `InfiniteQueryObserverRefetchErrorResult`
- `InfiniteQueryObserverResult`
- `InfiniteQueryObserverSuccessResult`
- `InfiniteQueryPageParamsOptions`
- `InitialDataFunction`
- `InitialPageParam`
- `InvalidateOptions`
- `InvalidateQueryFilters`
- `ManagedTimerId`
- `MutateFunction`
- `MutateFunctionRest`
- `MutateOptions`
- `Mutation`
- `MutationCache`
- `MutationCacheConfig`
- `MutationCacheNotifyEvent`
- `MutationFilters`
- `MutationFunction`
- `MutationFunctionContext`
- `MutationKey`
- `MutationMeta`
- `MutationObserver`
- `MutationObserverBaseResult`
- `MutationObserverErrorResult`
- `MutationObserverIdleResult`
- `MutationObserverLoadingResult`
- `MutationObserverOptions`
- `MutationObserverResult`
- `MutationObserverSuccessResult`
- `MutationOptions`
- `MutationScope`
- `MutationState`
- `MutationStatus`
- `NetworkMode`
- `NonUndefinedGuard`
- `NotifyEvent`
- `NotifyEventType`
- `NotifyOnChangeProps`
- `OmitKeyof`
- `OnlineManager`
- `Override`
- `PlaceholderDataFunction`
- `QueriesObserver`
- `QueriesObserverOptions`
- `QueriesPlaceholderDataFunction`
- `Query`
- `QueryBooleanOption`
- `QueryCache`
- `QueryCacheConfig`
- `QueryCacheNotifyEvent`
- `QueryClient`
- `QueryClientConfig`
- `QueryExecuteOptions`
- `QueryFilters`
- `QueryFunction`
- `QueryFunctionContext`
- `QueryKey`
- `QueryKeyHashFunction`
- `QueryKeyWithDataTag`
- `QueryMeta`
- `QueryObserver`
- `QueryObserverBaseResult`
- `QueryObserverLoadingErrorResult`
- `QueryObserverLoadingResult`
- `QueryObserverOptions`
- `QueryObserverPendingResult`
- `QueryObserverPlaceholderResult`
- `QueryObserverRefetchErrorResult`
- `QueryObserverResult`
- `QueryObserverSuccessResult`
- `QueryOptions`
- `QueryPersister`
- `QueryState`
- `QueryStatus`
- `RefetchOptions`
- `RefetchQueryFilters`
- `Register`
- `ResetOptions`
- `ResultOptions`
- `SetDataOptions`
- `SkipToken`
- `StaleTime`
- `StaleTimeFunction`
- `ThrowOnError`
- `TimeoutCallback`
- `TimeoutManager`
- `TimeoutProvider`
- `UnsetMarker`
- `Updater`
- `WithRequired`
- `dataTagErrorSymbol`
- `dataTagSymbol`
- `defaultScheduler`
- `defaultShouldDehydrateMutation`
- `defaultShouldDehydrateQuery`
- `dehydrate`
- `dehydrateQuery`
- `environmentManager`
- `experimental_streamedQuery`
- `focusManager`
- `hashKey`
- `hydrate`
- `isCancelledError`
- `isServer`
- `keepPreviousData`
- `matchMutation`
- `matchQuery`
- `noop`
- `notifyManager`
- `onlineManager`
- `partialMatchKey`
- `replaceEqualDeep`
- `shouldThrowError`
- `skipToken`
- `timeoutManager`
- `unsetMarker`

## Vendored `@tanstack/query-persist-client-core` (upstream)

Upstream re-exports from `@tanstack/query-persist-client-core` 5.107.1. See [TanStack persist client docs](https://tanstack.com/query/latest/docs/framework/react/plugins/persistQueryClient).

- `AsyncStorage`
- `MaybePromise`
- `PERSISTER_KEY_PREFIX`
- `PersistQueryClientOptions`
- `PersistQueryClientRootOptions`
- `PersistRetryer`
- `PersistedClient`
- `PersistedQuery`
- `PersistedQueryClientRestoreOptions`
- `PersistedQueryClientSaveOptions`
- `Persister`
- `Promisable`
- `experimental_createQueryPersister`
- `persistQueryClient`
- `persistQueryClientRestore`
- `persistQueryClientSave`
- `persistQueryClientSubscribe`
- `removeOldestQuery`

## Vendored `@tanstack/query-async-storage-persister` (upstream)

Upstream re-exports from `@tanstack/query-async-storage-persister` 5.107.1. See [TanStack async storage persister docs](https://tanstack.com/query/latest/docs/framework/react/plugins/createAsyncStoragePersister).

- `AsyncPersistRetryer`
- `createAsyncStoragePersister`
