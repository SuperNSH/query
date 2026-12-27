import type { Mutation, Query, QueryClient } from "./vendor/query-core/index.js";
import { replaceEqualDeep } from "./vendor/query-core/index.js";
import { type Accessor, cleanup, signal, untracked } from "nsh";
import { resolveQueryClient } from "./QueryClientProvider";

/** Diagnostic snapshot of a single cached query entry. */
export interface QueryDiagnosticEntry {
  queryHash: string;
  queryKey: readonly unknown[];
  status: string;
  fetchStatus: string;
  observers: number;
  stale: boolean;
  dataUpdatedAt: number;
  failureCount: number;
}

/** Diagnostic snapshot of a single cached mutation entry. */
export interface MutationDiagnosticEntry {
  mutationId: number;
  mutationKey: readonly unknown[] | undefined;
  status: string;
  failureCount: number;
}

/** Diagnostic snapshot of all queries and mutations in a `QueryClient`. */
export interface QueryDiagnostics {
  queries: QueryDiagnosticEntry[];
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

/** Returns a reactive `QueryDiagnostics` snapshot updated on cache changes. */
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
