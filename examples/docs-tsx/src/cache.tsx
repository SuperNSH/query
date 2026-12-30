import type { JSX } from "nsh";
import { createStoragePersister, PersistQueryClientProvider, QueryClient } from "nsh-query";

const ONE_DAY = 1000 * 60 * 60 * 24;

export const client = new QueryClient({
  defaultOptions: { queries: { gcTime: ONE_DAY } },
});

export const persister = createStoragePersister({ key: "app-query-cache" });

export function PersistedRoot(props: { children?: JSX.Element }) {
  return (
    <PersistQueryClientProvider
      client={client}
      persistOptions={{ persister, maxAge: ONE_DAY, buster: "v1" }}
      onSuccess={() => client.resumePausedMutations()}
    >
      {props.children}
    </PersistQueryClientProvider>
  );
}
