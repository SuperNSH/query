import {
  type DefaultError,
  type QueryClient,
  type QueryObserverOptions,
  type QueryObserverResult,
  QueriesObserver,
  shouldThrowError,
} from "./vendor/query-core/index.js";
import { type Accessor, batch, cleanup, computed, effect, signal, untracked } from "nsh";
import { NshQueryError, errorCodes } from "./errors";
import { useIsRestoring } from "./isRestoring";
import { useQueryErrorResetBoundary } from "./QueryErrorResetBoundary";
import { resolveQueryClient } from "./QueryClientProvider";
import { assertNoSuspense } from "./useBaseQuery";

type AnyOptions = QueryObserverOptions<any, any, any, any, any, any>;

/** The result type for one query in `useQueries`. */
export type QueryResultFor<O> = O extends QueryObserverOptions<infer TFnData, infer TError, infer TData, any, any, any>
  ? QueryObserverResult<TData, TError>
  : QueryObserverResult<unknown, DefaultError>;

/** The list of result types for all queries in `useQueries`, in the same order. */
export type QueriesResults<T extends readonly unknown[]> = { [K in keyof T]: QueryResultFor<T[K]> };

/** Options for `useQueries`. */
export interface UseQueriesOptions<T extends readonly unknown[], TCombinedResult = QueriesResults<T>> {
  /** The queries to run. Each one takes the same options as `useQuery`. */
  queries: readonly [...T];
  /** Turns all results into one object or array, such as a total. Without it, you get the list of results. */
  combine?: (results: QueriesResults<T>) => TCombinedResult;
}

/**
 * Runs a list of queries at the same time and returns their results in the same order.
 *
 * @throws `NshQueryError` with code `ERR_NSH_QUERY_NO_CLIENT` when you pass no client and there is no `QueryClientProvider` above.
 * @throws `NshQueryError` with code `ERR_NSH_QUERY_NO_SUSPENSE` when a query has `suspense: true`.
 * @throws `NshQueryError` with code `ERR_NSH_QUERY_COMBINE_VALUE` when `combine` returns `null` or a single value, such as a number.
 * @throws The error of a failed query that has `throwOnError` set. Your nearest `ErrorBoundary` receives it.
 */
export function useQueries<T extends AnyOptions[], TCombinedResult = QueriesResults<T>>(
  options: Accessor<UseQueriesOptions<T, TCombinedResult>> | UseQueriesOptions<T, TCombinedResult>,
  queryClient?: QueryClient | Accessor<QueryClient | undefined>,
): TCombinedResult {
  const client = resolveQueryClient(queryClient);
  const isRestoring = useIsRestoring();
  const errorReset = useQueryErrorResetBoundary();
  const readOptions = typeof options === "function" ? options : () => options;
  const readCombine = () => readOptions().combine as ((results: unknown) => unknown) | undefined;

  const defaulted = () =>
    ([...readOptions().queries] as AnyOptions[]).map((query) => {
      const resolved = client.defaultQueryOptions(query);
      assertNoSuspense(resolved);
      resolved._optimisticResults = isRestoring() ? "isRestoring" : "optimistic";
      return resolved;
    });

  const initialQueries = untracked(defaulted);
  const initialCombine = untracked(readCombine);
  const observer = new QueriesObserver<unknown>(client, initialQueries, { combine: initialCombine });
  const [initialRaw, initialCombineResult] = observer.getOptimisticResult(initialQueries, initialCombine as never);
  const rawResults = signal<QueryObserverResult[]>(initialRaw);
  const combinedNow = (raw?: QueryObserverResult[]) =>
    observer.getOptimisticResult(untracked(defaulted), untracked(readCombine) as never)[1](raw) as unknown;
  const current = signal<unknown>(initialCombineResult(initialRaw));

  let unsubscribe: (() => void) | undefined;
  const subscribeUnlessRestoring = () => {
    if (unsubscribe || untracked(isRestoring)) return;
    unsubscribe = observer.subscribe((raw) => {
      const list = raw as QueryObserverResult[];
      batch(() => {
        rawResults.set(list);
        current.set(combinedNow(list));
      });
    });
  };
  subscribeUnlessRestoring();
  cleanup(() => {
    unsubscribe?.();
    unsubscribe = undefined;
  });

  effect(() => {
    const queries = defaulted();
    const combine = readCombine();
    untracked(() => {
      observer.setQueries(queries, { combine: combine as never });
      const [raw, combineResult] = observer.getOptimisticResult(queries, combine as never);
      batch(() => {
        rawResults.set(raw);
        current.set(combineResult(raw));
      });
      subscribeUnlessRestoring();
    });
  });

  effect(() => {
    const results = rawResults();
    if (errorReset.isReset()) return;
    const queries = observer.getQueries();
    const observers = observer.getObservers();
    for (let index = 0; index < results.length; index++) {
      const result = results[index];
      const query = queries[index];
      const queryObserver = observers[index];
      if (
        result?.isError &&
        !result.isFetching &&
        query &&
        queryObserver &&
        shouldThrowError(queryObserver.options.throwOnError, [result.error as Error, query])
      ) {
        throw result.error;
      }
    }
  });
  effect(() => errorReset.clearReset());

  if (initialCombine) {
    const combined = () => combinedObject(current());
    untracked(combined);
    return valueView(combined) as TCombinedResult;
  }

  const results = (): QueryObserverResult[] => current() as QueryObserverResult[];
  const count = computed(() => results().length);
  let built = -1;
  const views = signal(untracked(() => buildViews(results, count())));
  built = untracked(count);
  effect(() => {
    const length = count();
    untracked(() => {
      if (length === built) return;
      built = length;
      batch(() => views.set(buildViews(results, length)));
    });
  });
  return listView(views) as TCombinedResult;
}

function buildViews(results: () => QueryObserverResult[], length: number): Array<Record<string, unknown>> {
  const views: Array<Record<string, unknown>> = [];
  for (let index = 0; index < length; index++) {
    const view: Record<string, unknown> = {};
    for (const key of Object.keys(untracked(() => results()[index]!))) {
      const field = computed(() => results()[index]?.[key as keyof QueryObserverResult]);
      Object.defineProperty(view, key, { enumerable: true, get: () => field() });
    }
    views.push(view);
  }
  return views;
}

function listView(views: Accessor<Array<Record<string, unknown>>>): unknown[] {
  const isIndex = (key: PropertyKey): key is string => typeof key === "string" && /^\d+$/.test(key);
  return new Proxy([] as unknown[], {
    get(target, key) {
      if (key === "length") return views().length;
      if (isIndex(key)) return views()[Number(key)];
      return Reflect.get(target, key);
    },
    has(target, key) {
      if (isIndex(key)) return Number(key) < views().length;
      return Reflect.has(target, key);
    },
  });
}

function combinedObject(value: unknown): object {
  if (typeof value !== "object" || value === null) {
    throw new NshQueryError(
      errorCodes.combineValue,
      "nsh-query: useQueries combine must return an object or an array. Wrap a single value, for example { total }.",
    );
  }
  return value;
}

function valueView(source: () => object): object {
  return new Proxy({} as object, {
    get: (_target, key) => Reflect.get(source(), key),
    has: (_target, key) => Reflect.has(source(), key),
    ownKeys: () => Reflect.ownKeys(source()),
    getOwnPropertyDescriptor: (_target, key) => {
      const descriptor = Reflect.getOwnPropertyDescriptor(source(), key);
      return descriptor ? { ...descriptor, configurable: true } : undefined;
    },
  });
}

/** The same function as `useQueries`, under the name the guides use. */
export const createQueries = useQueries;
