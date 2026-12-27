import { Text } from "nsh";
import { createMutation, useQueryClient } from "nsh-query";

export function AddTodoButton() {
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
