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
