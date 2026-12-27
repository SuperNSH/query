import { mount, signal, Text, View } from "nsh";
import { Input } from "nsh/base";
import {
  createMutation,
  createQuery,
  createStoragePersister,
  onlineManager,
  PersistQueryClientProvider,
  QueryClient,
  useIsRestoring,
  useQueryClient,
} from "nsh-query";

interface Note {
  id: string;
  body: string;
}

const API = "https://api.example.com";
const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      gcTime: 1000 * 60 * 60 * 24,
      staleTime: 60_000,
      networkMode: "offlineFirst",
    },
    mutations: {
      networkMode: "online",
      retry: 2,
    },
  },
});

async function addNoteRequest(body: string): Promise<Note> {
  const res = await fetch(`${API}/notes`, {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify({ body }),
  });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.json() as Promise<Note>;
}

queryClient.setMutationDefaults(["notes", "add"], {
  mutationFn: addNoteRequest,
  onSettled: () => void queryClient.invalidateQueries({ queryKey: ["notes"] }),
});

const persister = createStoragePersister({
  key: "notes-cache",
  throttleTime: 500,
});

export function OfflineNotes() {
  const client = useQueryClient();
  const isRestoring = useIsRestoring();
  const offline = signal(false);
  const draft = signal("");

  const notes = createQuery<Note[], Error>(() => ({
    queryKey: ["notes"],
    queryFn: async ({ signal }) => {
      const res = await fetch(`${API}/notes`, { signal });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      return res.json() as Promise<Note[]>;
    },
  }));

  const addNote = createMutation<Note, Error, string, { previous?: Note[] }>(() => ({
    mutationKey: ["notes", "add"],
    mutationFn: addNoteRequest,
    onMutate: async (body) => {
      await client.cancelQueries({ queryKey: ["notes"] });
      const previous = client.getQueryData<Note[]>(["notes"]);
      client.setQueryData<Note[]>(["notes"], (old) => [
        { id: `local-${Date.now()}`, body },
        ...(old ?? []),
      ]);
      draft.set("");
      return { previous };
    },
    onError: (_err, _body, context) => {
      if (context?.previous) client.setQueryData(["notes"], context.previous);
    },
    onSettled: () => void client.invalidateQueries({ queryKey: ["notes"] }),
  }));

  const toggleOnline = () => {
    const nextOffline = !offline();
    offline.set(nextOffline);
    onlineManager.setOnline(!nextOffline);
    if (!nextOffline) void client.resumePausedMutations();
  };

  return (
    <View class="flex-1 gap-3 p-4">
      <View class="flex-row gap-3">
        <Text role="button" testID="toggle-online" onPress={toggleOnline}>
          {offline() ? "Go online" : "Go offline"}
        </Text>
        <Text>{addNote.isPaused ? "Queued offline" : isRestoring() ? "Restoring..." : "Ready"}</Text>
      </View>
      <View class="flex-row gap-2">
        <Input
          testID="note-input"
          accessibilityLabel="New note"
          placeholder="Write a note"
          value={draft()}
          onChange={(event) => draft.set(event.value)}
        />
        <Text
          role="button"
          testID="save-note"
          onPress={() => {
            const body = draft().trim();
            if (body) addNote.mutate(body);
          }}
        >
          Save
        </Text>
      </View>
      {notes.data?.map((note) => (
        <Text>{note.body}</Text>
      ))}
    </View>
  );
}

export function OfflineNotesApp() {
  return (
    <PersistQueryClientProvider
      client={queryClient}
      persistOptions={{
        persister,
        maxAge: 1000 * 60 * 60 * 24,
        buster: "v1",
      }}
      onSuccess={() => void queryClient.resumePausedMutations()}
    >
      <OfflineNotes />
    </PersistQueryClientProvider>
  );
}

export function mountOfflineNotes() {
  mount(() => <OfflineNotesApp />);
}
