---
title: Providers, Options, Persistence & Errors
summary: Providers, boundaries, option helpers, createStoragePersister, NshQueryError, errorCodes, and adapter types.
---

Covers adapter components, helpers, errors, and types exported from `tsx/index.ts` and `tsx/types.ts`.

## Providers and boundaries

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

## Option helpers

All three return their argument unchanged while preserving TypeScript inference and data tags:

- `queryOptions(options)` — preserves `QueryKeyWithDataTag` for `useQuery`, `getQueryData`, `setQueryData`, and `prefetchQuery`.
- `infiniteQueryOptions(options)` — preserves `QueryKeyWithDataTag` for `InfiniteData`.
- `mutationOptions(options)` — typed helper for `useMutation`.

## Persistence helper

- `createStoragePersister(options?: StoragePersisterOptions) -> Persister`
  - Wraps TanStack's `createAsyncStoragePersister` over NSH's `Storage`.
  - Default `key`: `"nsh-query-client"`.
  - Default `throttleTime`: `1000` ms.
  - Default `serialize`: `JSON.stringify`; default `deserialize`: `JSON.parse`.
- `StoragePersisterOptions`: `Omit<Parameters<typeof createAsyncStoragePersister>[0], "storage">`. Note that this adapter type shadows the `StoragePersisterOptions` type exported by `@tanstack/query-persist-client-core`.

## Errors and error codes

- `NshQueryError`: extends `Error`, sets `name = "NshQueryError"`, adds `readonly code: string`.
- `errorCodes`:
  - `errorCodes.noClient`: `"ERR_NSH_QUERY_NO_CLIENT"`
  - `errorCodes.noSuspense`: `"ERR_NSH_QUERY_NO_SUSPENSE"`
  - `errorCodes.combineValue`: `"ERR_NSH_QUERY_COMBINE_VALUE"` (`useQueries` got a `combine` that returns a number, string or other primitive)

Match on `error.code`, not `error.message`.

## Adapter TypeScript types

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
