import {
  type Mutation,
  type MutationFilters,
  type MutationState,
  type QueryClient,
  replaceEqualDeep,
} from "./vendor/query-core/index.js";
import { type Accessor, cleanup, effect, signal, untracked } from "nsh";
import { resolveQueryClient } from "./QueryClientProvider";

/** Options for `useMutationState`. */
export interface MutationStateOptions<TResult = MutationState> {
  /** Picks which mutations to read. Without it, you get all of them. */
  filters?: MutationFilters;
  /** Picks a value from each mutation. Without it, you get the full `MutationState`. */
  select?: (mutation: Mutation<any, any, any, any>) => TResult;
}

/**
 * Returns a function that gives the state of every matching mutation. Use it to show a pending change on another screen.
 *
 * @throws `NshQueryError` with code `ERR_NSH_QUERY_NO_CLIENT` when you pass no client and there is no `QueryClientProvider` above.
 */
export function useMutationState<TResult = MutationState>(
  options?: Accessor<MutationStateOptions<TResult>> | MutationStateOptions<TResult>,
  queryClient?: QueryClient | Accessor<QueryClient | undefined>,
): Accessor<Array<TResult>> {
  const client = resolveQueryClient(queryClient);
  const cache = client.getMutationCache();
  const readOptions = typeof options === "function" ? options : () => options ?? {};

  const select = (current: MutationStateOptions<TResult>): TResult[] =>
    cache.findAll(current.filters).map((mutation) =>
      (current.select ? current.select(mutation) : mutation.state) as TResult,
    );

  const result = signal<TResult[]>(untracked(() => select(readOptions())));

  const unsubscribe = cache.subscribe(() => {
    untracked(() => {
      const next = replaceEqualDeep(result(), select(readOptions()));
      if (next !== result()) result.set(next);
    });
  });
  cleanup(unsubscribe);

  effect(() => {
    const next = readOptions();
    untracked(() => {
      const replaced = replaceEqualDeep(result(), select(next));
      if (replaced !== result()) result.set(replaced);
    });
  });

  return result;
}
