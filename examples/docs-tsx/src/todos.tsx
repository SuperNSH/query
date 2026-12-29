import { Text, View } from "nsh";
import { createQuery } from "nsh-query";

export function TodoList() {
  const todos = createQuery<string[]>(() => ({
    queryKey: ["todos"],
    queryFn: async () => ["Ship docs", "Verify samples"],
    staleTime: 30_000,
  }));

  return (
    <View class="gap-2 p-4">
      <Text>{todos.isPending ? "Loading..." : todos.isError ? todos.error.message : ""}</Text>
      {todos.data?.map((title) => (
        <Text>{title}</Text>
      ))}
    </View>
  );
}
