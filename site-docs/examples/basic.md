---
title: Basic Todo List
summary: End-to-end cached list and mutation screen in Native Shell TSX.
---

## Complete Screen Example

This example combines `createQuery`, `createMutation`, and `useQueryClient` in a single Native Shell screen.

```tsx
import { Button, Text, View } from "nsh";
import { createMutation, createQuery, useQueryClient } from "nsh-query";

interface Todo {
  id: string;
  title: string;
}

export function TodoList() {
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

  if (todos.isPending) return <Text>Loading todos...</Text>;
  if (todos.isError) return <Text>Could not reach the server.</Text>;

  return (
    <View>
      <Button onPress={() => createTodo.mutate("New item")}>Add Todo</Button>
      {todos.data.map((todo) => (
        <Text>{todo.title}</Text>
      ))}
    </View>
  );
}
```
