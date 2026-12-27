---
title: Offline-First Notes with Persistence
summary: Complete runnable notes app combining persistence, offlineFirst queries, paused mutations, and manual online toggling.
---

> [!NOTE]
> In Rust, unsent paused mutations do **not** survive app restarts — only queries opted in with `QueryConfig::persist()` are saved to storage.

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
```
```rust
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{
    HydrateOptions, MutationOptions, NetworkMode, PersistOptions, QueryConfig, QueryOptions,
    online_manager, persist_to_storage_with, query_client, restore_from_storage_with,
    use_mutation_with, use_query_config,
};
use serde::{Deserialize, Serialize};

const NOTES_CACHE_KEY: &str = "notes-cache";

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Note {
    pub id: String,
    pub body: String,
}

#[component]
pub fn OfflineNotes() -> impl IntoElement {
    let client = query_client();
    let offline = signal(false);

    let persist_opts = PersistOptions::new()
        .max_age(Duration::from_secs(24 * 60 * 60))
        .buster("v1");
    // Unsent paused mutations are not restored across restarts in Rust.
    let _ = restore_from_storage_with(
        &client,
        NOTES_CACHE_KEY,
        &persist_opts,
        &HydrateOptions::new(),
    );

    let notes_config = QueryConfig::<Vec<Note>, String>::from(
        QueryOptions::new()
            .stale_time(Duration::from_secs(60))
            .gc_time(Duration::from_secs(24 * 60 * 60))
            .network_mode(NetworkMode::OfflineFirst),
    )
    .persist();

    let notes = use_query_config::<Vec<Note>, String, _, _>("notes", notes_config, |_ctx| async {
        Ok(vec![Note {
            id: "1".to_owned(),
            body: "Initial note".to_owned(),
        }])
    });

    let add_note = use_mutation_with::<String, Note, String, _, _>(
        MutationOptions::new()
            .mutation_key(["notes", "add"])
            .network_mode(NetworkMode::Online)
            .on_mutate(move |body: &String| {
                client.update_query_data::<Vec<Note>, String>("notes", |old| {
                    let mut list = old.cloned().unwrap_or_default();
                    list.insert(
                        0,
                        Note {
                            id: format!("local-{}", list.len() + 1),
                            body: body.clone(),
                        },
                    );
                    Some(list)
                });
            })
            .on_success(move |server: &Note, _body: &String| {
                client.update_query_data::<Vec<Note>, String>("notes", |old| {
                    let mut list = old.cloned().unwrap_or_default();
                    if let Some(item) = list
                        .iter_mut()
                        .find(|item| item.id.starts_with("local-") && item.body == server.body)
                    {
                        *item = server.clone();
                    } else if !list.iter().any(|item| item.id == server.id) {
                        list.insert(0, server.clone());
                    }
                    Some(list)
                });
                let _ = persist_to_storage_with(
                    &client,
                    NOTES_CACHE_KEY,
                    &PersistOptions::new().buster("v1"),
                );
            })
            .on_error(move |_err: &String, _body: &String| {
                notes.rollback();
            })
            .invalidates("notes"),
        |body, _signal| async move {
            Ok(Note {
                id: "server-1".to_owned(),
                body,
            })
        },
    );

    view()
        .gap_3()
        .p_4()
        .child(
            text(move || {
                if offline.get() {
                    "Go online"
                } else {
                    "Go offline"
                }
            })
            .on_press(move || {
                let next_offline = !offline.get_untracked();
                offline.set(next_offline);
                online_manager().set_online(!next_offline);
                if !next_offline {
                    client.resume_paused_mutations();
                }
            }),
        )
        .child(text(move || {
            if add_note.is_paused() {
                "Queued offline"
            } else {
                "Ready"
            }
        }))
        .child(text("Save note").on_press(move || add_note.mutate("Draft".to_owned())))
        .child(text(move || {
            notes.with(|items| {
                items.map_or(String::new(), |list| {
                    list.iter()
                        .map(|note| note.body.clone())
                        .collect::<Vec<_>>()
                        .join(" | ")
                })
            })
        }))
}
```

## What to notice

- **TSX automatic persistence**: `PersistQueryClientProvider` restores from `Storage` before subscribing queries (`useIsRestoring()` is `true` during restore), then saves changes throttled every 500 ms. For paused mutations to resume after an app restart, register their `mutationFn` via `queryClient.setMutationDefaults(["notes", "add"], { mutationFn: ... })` before mounting, and pass `onSuccess={() => void queryClient.resumePausedMutations()}` to `<PersistQueryClientProvider>`.
- **Rust explicit persistence**: call `restore_from_storage_with` before reading the query, opt the query in with `QueryConfig::persist()`, and call `persist_to_storage_with` after writes succeed. Requires Cargo feature `persist`. Unsent paused writes are **not** restored across restarts.
- **Network modes**: queries use `offlineFirst` / `NetworkMode::OfflineFirst` so cached/initial attempts run offline; mutations use `online` / `NetworkMode::Online` so they pause with `isPaused` = `true` until online.
- **Online is manual**: the toggle calls `onlineManager.setOnline(...)` / `online_manager().set_online(...)` and `resumePausedMutations()` / `resume_paused_mutations()` when returning online.

## Next steps

- [Persistence and hydration](/query/latest/docs/guides/persistence/)
- [Offline and network mode](/query/latest/docs/guides/offline-and-network-mode/)
