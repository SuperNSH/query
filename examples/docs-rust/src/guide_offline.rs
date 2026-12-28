use nsh_core::platform::HttpRequest;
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
        |_ctx| async {
            let res = fetch(HttpRequest::new("GET", "https://api.example.com/notes")).await?;
            if !(200..300).contains(&res.status()) {
                return Err(format!("HTTP {}", res.status()));
            }
            serde_json::from_slice::<Vec<String>>(&res.body).map_err(|err| err.to_string())
        },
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
