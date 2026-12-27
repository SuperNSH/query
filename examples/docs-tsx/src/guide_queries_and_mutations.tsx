import { mount, Text, View } from "nsh";
import {
  createMutation,
  createQuery,
  QueryClient,
  QueryClientProvider,
  useQueryClient,
} from "nsh-query";

const client = new QueryClient();

function AddTodoButton() {
  const queryClient = useQueryClient();

  const addTodo = createMutation<unknown, Error, string>(() => ({
    mutationFn: (title: string) =>
      fetch("https://api.example.com/todos", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ title }),
      }).then((r) => r.json()),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: ["todos"] });
    },
  }));

  return (
    <Text role="button" onPress={() => addTodo.mutate("Ship docs")}>
      {addTodo.isPending ? "Saving..." : "Add todo"}
    </Text>
  );
}

function TodoScreen() {
  const todos = createQuery<string[]>(() => ({
    queryKey: ["todos"],
    queryFn: ({ signal }) =>
      fetch("https://api.example.com/todos", { signal }).then((r) => r.json() as Promise<string[]>),
  }));

  return (
    <View class="gap-2 p-4">
      <AddTodoButton />
      {todos.data?.map((title) => (
        <Text>{title}</Text>
      ))}
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <TodoScreen />
  </QueryClientProvider>
));
