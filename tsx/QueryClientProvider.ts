import type { QueryClient } from "./vendor/query-core/index.js";
import { type Accessor, cleanup, context, type JSX } from "nsh";
import { NshQueryError, errorCodes } from "./errors";
import { followLifecycle, releaseLifecycle } from "./focus";

const QueryClientContext = context<Accessor<QueryClient> | undefined>(undefined);

export function resolveQueryClient(queryClient?: QueryClient | Accessor<QueryClient | undefined>): QueryClient {
  const given = typeof queryClient === "function" ? queryClient() : queryClient;
  if (given) return given;
  const provided = QueryClientContext();
  if (!provided) {
    throw new NshQueryError(errorCodes.noClient, "No QueryClient set, use QueryClientProvider to set one");
  }
  return provided();
}

export function useQueryClient(queryClient?: QueryClient | Accessor<QueryClient | undefined>): QueryClient {
  return resolveQueryClient(queryClient);
}

export interface QueryClientProviderProps {
  client: QueryClient;
  children?: JSX.Element;
}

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
