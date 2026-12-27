import { type DefaultError, type QueryClient, type QueryKey, QueryObserver, type QueryObserverResult, type DefinedQueryObserverResult } from "./vendor/query-core/index.js";
import type { Accessor } from "nsh";
import { useBaseQuery } from "./useBaseQuery";
import type { DefinedInitialDataOptions, UndefinedInitialDataOptions, UseQueryOptions } from "./types";

/** Subscribes to a query and returns a reactive observer result object. */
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

/** Alias for `useQuery`. */
export const createQuery = useQuery;
