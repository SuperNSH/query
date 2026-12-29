use nsh_core::prelude::*;
use nsh_query::{QueryKey, QueryOptions, use_query, use_query_by};
use serde::Deserialize;
use serde::de::DeserializeOwned;

#[derive(Clone, Deserialize)]
struct User {
    id: String,
    name: String,
}

#[derive(Clone, Deserialize)]
struct Summary {
    label: String,
}

async fn get_json<T: DeserializeOwned>(url: String) -> Result<T, String> {
    let res = fetch(url).await?;
    if !res.ok() {
        return Err(format!("HTTP {}", res.status()));
    }
    serde_json::from_slice(&res.body).map_err(|err| err.to_string())
}

pub fn user_summary(id: String) -> impl IntoElement {
    let url = format!("https://api.example.com/users/{id}");
    let user =
        use_query::<User, String, _, _>(["user", id.as_str()], move |_ctx| get_json(url.clone()));

    let summary = use_query_by::<Summary, String, _, _, _>(
        move || {
            let id = user.data().map(|user| user.id).unwrap_or_default();
            QueryKey::new(["user-summary".to_owned(), id])
        },
        QueryOptions::new().enabled(move || user.data().is_some()),
        |ctx| {
            let id = &ctx.key.parts()[1];
            get_json(format!("https://api.example.com/users/{id}/summary"))
        },
    );

    text(move || match (user.data(), summary.data()) {
        (Some(user), Some(summary)) => format!("{}: {}", user.name, summary.label),
        (Some(user), None) => format!("{}: loading summary...", user.name),
        _ => "Loading user...".to_owned(),
    })
}
