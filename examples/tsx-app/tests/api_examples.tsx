import { type JSX, Text, View } from "nsh";
import {
  type InfiniteData,
  MutationCache,
  NshQueryError,
  PersistQueryClientProvider,
  QueryCache,
  QueryClient,
  QueryClientProvider,
  createStoragePersister,
  errorCodes,
  queryOptions,
  useInfiniteQuery,
  useMutation,
  useQueries,
  useQuery,
  useQueryClient,
} from "nsh-query";

interface Todo {
  id: number;
  title: string;
}

interface TodoPage {
  items: Todo[];
  next: number | null;
}

async function getJson<T>(path: string): Promise<T> {
  const response = await fetch(`https://api.example.com${path}`);
  if (!response.ok) throw new Error(`HTTP ${response.status}`);
  return (await response.json()) as T;
}

const fetchTodos = (): Promise<Todo[]> => getJson<Todo[]>("/todos");
const fetchTodo = (id: number): Promise<Todo> => getJson<Todo>(`/todos/${id}`);
const fetchPage = (page: number): Promise<TodoPage> => getJson<TodoPage>(`/todos?page=${page}`);

async function saveTodo(title: string): Promise<Todo> {
  const response = await fetch("https://api.example.com/todos", { method: "POST", body: JSON.stringify({ title }) });
  if (!response.ok) throw new Error(`HTTP ${response.status}`);
  return (await response.json()) as Todo;
}

// #region use-query
export function Todos() {
  const todos = useQuery<Todo[]>({ queryKey: ["todos"], queryFn: fetchTodos });
  return <Text>{todos.isPending ? "Loading..." : `${todos.data?.length ?? 0} todos`}</Text>;
}
// #endregion use-query

// #region use-queries
export function TwoTodos() {
  const todos = useQueries(() => ({
    queries: [1, 2].map((id) => ({ queryKey: ["todo", id], queryFn: () => fetchTodo(id) })),
  }));
  return <Text>{todos.some((todo) => todo.isPending) ? "Loading..." : "Ready"}</Text>;
}
// #endregion use-queries

// #region query-options
export const todosOptions = queryOptions<Todo[]>({
  queryKey: ["todos"],
  queryFn: fetchTodos,
  staleTime: 60_000,
});
// #endregion query-options

// #region use-infinite-query
export function Feed() {
  const feed = useInfiniteQuery<TodoPage, Error, InfiniteData<TodoPage, number>, readonly string[], number>({
    queryKey: ["feed"],
    queryFn: ({ pageParam }) => fetchPage(pageParam),
    initialPageParam: 1,
    getNextPageParam: (lastPage) => lastPage.next,
  });
  return (
    <Text
      role="button"
      onPress={() => {
        if (feed.hasNextPage && !feed.isFetchingNextPage) void feed.fetchNextPage();
      }}
    >
      {feed.hasNextPage ? "Load more" : "End"}
    </Text>
  );
}
// #endregion use-infinite-query

// #region use-mutation
export function AddTodo() {
  const client = useQueryClient();
  const add = useMutation<Todo, Error, string>({
    mutationFn: (title) => saveTodo(title),
    onSuccess: () => client.invalidateQueries({ queryKey: ["todos"] }),
  });
  return (
    <Text role="button" onPress={() => add.mutate("Buy milk")}>
      {add.isPending ? "Saving..." : "Add"}
    </Text>
  );
}
// #endregion use-mutation

// #region query-client-provider
const client = new QueryClient({ defaultOptions: { queries: { staleTime: 30_000 } } });

export function App() {
  return (
    <QueryClientProvider client={client}>
      <Todos />
    </QueryClientProvider>
  );
}
// #endregion query-client-provider

// #region query-client
export async function renameTodo(client: QueryClient, id: number, title: string): Promise<void> {
  client.setQueryData<Todo[]>(["todos"], (todos) =>
    todos?.map((todo) => (todo.id === id ? { ...todo, title } : todo)),
  );
  await client.invalidateQueries({ queryKey: ["todos"] });
}
// #endregion query-client

// #region cache-callbacks
export function createClient(showMessage: (text: string) => void): QueryClient {
  return new QueryClient({
    queryCache: new QueryCache({ onError: (error) => showMessage(error.message) }),
    mutationCache: new MutationCache({ onError: (error) => showMessage(error.message) }),
  });
}
// #endregion cache-callbacks

// #region persist
const persister = createStoragePersister({ key: "app-cache" });

export function PersistedApp(props: { children?: JSX.Element }) {
  return (
    <PersistQueryClientProvider client={client} persistOptions={{ persister, buster: "v1" }}>
      <View>{props.children}</View>
    </PersistQueryClientProvider>
  );
}
// #endregion persist

// #region error-codes
export function explain(error: unknown): string {
  if (error instanceof NshQueryError && error.code === errorCodes.noClient) {
    return "Wrap your app in QueryClientProvider.";
  }
  return String(error);
}
// #endregion error-codes
