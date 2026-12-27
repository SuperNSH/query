use nsh_core::prelude::*;
use nsh_query::{NetworkMode, QueryOptions, online_manager, query_client, use_query_with};

#[component]
pub fn OfflineBanner() -> impl IntoElement {
    effect(|| {
        let online = network().online();
        untracked(|| online_manager().set_online(online));
    });
    let notes = use_query_with::<Vec<String>, String, _, _>(
        "notes",
        QueryOptions::new().network_mode(NetworkMode::Online),
        |_ctx| async { Ok(vec!["Saved note".to_owned()]) },
    );

    view()
        .gap_2()
        .child(text(move || {
            if notes.is_paused() {
                "Paused while offline".to_owned()
            } else {
                format!("{} notes", notes.with(|n| n.map_or(0, Vec::len)))
            }
        }))
        .child(text("Go offline").on_press(move || {
            online_manager().set_online(false);
            notes.refetch();
        }))
        .child(text("Go online").on_press(|| {
            online_manager().set_online(true);
            query_client().resume_paused_mutations();
        }))
}
