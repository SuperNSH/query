import {
  type Mutation,
  type MutationFilters,
  type MutationState,
  type QueryClient,
  replaceEqualDeep,
} from "./vendor/query-core/index.js";
import { type Accessor, cleanup, effect, signal, untracked } from "nsh";
import { resolveQueryClient } from "./QueryClientProvider";

/** Options for filtering and projecting mutation cache entries in `useMutationState`. */
export interface MutationStateOptions<TResult = MutationState> {
  filters?: MutationFilters;
  select?: (mutation: Mutation<any, any, any, any>) => TResult;
}

/** Returns a reactive array of mutation states or projected values matching `options.filters`. */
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
