import { createAsyncStoragePersister } from "./vendor/query-async-storage-persister/index.js";
import {
  type PersistQueryClientOptions,
  persistQueryClientRestore,
  persistQueryClientSubscribe,
} from "./vendor/query-persist-client-core/index.js";
import type { QueryClient } from "./vendor/query-core/index.js";
import { type JSX, Storage, cleanup, signal } from "nsh";
import { IsRestoringProvider } from "./isRestoring";
import { QueryClientProvider } from "./QueryClientProvider";

/** Options for `createStoragePersister`, omitting the NSH `Storage` binding. */
export type StoragePersisterOptions = Omit<Parameters<typeof createAsyncStoragePersister>[0], "storage">;

/** Creates an async storage persister backed by NSH `Storage`. */
export function createStoragePersister(options: StoragePersisterOptions = {}) {
  return createAsyncStoragePersister({ key: "nsh-query-client", ...options, storage: Storage });
}

/** Props for `PersistQueryClientProvider`. */
export interface PersistQueryClientProviderProps {
  client: QueryClient;
  persistOptions: Omit<PersistQueryClientOptions, "queryClient">;
  onSuccess?: () => unknown;
  onError?: (error: unknown) => unknown;
  children?: JSX.Element;
}

/** Provides a `QueryClient` while restoring from and subscribing to a persister. */
export function PersistQueryClientProvider(props: PersistQueryClientProviderProps): JSX.Element {
  const restoring = signal(true);
  const options = { ...props.persistOptions, queryClient: props.client };
  let stopped = false;
  let unsubscribe: (() => void) | undefined;

  persistQueryClientRestore(options)
    .then(() => props.onSuccess?.())
    .catch((error) => props.onError?.(error))
    .finally(() => {
      restoring.set(false);
      if (!stopped) unsubscribe = persistQueryClientSubscribe(options);
    });

  cleanup(() => {
    stopped = true;
    unsubscribe?.();
  });

  return QueryClientProvider({
    client: props.client,
    get children() {
      return IsRestoringProvider({
        value: restoring,
        get children() {
          return props.children;
        },
      });
    },
  });
}
