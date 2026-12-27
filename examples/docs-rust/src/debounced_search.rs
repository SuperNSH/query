use std::time::Duration;

use nsh_core::element::input;
use nsh_core::prelude::*;
use nsh_query::{QueryKey, QueryOptions, use_query_by};

#[component]
pub fn DebouncedSearch() -> impl IntoElement {
    let query = signal(String::new());
    let debounced = signal(String::new());
    let pending_timer: Stored<Option<Spawned<()>>> = stored(None);

    effect(move || {
        let term = query.get().trim().to_owned();
        if let Some(prev) = pending_timer.with(|slot| slot.take()) {
            prev.cancel();
        }
        let handle = set_timeout(Duration::from_millis(250), move || {
            debounced.set(term);
        });
        pending_timer.with(|slot| *slot = Some(handle));
    });

    let results = use_query_by::<Vec<String>, String, _, _, _>(
        move || QueryKey::new(["search".to_owned(), debounced.get()]),
        QueryOptions::new()
            .stale_time(Duration::from_secs(30))
            .keep_previous_data()
            .enabled(move || !debounced.get().is_empty()),
        |ctx| async move {
            timer(Duration::from_millis(20)).await;
            if ctx.signal.is_cancelled() {
                return Err("cancelled".to_owned());
            }
            let term = ctx.key.parts().get(1).map_or("", |part| part.as_ref());
            Ok(vec![format!("Result for {term}")])
        },
    );

    view()
        .gap_2()
        .p_4()
        .child(
            input()
                .test_id("search")
                .placeholder("Search...")
                .value(query)
                .on_change(move |value: &str| query.set(value.to_owned())),
        )
        .child(text(move || {
            if debounced.get().is_empty() {
                "Type to search".to_owned()
            } else if results.is_placeholder_data() {
                "Updating results...".to_owned()
            } else if let Some(err) = results.error() {
                format!("Error: {err}")
            } else {
                results.with(|items| match items {
                    None => "Searching...".to_owned(),
                    Some(list) => list.join(", "),
                })
            }
        }))
}
