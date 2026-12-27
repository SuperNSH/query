use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{Status, online_manager, use_query};

#[component]
pub fn StatusScreen() -> impl IntoElement {
    effect(|| online_manager().set_online(network().online()));
    let items = use_query::<Vec<String>, String, _, _>("items", |_ctx| async {
        timer(Duration::from_millis(100)).await;
        Ok(vec!["one".to_owned()])
    });

    view()
        .gap_2()
        .child(text(move || match items.status_v5() {
            Status::Pending => {
                if items.is_paused() {
                    "Waiting for network...".to_owned()
                } else {
                    "Loading...".to_owned()
                }
            }
            Status::Error => match items.error() {
                Some(err) if !err.is_empty() => format!("Error: {err}"),
                _ => "Request failed".to_owned(),
            },
            Status::Success => items.with(|list| match list {
                Some(v) if v.is_empty() => "No items yet.".to_owned(),
                Some(v) => format!("{} items", v.len()),
                None => "No items yet.".to_owned(),
            }),
        }))
        .child(text(move || {
            if items.is_refetching() {
                "Refreshing..."
            } else {
                ""
            }
        }))
        .child(text("Refresh").on_press(move || items.refetch()))
}
