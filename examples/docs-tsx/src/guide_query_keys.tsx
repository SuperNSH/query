import { mount, Text } from "nsh";
import {
  createQuery,
  QueryClient,
  QueryClientProvider,
  queryOptions,
  useQueryClient,
} from "nsh-query";

const client = new QueryClient();

export const todoListOptions = (filter: "all" | "open") =>
  queryOptions({
    queryKey: ["todos", { filter }] as const,
    queryFn: ({ signal }) =>
      fetch(`https://api.example.com/todos?filter=${filter}`, { signal }).then((r) =>
        r.json() as Promise<string[]>,
      ),
    staleTime: 30_000,
  });

function OpenTodoCount() {
  const client = useQueryClient();
  const todos = createQuery(() => todoListOptions("open"));

  return (
    <Text role="button" onPress={() => client.invalidateQueries({ queryKey: ["todos"] })}>
      {`${todos.data?.length ?? 0} open`}
    </Text>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <OpenTodoCount />
  </QueryClientProvider>
));
