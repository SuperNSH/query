import { Text, View } from "nsh";
import { createQuery } from "nsh-query";

export function TodosScreen() {
  const todos = createQuery<string[]>(() => ({
    queryKey: ["todos"],
    queryFn: ({ signal }) =>
      fetch("/api/todos", { signal }).then((r) => r.json()),
    staleTime: 30_000,
  }));

  return (
    <View>
      <Text>{`${todos.data?.length ?? 0} todos`}</Text>
    </View>
  );
}
