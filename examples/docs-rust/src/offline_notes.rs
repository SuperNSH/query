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
