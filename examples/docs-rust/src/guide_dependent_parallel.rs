use nsh_core::prelude::*;
use nsh_query::{QueryOptions, use_queries, use_query_with};

pub fn user_projects(user_id: Signal<Option<String>>) -> impl IntoElement {
    let user = use_query_with::<String, String, _, _>(
        "user",
        QueryOptions::new().enabled(move || user_id.get().is_some()),
        move |_ctx| {
            let id = user_id.get_untracked();
            async move {
                let Some(id) = id else {
                    return Err("missing user id".to_owned());
                };
                Ok(format!("Ada ({id})"))
            }
        },
    );

    let details = use_queries::<String, String, _, _, _>(
        vec![
            (
                "summary",
                QueryOptions::new().enabled(move || user.data().is_some()),
            ),
            (
                "settings",
                QueryOptions::new().enabled(move || user.data().is_some()),
            ),
        ],
        |ctx| async move { Ok(ctx.key.parts()[0].to_string()) },
    );
    let (summary, settings) = (details[0], details[1]);

    view()
        .child(text(move || {
            user.data().unwrap_or_else(|| "No user".to_owned())
        }))
        .child(text(move || {
            summary.data().unwrap_or_else(|| "...".to_owned())
        }))
        .child(text(move || {
            settings.data().unwrap_or_else(|| "...".to_owned())
        }))
}

#[component]
pub fn ProjectsScreen() -> impl IntoElement {
    let user_id = signal(None::<String>);

    view()
        .gap_2()
        .p_4()
        .child(text("Load user").on_press(move || user_id.set(Some("1".to_owned()))))
        .child(user_projects(user_id))
}
