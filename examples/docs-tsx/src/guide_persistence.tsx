import { type JSX, mount, Text, View } from "nsh";
import {
  createQuery,
  createStoragePersister,
  PersistQueryClientProvider,
  QueryClient,
} from "nsh-query";

const client = new QueryClient({
  defaultOptions: {
    queries: {
      gcTime: 1000 * 60 * 60 * 24,
    },
  },
});

const persister = createStoragePersister({
  key: "app-query-cache",
  throttleTime: 1000,
});

function PersistedRoot(props: { children?: JSX.Element }) {
  return (
    <PersistQueryClientProvider
      client={client}
      persistOptions={{
        persister,
        maxAge: 1000 * 60 * 60 * 24,
        buster: "v1",
      }}
    >
      {props.children}
    </PersistQueryClientProvider>
  );
}

function CachedTodos() {
  const todos = createQuery<string[]>(() => ({
    queryKey: ["todos"],
    queryFn: ({ signal }) =>
      fetch("https://api.example.com/todos", { signal }).then((r) => r.json() as Promise<string[]>),
    staleTime: 60_000,
  }));

  return (
    <View class="gap-2 p-4">
      {todos.data?.map((title) => (
        <Text>{title}</Text>
      ))}
    </View>
  );
}

mount(() => (
  <PersistedRoot>
    <CachedTodos />
  </PersistedRoot>
));
