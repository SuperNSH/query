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

/** Creates a mutation observer and returns reactive status fields with `mutate` and `mutateAsync`. */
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

/** Alias for `useMutation`. */
export const createMutation = useMutation;
