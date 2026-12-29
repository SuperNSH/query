import {
  type DefaultError,
  MutationObserver,
  type QueryClient,
  noop,
  shouldThrowError,
  type MutateFunctionRest,
  type MutationObserverResult,
} from "./vendor/query-core/index.js";
import { type Accessor, cleanup, effect, signal, untracked } from "nsh";
import { reactiveResult } from "./result";
import { resolveQueryClient } from "./QueryClientProvider";
import type { UseMutateFunction, UseMutationOptions, UseMutationResult } from "./types";

/**
 * Sends a change to your server, such as a save or a delete, and tracks its state.
 *
 * `mutate` returns nothing and never throws. `mutateAsync` returns a promise that rejects with the error from `mutationFn`.
 *
 * @throws `NshQueryError` with code `ERR_NSH_QUERY_NO_CLIENT` when you pass no client and there is no `QueryClientProvider` above.
 * @throws The error from `mutationFn`, when `throwOnError` is `true` or returns `true`. Your nearest `ErrorBoundary` receives it.
 */
export function useMutation<TData = unknown, TError = DefaultError, TVariables = void, TOnMutateResult = unknown>(
  options: Accessor<UseMutationOptions<TData, TError, TVariables, TOnMutateResult>> | UseMutationOptions<TData, TError, TVariables, TOnMutateResult>,
  queryClient?: QueryClient | Accessor<QueryClient | undefined>,
): UseMutationResult<TData, TError, TVariables, TOnMutateResult> {
  const client = resolveQueryClient(queryClient);
  const readOptions = typeof options === "function" ? options : () => options;

  const observer = new MutationObserver<TData, TError, TVariables, TOnMutateResult>(client, untracked(readOptions));
  const current = signal<MutationObserverResult<TData, TError, TVariables, TOnMutateResult>>(observer.getCurrentResult());

  const unsubscribe = observer.subscribe((next) => current.set(next));
  cleanup(unsubscribe);

  effect(() => {
    const next = readOptions();
    untracked(() => observer.setOptions(next));
  });

  effect(() => {
    const result = current();
    if (result.isError && shouldThrowError(observer.options.throwOnError, [result.error as TError])) {
      throw result.error;
    }
  });

  const mutate: UseMutateFunction<TData, TError, TVariables, TOnMutateResult> = (...args) => {
    observer.mutate(args[0] as TVariables, args[1]).catch(noop);
  };
  const mutateAsync = (...args: MutateFunctionRest<TData, TError, TVariables, TOnMutateResult>) =>
    observer.mutate(args[0] as TVariables, args[1]);

  return reactiveResult(current as Accessor<object>, { mutate, mutateAsync }) as UseMutationResult<TData, TError, TVariables, TOnMutateResult>;
}

/** The same function as `useMutation`, under the name the guides use. */
export const createMutation = useMutation;
