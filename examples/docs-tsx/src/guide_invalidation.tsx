import { mount, Text, View } from "nsh";
import {
  createMutation,
  createQuery,
  QueryClient,
  QueryClientProvider,
  useQueryClient,
} from "nsh-query";

const client = new QueryClient();

interface Todo {
  id: string;
  title: string;
}

function AddAndPatchTodo() {
  const client = useQueryClient();

  const add = createMutation<Todo, Error, string>(() => ({
    mutationFn: (title) =>
      fetch("https://api.example.com/todos", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ title }),
      }).then((r) => r.json() as Promise<Todo>),
    onSuccess: (created) => {
      client.setQueryData<Todo[]>(["todos"], (old) => (old ? [created, ...old] : [created]));
      void client.invalidateQueries({ queryKey: ["todos"], refetchType: "active" });
    },
  }));

  return (
    <Text role="button" onPress={() => add.mutate("Write docs")}>
      Add
    </Text>
  );
}

function TodoScreen() {
  const todos = createQuery<Todo[]>(() => ({
    queryKey: ["todos"],
    queryFn: ({ signal }) =>
      fetch("https://api.example.com/todos", { signal }).then((r) => r.json() as Promise<Todo[]>),
  }));

  return (
    <View class="gap-2 p-4">
      <AddAndPatchTodo />
      {todos.data?.map((todo) => (
        <Text>{todo.title}</Text>
      ))}
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <TodoScreen />
  </QueryClientProvider>
));
