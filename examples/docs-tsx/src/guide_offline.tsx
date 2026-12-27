import { effect, mount, network, Text, View } from "nsh";
import {
  createMutation,
  createQuery,
  onlineManager,
  QueryClient,
  QueryClientProvider,
  useQueryClient,
} from "nsh-query";

const client = new QueryClient();

async function loadNotes(signal: AbortSignal): Promise<string[]> {
  const res = await fetch("https://api.example.com/notes", { signal });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.json() as Promise<string[]>;
}

function OfflineBanner() {
  effect(() => onlineManager.setOnline(network().online));
  const queryClient = useQueryClient();
  const notes = createQuery<string[], Error>(() => ({
    queryKey: ["notes"],
    queryFn: ({ signal }) => loadNotes(signal),
  }));
  const add = createMutation<void, Error, string>(() => ({
    mutationFn: async (body) => {
      const res = await fetch("https://api.example.com/notes", { method: "POST", body });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
    },
    onSettled: () => void queryClient.invalidateQueries({ queryKey: ["notes"] }),
  }));

  return (
    <View class="gap-2 p-4">
      <Text>{network().online ? "Online" : "Offline"}</Text>
      <Text>{`${notes.data?.length ?? 0} notes`}</Text>
      <Text>{add.isPaused ? "Will be sent when back online" : notes.isPaused ? "Waiting for network" : ""}</Text>
      <Text role="button" onPress={() => add.mutate("New note")}>
        Add note
      </Text>
      <Text role="button" onPress={() => void notes.refetch()}>
        Refresh
      </Text>
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <OfflineBanner />
  </QueryClientProvider>
));
