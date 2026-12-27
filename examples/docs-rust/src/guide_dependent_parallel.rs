use nsh_core::prelude::*;
use nsh_query::{QueryKey, QueryOptions, use_query_by};

pub fn user_projects(user_id: Signal<Option<String>>) -> impl IntoElement {
    let user = use_query_by::<String, String, _, _, _>(
        move || QueryKey::new(["user".to_owned(), user_id.get().unwrap_or_default()]),
        QueryOptions::new().enabled(move || user_id.get().is_some()),
        |ctx| async move {
            let id = ctx.key.parts().get(1).map_or("", |part| part.as_ref());
            if id.is_empty() {
                return Err("missing user id".to_owned());
            }
            Ok(format!("Ada ({id})"))
        },
    );

    let summary = use_query_by::<String, String, _, _, _>(
        move || {
            QueryKey::new([
                "user".to_owned(),
                user_id.get().unwrap_or_default(),
                "summary".to_owned(),
            ])
        },
        QueryOptions::new().enabled(move || user_id.get().is_some() && user.data().is_some()),
        |ctx| async move { Ok(ctx.key.parts()[2].to_string()) },
    );

    let settings = use_query_by::<String, String, _, _, _>(
        move || {
            QueryKey::new([
                "user".to_owned(),
                user_id.get().unwrap_or_default(),
                "settings".to_owned(),
            ])
        },
        QueryOptions::new().enabled(move || user_id.get().is_some() && user.data().is_some()),
        |ctx| async move { Ok(ctx.key.parts()[2].to_string()) },
    );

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
