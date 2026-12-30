import type { Mutation, Query, QueryClient } from "./vendor/query-core/index.js";
import { replaceEqualDeep } from "./vendor/query-core/index.js";
import { type Accessor, cleanup, signal, untracked } from "nsh";
import { resolveQueryClient } from "./QueryClientProvider";

/** One query in the debug report. */
export interface QueryDiagnosticEntry {
  /** The key as one string. */
  queryHash: string;
  /** The key you set. */
  queryKey: readonly unknown[];
  /** `"pending"`, `"error"`, or `"success"`. */
  status: string;
  /** `"fetching"`, `"paused"`, or `"idle"`. */
  fetchStatus: string;
  /** How many mounted hooks use this query. */
  observers: number;
  /** `true` when the data is missing or out of date. Without a mounted hook, only `invalidateQueries` or a failed load makes data out of date. */
  stale: boolean;
  /** When the data last changed, in Unix milliseconds. It is `0` before the first load. */
  dataUpdatedAt: number;
  /** How many attempts of the latest load failed. */
  failureCount: number;
}

/** One mutation in the debug report. */
export interface MutationDiagnosticEntry {
  /** A number that is different for every mutation. */
  mutationId: number;
  /** The key you set, or `undefined`. */
  mutationKey: readonly unknown[] | undefined;
  /** `"idle"`, `"pending"`, `"success"`, or `"error"`. */
  status: string;
  /** How many attempts failed. */
  failureCount: number;
}

/** A list of everything in the cache, for a debug screen. */
export interface QueryDiagnostics {
  /** Every cached query. */
  queries: QueryDiagnosticEntry[];
  /** Every tracked mutation. */
  mutations: MutationDiagnosticEntry[];
}

const snapshot = (client: QueryClient): QueryDiagnostics => ({
  queries: client.getQueryCache().getAll().map((query: Query) => ({
    queryHash: query.queryHash,
    queryKey: query.queryKey,
    status: query.state.status,
    fetchStatus: query.state.fetchStatus,
    observers: query.getObserversCount(),
    stale: query.isStale(),
    dataUpdatedAt: query.state.dataUpdatedAt,
    failureCount: query.state.fetchFailureCount,
  })),
  mutations: client.getMutationCache().getAll().map((mutation: Mutation) => ({
    mutationId: mutation.mutationId,
    mutationKey: mutation.options.mutationKey,
    status: mutation.state.status,
    failureCount: mutation.state.failureCount,
  })),
});

/**
 * Returns a function that gives a live list of all queries and mutations. Use it to build a debug screen.
 *
 * @throws `NshQueryError` with code `ERR_NSH_QUERY_NO_CLIENT` when you pass no client and there is no `QueryClientProvider` above.
 */
export function useQueryDiagnostics(queryClient?: QueryClient | Accessor<QueryClient | undefined>): Accessor<QueryDiagnostics> {
  const client = resolveQueryClient(queryClient);
  const current = signal(untracked(() => snapshot(client)));

  const refresh = () => {
    const next = replaceEqualDeep(untracked(current), snapshot(client));
    if (next !== untracked(current)) current.set(next);
  };
  const stopQueries = client.getQueryCache().subscribe(refresh);
  const stopMutations = client.getMutationCache().subscribe(refresh);
  cleanup(() => {
    stopQueries();
    stopMutations();
  });

  return current;
}
