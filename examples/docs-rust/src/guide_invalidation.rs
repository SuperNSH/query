use nsh_core::prelude::*;
use nsh_query::{MutationOptions, query_client, use_mutation_with};

#[component]
pub fn AddAndPatchTodo() -> impl IntoElement {
    let client = query_client();
    let add = use_mutation_with::<String, String, String, _, _>(
        MutationOptions::new()
            .on_success(move |created: &String, _| {
                let created = created.clone();
                client.update_query_data::<Vec<String>, String>("todos", |old| {
                    let mut next = old.cloned().unwrap_or_default();
                    next.insert(0, created);
                    Some(next)
                });
            })
            .invalidates("todos"),
        |title, _signal| async move { Ok(title) },
    );

    text("Add").on_press(move || add.mutate("Write docs".to_owned()))
}
