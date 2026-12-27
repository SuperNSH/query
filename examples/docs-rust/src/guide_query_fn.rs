use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{QueryContext, QueryKey, QueryOptions, query_client, use_query_by};

async fn fetch_user(ctx: QueryContext) -> Result<String, String> {
    if ctx.signal.is_cancelled() {
        return Err("cancelled".to_owned());
    }
    timer(Duration::from_millis(20)).await;
    if ctx.signal.is_cancelled() {
        return Err("cancelled".to_owned());
    }
    let id = ctx.key.parts().get(1).map_or("0", |part| part.as_ref());
    Ok(format!("User {id}"))
}

pub fn user_profile(id: String) -> impl IntoElement {
    let key = QueryKey::new(["users".to_owned(), id]);
    let cancel_key = key.clone();
    let client = query_client();
    let user = use_query_by::<String, String, _, _, _>(
        move || key.clone(),
        QueryOptions::new(),
        fetch_user,
    );

    view()
        .gap_2()
        .child(text(move || match user.error() {
            Some(err) => err,
            None => user.data().unwrap_or_else(|| "Loading...".to_owned()),
        }))
        .child(text("Cancel").on_press(move || client.cancel_queries(cancel_key.clone())))
        .child(text("Retry").on_press(move || user.refetch()))
}
