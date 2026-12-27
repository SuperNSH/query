---
title: Basic Todo List
summary: End-to-end cached list and mutation screen in Native Shell TSX.
---

## Complete Screen Example

This example combines `createQuery`, `createMutation`, and `useQueryClient` in a single Native Shell screen. An NSH component runs once, so the loading and error states are read inside JSX.

```tsx
import { mount, Text, View } from "nsh";
import { Button } from "nsh/base";
import {
  createMutation,
  createQuery,
  QueryClient,
  QueryClientProvider,
  useQueryClient,
} from "nsh-query";

interface Todo {
  id: string;
  title: string;
}

const queryClient = new QueryClient();

function TodoList() {
  const client = useQueryClient();

  const todos = createQuery<Todo[]>(() => ({
    queryKey: ["todos"],
    queryFn: ({ signal }) =>
      fetch("https://api.example.com/todos", { signal }).then((r) => r.json()),
    staleTime: 30_000,
  }));

  const createTodo = createMutation({
    mutationFn: (title: string) =>
      fetch("https://api.example.com/todos", {
        method: "POST",
        body: JSON.stringify({ title }),
      }),
    onSuccess: () => client.invalidateQueries({ queryKey: ["todos"] }),
  });

  return (
    <View>
      <Button onPress={() => createTodo.mutate("New item")}>Add Todo</Button>
      <Text>
        {todos.isPending ? "Loading todos..." : todos.isError ? "Could not reach the server." : ""}
      </Text>
      {todos.data?.map((todo) => (
        <Text>{todo.title}</Text>
      ))}
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={queryClient}>
    <TodoList />
  </QueryClientProvider>
));
```
