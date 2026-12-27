import {
  type DefaultError,
  type InfiniteQueryObserver,
  type QueryClient,
  type QueryObserver,
  type QueryObserverOptions,
  type QueryObserverResult,
  shouldThrowError,
} from "./vendor/query-core/index.js";
import { type Accessor, cleanup, effect, signal, untracked } from "nsh";
import { NshQueryError, errorCodes } from "./errors";
import { useIsRestoring } from "./isRestoring";
import { useQueryErrorResetBoundary } from "./QueryErrorResetBoundary";
import { resolveQueryClient } from "./QueryClientProvider";
import { reactiveResult } from "./result";

/** Throws `NshQueryError` if `options.suspense` is enabled. */
export function assertNoSuspense(options: { suspense?: unknown }): void {
  if (options.suspense) {
    throw new NshQueryError(
      errorCodes.noSuspense,
      "nsh-query: suspense is not supported, because NSH has no Suspense boundary. Read isPending instead.",
    );
  }
}

/** Subscribes to a query or infinite query observer and returns a reactive result object. */
export function useBaseQuery<TResult>(
  options: Accessor<QueryObserverOptions<any, any, any, any, any, any>> | QueryObserverOptions<any, any, any, any, any, any>,
  Observer: typeof QueryObserver | typeof InfiniteQueryObserver,
  queryClient?: QueryClient | Accessor<QueryClient | undefined>,
): TResult {
  const client = resolveQueryClient(queryClient);
  const isRestoring = useIsRestoring();
  const errorReset = useQueryErrorResetBoundary();
  const readOptions = typeof options === "function" ? options : () => options;

  const defaulted = () => {
    const resolved = client.defaultQueryOptions(readOptions());
    resolved._optimisticResults = isRestoring() ? "isRestoring" : "optimistic";
    return resolved;
  };

  const initial = untracked(defaulted);
  assertNoSuspense(initial);

  const observer = new (Observer as typeof QueryObserver)(client, initial) as QueryObserver<any, any, any, any, any>;
  const current = signal<QueryObserverResult<any, any>>(observer.getOptimisticResult(initial));

  let unsubscribe: (() => void) | undefined;
  const subscribeUnlessRestoring = () => {
    if (unsubscribe || untracked(isRestoring)) return;
    unsubscribe = observer.subscribe((next) => current.set(next));
  };
  subscribeUnlessRestoring();
  cleanup(() => {
    unsubscribe?.();
    unsubscribe = undefined;
  });

  effect(() => {
    const next = defaulted();
    assertNoSuspense(next);
    untracked(() => {
      observer.setOptions(next);
      current.set(observer.getOptimisticResult(next));
      subscribeUnlessRestoring();
    });
  });

  effect(() => {
    const result = current();
    if (errorReset.isReset()) return;
    if (result.isError && !result.isFetching && shouldThrowError(observer.options.throwOnError, [result.error as DefaultError, observer.getCurrentQuery()])) {
      throw result.error;
    }
  });
  effect(() => errorReset.clearReset());

  return reactiveResult(current) as TResult;
}
