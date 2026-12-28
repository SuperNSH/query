import { Text } from "nsh";
import { createQuery, queryOptions, useQueryClient } from "nsh-query";

export const todoListOptions = (filter: "all" | "open") =>
  queryOptions({
    queryKey: ["todos", { filter }] as const,
    queryFn: async ({ signal }) => {
      const res = await fetch(`https://api.example.com/todos?filter=${filter}`, { signal });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      return res.json() as Promise<string[]>;
    },
    staleTime: 30_000,
  });

export function OpenTodoCount() {
  const client = useQueryClient();
  const todos = createQuery(() => todoListOptions("open"));

  return (
    <Text role="button" onPress={() => client.invalidateQueries({ queryKey: ["todos"] })}>
      {todos.isPending
        ? "Loading..."
        : todos.isError
          ? `Error: ${todos.error.message}`
          : `${todos.data.length} open`}
    </Text>
  );
}
