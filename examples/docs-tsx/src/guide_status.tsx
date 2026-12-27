import { effect, mount, network, Text, View } from "nsh";
import { createQuery, onlineManager, QueryClient, QueryClientProvider } from "nsh-query";

const client = new QueryClient();

function StatusScreen() {
  effect(() => onlineManager.setOnline(network().online));
  const items = createQuery<string[], Error>(() => ({
    queryKey: ["items"],
    queryFn: async ({ signal }) => {
      const res = await fetch("https://api.example.com/items", { signal });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      return res.json() as Promise<string[]>;
    },
    retry: 1,
  }));

  return (
    <View class="gap-2 p-4">
      <Text>
        {items.isPending
          ? items.isPaused
            ? "Waiting for network..."
            : "Loading..."
          : items.isError
            ? `Error: ${items.error.message}`
            : items.data.length === 0
              ? "No items yet."
              : `${items.data.length} items`}
      </Text>
      <Text>{items.isRefetching ? "Refreshing..." : ""}</Text>
      <Text role="button" onPress={() => void items.refetch()}>
        Refresh
      </Text>
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <StatusScreen />
  </QueryClientProvider>
));
