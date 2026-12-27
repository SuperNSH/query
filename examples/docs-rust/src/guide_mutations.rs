use nsh_core::prelude::*;
use nsh_query::{MutationOptions, use_mutation_with};

pub fn rename_user(id: String) -> impl IntoElement {
    let rename = use_mutation_with::<String, String, String, _, _>(
        MutationOptions::new().scope(format!("user-{id}")),
        |name, _signal| async move { Ok(name) },
    );

    view()
        .gap_2()
        .child(
            text(move || {
                if rename.is_pending() {
                    "Saving..."
                } else {
                    "Rename"
                }
            })
            .on_press(move || rename.mutate("Ada".to_owned())),
        )
        .child(text(move || match rename.error() {
            Some(err) => err,
            None => rename.data().unwrap_or_default(),
        }))
        .child(text("Reset").on_press(move || rename.reset()))
}

#[component]
pub fn RenameScreen() -> impl IntoElement {
    rename_user("1".to_owned())
}
