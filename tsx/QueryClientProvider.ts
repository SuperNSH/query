import type { QueryClient } from "./vendor/query-core/index.js";
import { type Accessor, cleanup, context, type JSX } from "nsh";
import { NshQueryError, errorCodes } from "./errors";
import { followLifecycle, releaseLifecycle } from "./focus";

const QueryClientContext = context<Accessor<QueryClient> | undefined>(undefined);

/** Resolves a `QueryClient` from an explicit argument or context, throwing if absent. */
export function resolveQueryClient(queryClient?: QueryClient | Accessor<QueryClient | undefined>): QueryClient {
  const given = typeof queryClient === "function" ? queryClient() : queryClient;
  if (given) return given;
  const provided = QueryClientContext();
  if (!provided) {
    throw new NshQueryError(errorCodes.noClient, "No QueryClient set, use QueryClientProvider to set one");
  }
  return provided();
}

/**
 * Returns the `QueryClient` you pass in, or the one from the nearest `QueryClientProvider`.
 *
 * @throws `NshQueryError` with code `ERR_NSH_QUERY_NO_CLIENT` when you pass no client and there is no `QueryClientProvider` above.
 */
export function useQueryClient(queryClient?: QueryClient | Accessor<QueryClient | undefined>): QueryClient {
  return resolveQueryClient(queryClient);
}

/** Props for `QueryClientProvider`. */
export interface QueryClientProviderProps {
  /** The client that every hook below uses. */
  client: QueryClient;
  /** Your app. */
  children?: JSX.Element;
}

/** Gives one `QueryClient` to every hook below it. It also refetches stale queries when the app returns from the background. */
export function QueryClientProvider(props: QueryClientProviderProps): JSX.Element {
  props.client.mount();
  followLifecycle();
  cleanup(() => {
    releaseLifecycle();
    props.client.unmount();
  });
  return QueryClientContext.Provider({
    value: () => props.client,
    get children() {
      return props.children;
    },
  });
}
