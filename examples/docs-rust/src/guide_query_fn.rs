use nsh_core::platform::HttpRequest;
use nsh_core::prelude::*;
use nsh_query::{QueryContext, QueryKey, QueryOptions, query_client, use_query_by};
use serde::Deserialize;

#[derive(Clone, Deserialize)]
struct User {
    name: String,
}

async fn fetch_user(ctx: QueryContext) -> Result<User, String> {
    if ctx.signal.is_cancelled() {
        return Err("cancelled".to_owned());
    }
    let id = ctx.key.parts().get(1).map_or("0", |part| part.as_ref());
    let url = format!("https://api.example.com/users/{id}");
    let response = fetch(HttpRequest::new("GET", url)).await?;
    if ctx.signal.is_cancelled() {
        return Err("cancelled".to_owned());
    }
    if !(200..300).contains(&response.status()) {
        return Err(format!("HTTP {}", response.status()));
    }
    serde_json::from_slice(&response.body).map_err(|err| err.to_string())
}

pub fn user_profile(id: String) -> impl IntoElement {
    let key = QueryKey::new(["users".to_owned(), id]);
    let cancel_key = key.clone();
    let client = query_client();
    let user = use_query_by::<User, String, _, _, _>(
        move || key.clone(),
        QueryOptions::new(),
        fetch_user,
    );

    view()
        .gap_2()
        .child(text(move || match user.error() {
            Some(err) => err,
            None => user
                .data()
                .map_or_else(|| "Loading...".to_owned(), |u| u.name),
        }))
        .child(text("Cancel").on_press(move || client.cancel_queries(cancel_key.clone())))
        .child(text("Retry").on_press(move || user.refetch()))
}
