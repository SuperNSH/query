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

/** Subscribes to a paginated infinite query and returns a reactive result object. */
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

/** Alias for `useInfiniteQuery`. */
export const createInfiniteQuery = useInfiniteQuery;
