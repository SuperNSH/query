import { effect, network, Text, View } from "nsh";
import { createQuery, onlineManager, useQueryClient } from "nsh-query";

export function OfflineBanner() {
  effect(() => onlineManager.setOnline(network().online));
  const client = useQueryClient();
  const data = createQuery<string[]>(() => ({
    queryKey: ["notes"],
    queryFn: ({ signal }) =>
      fetch("https://api.example.com/notes", { signal }).then((r) => {
        if (!r.ok) throw new Error(`HTTP ${r.status}`);
        return r.json() as Promise<string[]>;
      }),
    networkMode: "online",
  }));

  return (
    <View class="gap-2">
      <Text>{data.isPaused ? "Paused while offline" : `${data.data?.length ?? 0} notes`}</Text>
      <Text
        role="button"
        onPress={() => {
          onlineManager.setOnline(false);
          void data.refetch();
        }}
      >
        Go offline
      </Text>
      <Text
        role="button"
        onPress={() => {
          onlineManager.setOnline(true);
          void client.resumePausedMutations();
        }}
      >
        Go online
      </Text>
    </View>
  );
}
