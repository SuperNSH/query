---
title: Offline-First Notes with Persistence
summary: A notes app that keeps unsent notes across a restart and sends them when it is online.
---

A note written offline is kept when the app closes, and sent after the next start once the app is online.

Replace `https://api.example.com` with your API base URL. The TSX screen expects:

- `GET /notes` → `Note[]` (`[{ "id": "1", "body": "Initial note" }]`)
- `POST /notes` with `{ "body": string }` → `Note`

Source files: `examples/docs-tsx/src/offline_notes.tsx` and `examples/docs-rust/src/offline_notes.rs`.

<!-- sample-pair: examples/docs-tsx/src/offline_notes.tsx | examples/docs-rust/src/offline_notes.rs -->
```tsx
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

function OfflineNotes() {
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

function OfflineNotesApp() {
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

mount(() => <OfflineNotesApp />);
```
```rust
use std::sync::Mutex;
use std::time::Duration;

use nsh_core::element::input;
use nsh_core::prelude::*;
use nsh_core::storage::Storage;
use nsh_core::time::unix_ms;
use nsh_query::{
    HydrateOptions, MutationOptions, NetworkMode, PersistOptions, QueryConfig, QueryOptions,
    RetryPolicy, online_manager, persist_to_storage_with, query_client, restore_from_storage_with,
    use_mutation_with, use_query_config,
};
use serde::{Deserialize, Serialize};

const NOTES_CACHE_KEY: &str = "notes-cache";
const OUTBOX_KEY: &str = "notes-outbox";

static SERVER: Mutex<Vec<Note>> = Mutex::new(Vec::new());

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Note {
    pub id: String,
    pub body: String,
}

async fn list_notes() -> Result<Vec<Note>, String> {
    let mut notes = vec![Note {
        id: "1".to_owned(),
        body: "Initial note".to_owned(),
    }];
    notes.extend(SERVER.lock().map_err(|error| error.to_string())?.clone());
    Ok(notes)
}

async fn post_note(note: Note) -> Result<(), String> {
    let mut server = SERVER.lock().map_err(|error| error.to_string())?;
    if !server.iter().any(|saved| saved.id == note.id) {
        server.push(note);
    }
    Ok(())
}

fn load_outbox() -> Vec<Note> {
    Storage::get_item(OUTBOX_KEY)
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

fn save_outbox(notes: &[Note]) {
    if let Ok(raw) = serde_json::to_string(notes) {
        let _ = Storage::set_item(OUTBOX_KEY, raw);
    }
}

#[component]
pub fn OfflineNotes() -> impl IntoElement {
    let client = query_client();
    effect(move || {
        let online = network().online();
        online_manager().set_online(online);
        if online {
            client.resume_paused_mutations();
        }
    });

    let persist_opts = PersistOptions::new()
        .max_age(Duration::from_secs(24 * 60 * 60))
        .buster("v1");
    let _ = restore_from_storage_with(
        &client,
        NOTES_CACHE_KEY,
        &persist_opts,
        &HydrateOptions::new(),
    );

    let notes_config = QueryConfig::<Vec<Note>, String>::from(
        QueryOptions::new()
            .gc_time(Duration::from_secs(24 * 60 * 60))
            .network_mode(NetworkMode::OfflineFirst),
    )
    .persist();
    let notes =
        use_query_config::<Vec<Note>, String, _, _>("notes", notes_config, |_ctx| list_notes());
    effect(move || {
        if notes.data().is_some() {
            let _ = persist_to_storage_with(
                &client,
                NOTES_CACHE_KEY,
                &PersistOptions::new().buster("v1"),
            );
        }
    });

    let outbox = signal(load_outbox());
    let send = use_mutation_with::<Note, (), String, _, _>(
        MutationOptions::new()
            .scope("notes")
            .retry(RetryPolicy::new(2))
            .invalidates("notes"),
        move |note: Note, _signal| async move {
            post_note(note.clone()).await?;
            outbox.update(|waiting| waiting.retain(|item| item.id != note.id));
            save_outbox(&outbox.get_untracked());
            Ok(())
        },
    );
    for note in outbox.get_untracked() {
        send.mutate(note);
    }

    let draft = signal(String::new());

    view()
        .gap_3()
        .p_4()
        .child(
            input()
                .test_id("note-input")
                .placeholder("Write a note")
                .value(draft)
                .on_change(move |value: &str| draft.set(value.to_owned())),
        )
        .child(text("Save note").on_press(move || {
            let body = draft.get_untracked().trim().to_owned();
            if body.is_empty() {
                return;
            }
            let note = Note {
                id: format!("{}-{}", unix_ms(), outbox.get_untracked().len()),
                body,
            };
            outbox.update(|waiting| waiting.push(note.clone()));
            save_outbox(&outbox.get_untracked());
            draft.set(String::new());
            send.mutate(note);
        }))
        .child(text(move || match outbox.get().len() {
            0 => "All sent".to_owned(),
            waiting => format!("{waiting} waiting to be sent"),
        }))
        .child(text(move || {
            let waiting = outbox.get();
            let saved = notes.data().unwrap_or_default();
            saved
                .iter()
                .filter(|note| !waiting.iter().any(|item| item.id == note.id))
                .map(|note| note.body.clone())
                .chain(
                    waiting
                        .iter()
                        .map(|note| format!("{} (not sent)", note.body)),
                )
                .collect::<Vec<_>>()
                .join(" | ")
        }))
}
```

## What to notice

- **TSX automatic persistence**: `PersistQueryClientProvider` restores from `Storage` before subscribing queries (`useIsRestoring()` is `true` during restore), then saves changes throttled every 500 ms. For paused mutations to resume after an app restart, register their `mutationFn` via `queryClient.setMutationDefaults(["notes", "add"], { mutationFn: ... })` before mounting, and pass `onSuccess={() => void queryClient.resumePausedMutations()}` to `<PersistQueryClientProvider>`.
- **Rust explicit persistence**: call `restore_from_storage_with` before reading the query, opt the query in with `QueryConfig::persist()`, and call `persist_to_storage_with` when the data changes. Requires Cargo feature `persist`.
- **Rust outbox**: `persist` does not save mutations. The example writes each unsent note to NSH `Storage` under `notes-outbox` and sends the list again at the next start. Each note has its own `id`, so your server must ignore an `id` it already has.
- **Failed sends**: a note that still fails after two retries stays in the Rust outbox until the next start. A TSX mutation that fails after its retries is removed from the list.
- **Network modes**: queries use `offlineFirst` / `NetworkMode::OfflineFirst` so cached/initial attempts run offline; mutations use `online` / `NetworkMode::Online` so they pause with `isPaused` = `true` until online.
- **Going offline**: the TSX screen has a button that calls `onlineManager.setOnline(...)`. The Rust screen follows NSH `network()`.

## Next steps

- [Persistence and hydration](/query/latest/docs/guides/persistence/)
- [Offline and network mode](/query/latest/docs/guides/offline-and-network-mode/)
