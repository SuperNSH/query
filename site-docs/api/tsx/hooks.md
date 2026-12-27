---
title: Hooks
summary: Every hook exported by nsh-query for TSX, including aliases, Suspense stubs, diagnostics, and context hooks.
---

Covers hooks re-exported from `tsx/index.ts`. Query, mutation, prefetch, and cache-count hooks accept either a plain `QueryClient` or an `Accessor<QueryClient | undefined>` as an optional second argument, or read the client from `QueryClientProvider` (throwing `NshQueryError` with code `ERR_NSH_QUERY_NO_CLIENT` if none exists). `useQueryClient` and `useQueryDiagnostics` take `queryClient` as their first argument (`useQueryClient` accepts either `QueryClient` or `Accessor<QueryClient | undefined>`). `useIsRestoring`, `useQueryErrorResetBoundary`, and the `useSuspense*` stubs take no `queryClient` argument. The client is read once per component. Passing an explicit `queryClient` argument does **not** mount it — focus and reconnect listeners only run when `client.mount()` has been called (for example, by `QueryClientProvider`).

## Query hooks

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
  - With `combine`: returns a `Proxy` wrapping the whole combined value — `combine` **must return an object or array**. A primitive throws `NshQueryError(ERR_NSH_QUERY_COMBINE_VALUE)`; wrap it, for example `{ total }`.
  - Checks `suspense: true` (throws `NshQueryError(ERR_NSH_QUERY_NO_SUSPENSE)`) and `throwOnError` reactively.
  - Presence of `combine` is read once when the hook is called.

## Mutation hooks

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

## Cache observer hooks

- `useIsFetching(filters?, queryClient?) -> Accessor<number>`
  - `filters`: `QueryFilters` or `Accessor<QueryFilters>`.
- `useIsMutating(filters?, queryClient?) -> Accessor<number>`
  - `filters`: `MutationFilters` or `Accessor<MutationFilters>`.
- `useMutationState(options?, queryClient?) -> Accessor<Array<TResult>>`
  - `options`: `MutationStateOptions<TResult>` (`{ filters?, select? }`) or accessor. Uses `replaceEqualDeep` to avoid redundant updates.

## Prefetch hooks

- `usePrefetchQuery(options, queryClient?) -> void`
  - Calls `client.prefetchQuery` inside an `effect` whenever `options` changes.
- `usePrefetchInfiniteQuery(options, queryClient?) -> void`
  - Calls `client.prefetchInfiniteQuery` inside an `effect` whenever `options` changes.

## Context, reset, restoring, and diagnostics hooks

- `useQueryClient(queryClient?) -> QueryClient`
  - Returns explicit client or provider client; throws `NshQueryError(ERR_NSH_QUERY_NO_CLIENT)` if none exists.
- `useIsRestoring() -> Accessor<boolean>`
  - Reads `IsRestoringProvider` context (default `() => false`).
- `useQueryErrorResetBoundary() -> QueryErrorResetValue`
  - Reads `QueryErrorResetBoundary` context; returns no-op object if no boundary is mounted.
- `useQueryDiagnostics(queryClient?) -> Accessor<QueryDiagnostics>`
  - Subscribes to both caches and updates via `replaceEqualDeep` only when the snapshot actually changes.

## Suspense stubs (unsupported)

NSH has no Suspense boundary. These three hooks exist solely to throw `NshQueryError` with code `ERR_NSH_QUERY_NO_SUSPENSE`:

- `useSuspenseQuery(): never`
- `useSuspenseInfiniteQuery(): never`
- `useSuspenseQueries(): never`
