import { Text } from "nsh";
import { createMutation, createQuery, useQueryClient } from "nsh-query";
import { fetchTodos, sendToggle, type Todo } from "./todo_api";

export function ToggleTodo(props: { id: string }) {
  const client = useQueryClient();
  const todos = createQuery<Todo[]>(() => ({
    queryKey: ["todos"],
    queryFn: ({ signal }) => fetchTodos(signal),
  }));

  const toggle = createMutation<void, Error, string, { previous?: Todo[] }>(() => ({
    mutationFn: sendToggle,
    onMutate: async (id) => {
      await client.cancelQueries({ queryKey: ["todos"] });
      const previous = client.getQueryData<Todo[]>(["todos"]);
      client.setQueryData<Todo[]>(["todos"], (old) =>
        old?.map((todo) => (todo.id === id ? { ...todo, done: !todo.done } : todo)),
      );
      return { previous };
    },
    onError: (_error, _id, onMutateResult) => {
      if (onMutateResult?.previous) client.setQueryData(["todos"], onMutateResult.previous);
    },
    onSettled: () => client.invalidateQueries({ queryKey: ["todos"] }),
  }));

  const label = () => {
    const todo = todos.data?.find((item) => item.id === props.id);
    return todo ? (todo.done ? "Done" : "Open") : "Loading...";
  };
  return (
    <Text role="button" onPress={() => toggle.mutate(props.id)}>
      {label()}
    </Text>
  );
}
