use nsh_core::prelude::*;
use nsh_query::{Status, use_query};

#[component]
pub fn StatusScreen() -> impl IntoElement {
    let items = use_query::<Vec<String>, String, _, _>("items", |_ctx| async {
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
            Status::Error => format!("Error: {}", items.error().unwrap_or_default()),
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
}
