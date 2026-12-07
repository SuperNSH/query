use std::sync::atomic::{AtomicUsize, Ordering};

use nsh_base::theme;
use nsh_core::element::desktop::window;
use nsh_core::prelude::*;
use nsh_query::{MutationOptions, use_mutation_with, use_query};

static SAVED: AtomicUsize = AtomicUsize::new(0);

#[native_module("rust-app/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

#[component]
pub fn App() -> impl IntoElement {
    window().id("main").content(screen)
}

pub fn screen() -> impl IntoElement {
    let saved =
        use_query::<usize, String, _, _>("saved", |_| async { Ok(SAVED.load(Ordering::SeqCst)) });
    let save = use_mutation_with::<usize, usize, String, _, _>(
        MutationOptions::new().invalidates("saved"),
        |value, _| async move {
            SAVED.store(value, Ordering::SeqCst);
            Ok(value)
        },
    );
    view()
        .flex_1()
        .items_center()
        .justify_center()
        .gap_4()
        .bg(move || theme().background)
        .text_color(move || theme().foreground)
        .child(text("nsh-query"))
        .child(text(move || match saved.data() {
            Some(value) => format!("saved {value}"),
            None => "loading".to_owned(),
        }))
        .child(
            view()
                .test_id("save")
                .role(AccessibilityRole::Button)
                .label("Save")
                .on_press(move || save.mutate(SAVED.load(Ordering::SeqCst) + 1))
                .child(text("Save")),
        )
        .child(text(
            move || {
                if save.is_loading() { "saving" } else { "idle" }
            },
        ))
}
