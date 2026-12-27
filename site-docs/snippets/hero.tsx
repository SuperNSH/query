import { Text, View } from "nsh";
import { QueryClient, QueryClientProvider, createQuery } from "nsh-query";

const client = new QueryClient();

function Todos() {
  const todos = createQuery<string[]>(() => ({
    queryKey: ["todos"],
    queryFn: async () => ["Ship multi-repo docs"],
    staleTime: 30_000,
  }));

  return (
    <View>
      <Text>{`${todos.data?.length ?? 0} todos`}</Text>
    </View>
  );
}

export function TodosScreen() {
  return (
    <QueryClientProvider client={client}>
      <Todos />
    </QueryClientProvider>
  );
}
