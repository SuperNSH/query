import type { QueryClient, QueryFilters } from "./vendor/query-core/index.js";
import { type Accessor, cleanup, effect, signal, untracked } from "nsh";
import { resolveQueryClient } from "./QueryClientProvider";

/**
 * Returns a function that gives the number of queries loading right now. Use it for an app-wide loading sign.
 *
 * @throws `NshQueryError` with code `ERR_NSH_QUERY_NO_CLIENT` when you pass no client and there is no `QueryClientProvider` above.
 */
export function useIsFetching(
  filters?: QueryFilters | Accessor<QueryFilters>,
  queryClient?: QueryClient | Accessor<QueryClient | undefined>,
): Accessor<number> {
  const client = resolveQueryClient(queryClient);
  const readFilters = typeof filters === "function" ? filters : () => filters;
  const count = signal(untracked(() => client.isFetching(readFilters())));

  const unsubscribe = client.getQueryCache().subscribe(() => {
    untracked(() => count.set(client.isFetching(readFilters())));
  });
  cleanup(unsubscribe);

  effect(() => {
    const next = readFilters();
    untracked(() => count.set(client.isFetching(next)));
  });

  return count;
}
