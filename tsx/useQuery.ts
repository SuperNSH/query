import { type DefaultError, type QueryClient, type QueryKey, QueryObserver, type QueryObserverResult, type DefinedQueryObserverResult } from "./vendor/query-core/index.js";
import type { Accessor } from "nsh";
import { useBaseQuery } from "./useBaseQuery";
import type { DefinedInitialDataOptions, UndefinedInitialDataOptions, UseQueryOptions } from "./types";

/**
 * Loads data for a key, caches it, and returns an object that updates as the data changes.
 *
 * Read fields such as `data` and `isPending` inside your view. Destructuring them reads them only once.
 *
 * @throws `NshQueryError` with code `ERR_NSH_QUERY_NO_CLIENT` when you pass no client and there is no `QueryClientProvider` above.
 * @throws `NshQueryError` with code `ERR_NSH_QUERY_NO_SUSPENSE` when `suspense` is `true`.
 * @throws The error from `queryFn`, when `throwOnError` is `true` or returns `true`. Your nearest `ErrorBoundary` receives it.
 */
export function useQuery<TQueryFnData = unknown, TError = DefaultError, TData = TQueryFnData, TQueryKey extends QueryKey = QueryKey>(
  options: Accessor<DefinedInitialDataOptions<TQueryFnData, TError, TData, TQueryKey>> | DefinedInitialDataOptions<TQueryFnData, TError, TData, TQueryKey>,
  queryClient?: QueryClient | Accessor<QueryClient | undefined>,
): DefinedQueryObserverResult<TData, TError>;
export function useQuery<TQueryFnData = unknown, TError = DefaultError, TData = TQueryFnData, TQueryKey extends QueryKey = QueryKey>(
  options: Accessor<UndefinedInitialDataOptions<TQueryFnData, TError, TData, TQueryKey>> | UndefinedInitialDataOptions<TQueryFnData, TError, TData, TQueryKey>,
  queryClient?: QueryClient | Accessor<QueryClient | undefined>,
): QueryObserverResult<TData, TError>;
export function useQuery<TQueryFnData = unknown, TError = DefaultError, TData = TQueryFnData, TQueryKey extends QueryKey = QueryKey>(
  options: Accessor<UseQueryOptions<TQueryFnData, TError, TData, TQueryKey>> | UseQueryOptions<TQueryFnData, TError, TData, TQueryKey>,
  queryClient?: QueryClient | Accessor<QueryClient | undefined>,
): QueryObserverResult<TData, TError> {
  return useBaseQuery<QueryObserverResult<TData, TError>>(options as never, QueryObserver, queryClient);
}

/** The same function as `useQuery`, under the name the guides use. */
export const createQuery = useQuery;
