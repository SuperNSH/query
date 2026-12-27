use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{QueryOptions, use_query_with};

static REQUESTS: AtomicUsize = AtomicUsize::new(0);

#[component]
pub fn Todos() -> impl IntoElement {
    let todos = use_query_with::<String, String, _, _>(
        "todos",
        QueryOptions::new().stale_time(Duration::from_secs(30)),
        |_ctx| async {
            let request = REQUESTS.fetch_add(1, Ordering::SeqCst) + 1;
            Ok(format!("item-{request}"))
        },
    );

    text(move || todos.data().unwrap_or_else(|| "Loading...".to_owned()))
}

#[component]
pub fn TestingScreen() -> impl IntoElement {
    let shown = signal(true);

    view()
        .gap_2()
        .p_4()
        .child(
            text(move || if shown.get() { "Hide" } else { "Show" })
                .on_press(move || shown.set(!shown.get_untracked())),
        )
        .child(when(shown, || view().child(todos())))
}
