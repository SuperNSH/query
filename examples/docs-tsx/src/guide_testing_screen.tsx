import { mount, signal, Text, View } from "nsh";
import { createQuery, QueryClient, QueryClientProvider } from "nsh-query";

const client = new QueryClient();

function Todos() {
  const todos = createQuery<string[]>(() => ({
    queryKey: ["todos"],
    queryFn: ({ signal }) =>
      fetch("https://api.example.com/todos", { signal }).then((r) => r.json() as Promise<string[]>),
    staleTime: 30_000,
  }));

  return <Text>{todos.data?.join(", ") ?? "Loading..."}</Text>;
}

function TestingScreen() {
  const shown = signal(true);

  return (
    <View class="gap-2 p-4">
      <Text role="button" onPress={() => shown.set(!shown())}>
        {shown() ? "Hide" : "Show"}
      </Text>
      {shown() ? <Todos /> : null}
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <TestingScreen />
  </QueryClientProvider>
));
