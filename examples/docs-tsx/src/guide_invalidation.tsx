import { Text } from "nsh";
import { createMutation, useQueryClient } from "nsh-query";
import { sendNew, type Todo } from "./todo_api";

export function AddAndPatchTodo() {
  const client = useQueryClient();

  const add = createMutation<Todo, Error, string>(() => ({
    mutationFn: sendNew,
    onSuccess: (created) => {
      client.setQueryData<Todo[]>(["todos"], (old) => old && [created, ...old]);
      void client.invalidateQueries({ queryKey: ["todos"], refetchType: "active" });
    },
  }));

  return (
    <Text role="button" onPress={() => add.mutate("Write docs")}>
      Add
    </Text>
  );
}
