import { createAsyncStoragePersister } from "./vendor/query-async-storage-persister/index.js";
import {
  type Persister,
  type PersistQueryClientOptions,
  persistQueryClientRestore,
  persistQueryClientSubscribe,
} from "./vendor/query-persist-client-core/index.js";
import type { QueryClient } from "./vendor/query-core/index.js";
import { type JSX, Storage, cleanup, signal } from "nsh";
import { IsRestoringProvider } from "./isRestoring";
import { QueryClientProvider } from "./QueryClientProvider";

/** Options for `createStoragePersister`. All of them are optional. */
export type StoragePersisterOptions = Omit<Parameters<typeof createAsyncStoragePersister>[0], "storage">;

/** Creates a persister that saves the cache in Native Shell `Storage`. Pass it to `PersistQueryClientProvider`. */
export function createStoragePersister(options: StoragePersisterOptions = {}): Persister {
  return createAsyncStoragePersister({ key: "nsh-query-client", ...options, storage: Storage });
}

/** Props for `PersistQueryClientProvider`. */
export interface PersistQueryClientProviderProps {
  /** The client to save and restore. */
  client: QueryClient;
  /** Where to save, how long saved data stays valid, and what to save. */
  persistOptions: Omit<PersistQueryClientOptions, "queryClient">;
  /** Runs after the restore ends without an error, also when there was nothing to restore. */
  onSuccess?: () => unknown;
  /** Runs with the error when the restore fails. The app continues without the saved data. */
  onError?: (error: unknown) => unknown;
  /** Your app. */
  children?: JSX.Element;
}

/** Use it instead of `QueryClientProvider` to keep the cache after an app restart. Queries wait until the saved data is back, then every cache change is saved. */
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
