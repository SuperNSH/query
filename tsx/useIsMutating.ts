import type { MutationFilters, QueryClient } from "./vendor/query-core/index.js";
import { type Accessor, cleanup, effect, signal, untracked } from "nsh";
import { resolveQueryClient } from "./QueryClientProvider";

/** Returns a reactive count of currently pending mutations matching `filters`. */
export function useIsMutating(
  filters?: MutationFilters | Accessor<MutationFilters>,
  queryClient?: QueryClient | Accessor<QueryClient | undefined>,
): Accessor<number> {
  const client = resolveQueryClient(queryClient);
  const readFilters = typeof filters === "function" ? filters : () => filters;
  const count = signal(untracked(() => client.isMutating(readFilters())));

  const unsubscribe = client.getMutationCache().subscribe(() => {
    untracked(() => count.set(client.isMutating(readFilters())));
  });
  cleanup(unsubscribe);

  effect(() => {
    const next = readFilters();
    untracked(() => count.set(client.isMutating(next)));
  });

  return count;
}
