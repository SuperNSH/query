use nsh_core::prelude::*;
use nsh_query::{QueryFilters, use_diagnostics, use_is_fetching, use_is_mutating, use_query};

#[component]
pub fn QueryDebugPanel() -> impl IntoElement {
    let diagnostics = use_diagnostics();
    let fetching = use_is_fetching(QueryFilters::default());
    let mutating = use_is_mutating(nsh_query::MutationFilters::default());

    view()
        .gap_1()
        .child(text(move || {
            format!("Fetching: {}, Mutating: {}", fetching.get(), mutating.get())
        }))
        .child(text(move || {
            let snapshot = diagnostics.get();
            format!(
                "{} queries, {} mutations",
                snapshot.query_count, snapshot.mutation_count
            )
        }))
}

#[component]
pub fn DiagnosticsScreen() -> impl IntoElement {
    let greeting =
        use_query::<String, String, _, _>("greeting", |_ctx| async { Ok("Hello".to_owned()) });

    view()
        .gap_2()
        .p_4()
        .child(text(move || greeting.data().unwrap_or_default()))
        .child(query_debug_panel())
}
