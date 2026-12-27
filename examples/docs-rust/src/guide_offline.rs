use nsh_core::prelude::*;
use nsh_query::{MutationOptions, online_manager, query_client, use_mutation_with, use_query};

#[component]
pub fn OfflineBanner() -> impl IntoElement {
    effect(|| {
        let online = network().online();
        online_manager().set_online(online);
        if online {
            query_client().resume_paused_mutations();
        }
    });

    let notes = use_query::<Vec<String>, String, _, _>("notes", |_ctx| async {
        Ok(vec!["Saved note".to_owned()])
    });
    let add = use_mutation_with::<String, (), String, _, _>(
        MutationOptions::new().invalidates("notes"),
        |_body, _signal| async { Ok(()) },
    );

    view()
        .gap_2()
        .p_4()
        .child(text(|| {
            if network().online() {
                "Online"
            } else {
                "Offline"
            }
        }))
        .child(text(move || {
            format!("{} notes", notes.with(|list| list.map_or(0, Vec::len)))
        }))
        .child(text(move || {
            if add.is_paused() {
                "Will be sent when back online"
            } else if notes.is_paused() {
                "Waiting for network"
            } else {
                ""
            }
        }))
        .child(text("Add note").on_press(move || add.mutate("New note".to_owned())))
        .child(text("Refresh").on_press(move || notes.refetch()))
}
