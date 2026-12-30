import type { DefaultError, InfiniteData, QueryClient, QueryKey } from "./vendor/query-core/index.js";
import { type Accessor, effect, untracked } from "nsh";
import { resolveQueryClient } from "./QueryClientProvider";
import type { UseInfiniteQueryOptions, UseQueryOptions } from "./types";

/**
 * Loads a query into the cache before a screen needs it. It returns nothing, never throws the fetch error, and does not retry by default.
 *
 * @throws `NshQueryError` with code `ERR_NSH_QUERY_NO_CLIENT` when you pass no client and there is no `QueryClientProvider` above.
 */
export function usePrefetchQuery<TQueryFnData = unknown, TError = DefaultError, TData = TQueryFnData, TQueryKey extends QueryKey = QueryKey>(
  options: Accessor<UseQueryOptions<TQueryFnData, TError, TData, TQueryKey>> | UseQueryOptions<TQueryFnData, TError, TData, TQueryKey>,
  queryClient?: QueryClient | Accessor<QueryClient | undefined>,
): void {
  const client = resolveQueryClient(queryClient);
  const readOptions = typeof options === "function" ? options : () => options;
  effect(() => {
    const next = readOptions();
    untracked(() => void client.prefetchQuery(next as never));
  });
}

/**
 * Loads the first page of an infinite query into the cache before a screen needs it. It does not retry by default.
 *
 * @throws `NshQueryError` with code `ERR_NSH_QUERY_NO_CLIENT` when you pass no client and there is no `QueryClientProvider` above.
 */
export function usePrefetchInfiniteQuery<
  TQueryFnData = unknown,
  TError = DefaultError,
  TData = InfiniteData<TQueryFnData>,
  TQueryKey extends QueryKey = QueryKey,
  TPageParam = unknown,
>(
  options: Accessor<UseInfiniteQueryOptions<TQueryFnData, TError, TData, TQueryKey, TPageParam>> | UseInfiniteQueryOptions<TQueryFnData, TError, TData, TQueryKey, TPageParam>,
  queryClient?: QueryClient | Accessor<QueryClient | undefined>,
): void {
  const client = resolveQueryClient(queryClient);
  const readOptions = typeof options === "function" ? options : () => options;
  effect(() => {
    const next = readOptions();
    untracked(() => void client.prefetchInfiniteQuery(next as never));
  });
}
