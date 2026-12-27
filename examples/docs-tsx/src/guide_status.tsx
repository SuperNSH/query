import { Text, View } from "nsh";
import { createQuery } from "nsh-query";

export function StatusScreen() {
  const items = createQuery<string[], Error>(() => ({
    queryKey: ["items"],
    queryFn: ({ signal }) =>
      fetch("https://api.example.com/items", { signal }).then((r) => r.json() as Promise<string[]>),
  }));

  return (
    <View class="gap-2">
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
    </View>
  );
}
