---
title: TSX API — Hooks
summary: Every hook exported by nsh-query for TSX, including aliases, Suspense stubs, diagnostics, and context hooks.
---

Covers hooks re-exported from `tsx/index.ts`. Query, mutation, prefetch, and cache-count hooks accept either a plain `QueryClient` or an `Accessor<QueryClient | undefined>` as an optional second argument, or read the client from `QueryClientProvider` (throwing `NshQueryError` with code `ERR_NSH_QUERY_NO_CLIENT` if none exists). `useQueryClient` and `useQueryDiagnostics` take `queryClient` as their first argument (`useQueryClient` accepts either `QueryClient` or `Accessor<QueryClient | undefined>`). `useIsRestoring`, `useQueryErrorResetBoundary`, and the `useSuspense*` stubs take no `queryClient` argument. The client is read once per component.

## Query hooks

- `useQuery(options, queryClient?)` / alias `createQuery`
  - `options`: `UseQueryOptions` or `Accessor<UseQueryOptions>`. Supports `DefinedInitialDataOptions` and `UndefinedInitialDataOptions` overloads.
  - Returns: `QueryObserverResult<TData, TError>` (or `DefinedQueryObserverResult<TData, TError>`), wrapped in `reactiveResult` so each property is a getter over its own `computed()` memo.
  - Throws `NshQueryError(ERR_NSH_QUERY_NO_SUSPENSE)` if `suspense: true` (checked reactively when options change).
- `useInfiniteQuery(options, queryClient?)` / alias `createInfiniteQuery`
  - `options`: `UseInfiniteQueryOptions` or `Accessor<UseInfiniteQueryOptions>`.
  - Returns: `InfiniteQueryObserverResult<TData, TError>`, wrapped in `reactiveResult`.
  - Throws `NshQueryError(ERR_NSH_QUERY_NO_SUSPENSE)` if `suspense: true` (checked reactively when options change).
- `useQueries(options, queryClient?)` / alias `createQueries`
  - `options`: `UseQueriesOptions<T, TCombinedResult>` (`{ queries, combine? }`) or accessor.
  - Without `combine`: returns an array-like proxy with one memo per index and field.
  - With `combine`: returns a proxy reading the whole combined value.
  - Checks `suspense: true` (throws `NshQueryError(ERR_NSH_QUERY_NO_SUSPENSE)`) and `throwOnError` reactively.
  - Presence of `combine` is read once when the hook is called.

## Mutation hooks

- `useMutation(options, queryClient?)` / alias `createMutation`
  - `options`: `UseMutationOptions<TData, TError, TVariables, TOnMutateResult>` or accessor.
  - Returns: `UseMutationResult<TData, TError, TVariables, TOnMutateResult>` wrapped in `reactiveResult`.
  - `mutate(...)` attaches `.catch(noop)` and never rejects; `mutateAsync(...)` returns the underlying `Promise`.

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
