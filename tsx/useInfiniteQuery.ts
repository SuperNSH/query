import {
  type DefaultError,
  type InfiniteData,
  InfiniteQueryObserver,
  type InfiniteQueryObserverResult,
  type QueryClient,
  type QueryKey,
} from "./vendor/query-core/index.js";
import type { Accessor } from "nsh";
import { useBaseQuery } from "./useBaseQuery";
import type { UseInfiniteQueryOptions } from "./types";

/**
 * Loads a list page by page and keeps all loaded pages under one key.
 *
 * @throws `NshQueryError` with code `ERR_NSH_QUERY_NO_CLIENT` when you pass no client and there is no `QueryClientProvider` above.
 * @throws `NshQueryError` with code `ERR_NSH_QUERY_NO_SUSPENSE` when `suspense` is `true`.
 * @throws The error from `queryFn`, when `throwOnError` is `true` or returns `true`. Your nearest `ErrorBoundary` receives it.
 */
export function useInfiniteQuery<
  TQueryFnData = unknown,
  TError = DefaultError,
  TData = InfiniteData<TQueryFnData>,
  TQueryKey extends QueryKey = QueryKey,
  TPageParam = unknown,
>(
  options: Accessor<UseInfiniteQueryOptions<TQueryFnData, TError, TData, TQueryKey, TPageParam>> | UseInfiniteQueryOptions<TQueryFnData, TError, TData, TQueryKey, TPageParam>,
  queryClient?: QueryClient | Accessor<QueryClient | undefined>,
): InfiniteQueryObserverResult<TData, TError> {
  return useBaseQuery<InfiniteQueryObserverResult<TData, TError>>(options as never, InfiniteQueryObserver as never, queryClient);
}

/** The same function as `useInfiniteQuery`, under the name the guides use. */
export const createInfiniteQuery = useInfiniteQuery;
