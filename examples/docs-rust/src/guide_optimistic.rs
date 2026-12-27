use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{MutationOptions, query_client, use_mutation_with, use_query};

#[component]
pub fn LikeButton() -> impl IntoElement {
    let liked = use_query::<bool, String, _, _>("liked", |_ctx| async { Ok(false) });

    let toggle = use_mutation_with::<bool, bool, String, _, _>(
        MutationOptions::new()
            .on_mutate(move |next: &bool| {
                query_client().cancel("liked");
                liked.set_data(*next);
            })
            .on_error(move |_err: &String, _next: &bool| {
                liked.rollback();
            })
            .on_settled(|_| query_client().invalidate("liked")),
        |_next, _signal| async {
            timer(Duration::from_millis(500)).await;
            Err("server refused".to_owned())
        },
    );

    text(move || {
        if liked.data().unwrap_or(false) {
            "Liked"
        } else {
            "Like"
        }
    })
    .on_press(move || toggle.mutate(!liked.data().unwrap_or(false)))
}
