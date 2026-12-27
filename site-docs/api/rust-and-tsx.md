---
title: API Reference
summary: Index of every public export in nsh-query for Rust and TSX, including vendored TanStack re-exports.
---

After this page, you can jump directly to the exact Rust or TSX API reference page for any export.

Every export listed in `src/lib.rs` (93 Rust items) and `tsx/index.ts` (49 adapter items plus re-exports from `@tanstack/query-core`, `@tanstack/query-persist-client-core`, and `@tanstack/query-async-storage-persister` 5.107.1) is documented below and checked in CI by `scripts/check-docs-exports.mjs`.

## Rust API (`nsh_query`)

- [Client & Caches](/query/latest/docs/api/rust/client-and-caches/) — `QueryClient`, `query_client`, filters, `QueryState`, `match_query`, `match_mutation`, `hash_key`, `QueryCache`, `MutationCache`, callbacks, subscriptions.
- [Queries, Infinite Queries & Hooks](/query/latest/docs/api/rust/queries-and-hooks/) — `Query`, `FetchQueryError`, `use_query*`, `use_queries*`, `use_query_select`, `use_prefetch_*`, `use_is_fetching`, `use_is_mutating`, `use_mutation_state`, `QueryErrorResetBoundary`, `InfiniteQuery`, `InfiniteQueryOptions`, `use_infinite_query`.
- [Mutations](/query/latest/docs/api/rust/mutations/) — `Mutation`, `MutationOptions`, `MutateOptions`, `MutationState`, `MutationDefaults`, `use_mutation*`.
- [Options, Status & Core Types](/query/latest/docs/api/rust/options-and-types/) — `QueryOptions`, `QueryConfig`, `QueryContext`, `PageDirection`, `Status`, `FetchStatus`, and `gpui-query` re-exports.
- [Managers, Persist, HTTP Cache & Diagnostics](/query/latest/docs/api/rust/managers-persist-and-diagnostics/) — `FocusManager`, `OnlineManager`, `persist` feature items, `http-cache` feature items, diagnostics.

## TSX API (`"nsh-query"`)

- [TSX Hooks](/query/latest/docs/api/tsx/hooks/) — `useQuery` / `createQuery`, `useInfiniteQuery` / `createInfiniteQuery`, `useMutation` / `createMutation`, `useQueries` / `createQueries`, `useIsFetching`, `useIsMutating`, `useMutationState`, `usePrefetchQuery`, `usePrefetchInfiniteQuery`, `useSuspense*`, `useQueryDiagnostics`, `useIsRestoring`, `useQueryClient`, `useQueryErrorResetBoundary`.
- [TSX Providers, Option Helpers & Errors](/query/latest/docs/api/tsx/providers-options-and-errors/) — `QueryClientProvider`, `PersistQueryClientProvider`, `HydrationBoundary`, `IsRestoringProvider`, `QueryErrorResetBoundary`, `queryOptions`, `infiniteQueryOptions`, `mutationOptions`, `createStoragePersister`, `NshQueryError`, `errorCodes`, adapter types.
- [Vendored `@tanstack/query-core` Exports](/query/latest/docs/api/tsx/tanstack-core/) — every value, constant, and type re-exported from TanStack Query Core 5.107.1.
- [Vendored TanStack Persistence Exports](/query/latest/docs/api/tsx/tanstack-persistence/) — every export re-exported from `@tanstack/query-persist-client-core` and `@tanstack/query-async-storage-persister` 5.107.1.

## Quick concept mapping

| Concept | Rust | TSX |
|---|---|---|
| Query hook | `use_query`, `use_query_with`, `use_query_config`, `use_query_by`, `use_query_by_config` | `useQuery`, `createQuery` |
| Mutation hook | `use_mutation`, `use_mutation_with`, `use_mutation_with_context` | `useMutation`, `createMutation` |
| Infinite hook | `use_infinite_query` | `useInfiniteQuery`, `createInfiniteQuery` |
| Parallel queries | `use_queries`, `use_queries_combined` | `useQueries`, `createQueries` |
| Client | `query_client()` -> `QueryClient` | `QueryClient`, `useQueryClient()` |
| Managers | `focus_manager()`, `online_manager()` | `focusManager`, `onlineManager` |
| Diagnostics | `QueryClient::diagnostics()`, `use_diagnostics()` | `useQueryDiagnostics()` |
| Persistence | `dehydrate`, `hydrate`, `persist_to_storage`, `restore_from_storage` (`persist` feature) | `createStoragePersister`, `PersistQueryClientProvider`, `dehydrate`, `hydrate` |
| HTTP cache | `HttpBackend`, `HttpCache` (`http-cache` feature) | Not included |
