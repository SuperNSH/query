---
title: Rust & TSX API
summary: Main exports of nsh-query in Rust and TSX.
---

## Rust Exports (`nsh_query`)

- **Query hooks**: `use_query`, `use_query_with`, `use_query_config`, `use_query_manual`, `use_query_select`, `use_queries`, `use_queries_combined`, `use_infinite_query`.
- **Mutation hooks**: `use_mutation`, `use_mutation_with`, `use_mutation_with_context`, `use_is_mutating`, `use_mutation_state`.
- **Client & managers**: `QueryClient`, `query_client()`, `QueryOptions`, `QueryConfig<T, E>`, `FocusManager`, `OnlineManager`, `use_diagnostics`.
- **Optional `persist` feature**: `dehydrate`, `hydrate`, `persist_to_storage`, `restore_from_storage`, `use_is_restoring`.
- **Optional `http-cache` feature**: `HttpBackend`, `HttpCache`.

## TSX Exports (`"nsh-query"`)

- **Core primitives**: `createQuery` / `useQuery`, `createInfiniteQuery` / `useInfiniteQuery`, `createMutation` / `useMutation`, `createQueries` / `useQueries`.
- **Option builders**: `queryOptions`, `infiniteQueryOptions`, `mutationOptions`.
- **Providers & boundaries**: `QueryClientProvider`, `PersistQueryClientProvider`, `HydrationBoundary`, `IsRestoringProvider`, `QueryErrorResetBoundary`.
- **Managers**: `focusManager`, `onlineManager`.
- **Persistence and diagnostics**: `createStoragePersister`, `useIsFetching`, `useIsMutating`, `useMutationState`, `useQueryDiagnostics`, `NshQueryError`, `errorCodes`.
