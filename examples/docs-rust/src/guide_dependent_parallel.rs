use nsh_core::platform::HttpRequest;
use nsh_core::prelude::*;
use nsh_query::{QueryKey, QueryOptions, use_query_by};
use serde::Deserialize;
use serde::de::DeserializeOwned;

#[derive(Clone, Deserialize)]
struct User {
    id: String,
    name: String,
}

#[derive(Deserialize)]
struct Section {
    label: String,
}

async fn fetch_json<T: DeserializeOwned>(url: String) -> Result<T, String> {
    let res = fetch(HttpRequest::new("GET", &url)).await?;
    if !(200..300).contains(&res.status()) {
        return Err(format!("HTTP {}", res.status()));
    }
    serde_json::from_slice(&res.body).map_err(|e| e.to_string())
}

pub fn user_projects(user_id: Signal<Option<String>>) -> impl IntoElement {
    let user = use_query_by::<User, String, _, _, _>(
        move || QueryKey::new(["user".to_owned(), user_id.get().unwrap_or_default()]),
        QueryOptions::new().enabled(move || user_id.get().is_some()),
        |ctx| async move {
            let id = ctx.key.parts().get(1).map_or("", |p| p.as_ref());
            if id.is_empty() {
                return Err("missing user id".to_owned());
            }
            fetch_json(format!("https://api.example.com/users/{id}")).await
        },
    );

    let summary = use_query_by::<String, String, _, _, _>(
        move || {
            let id = user.data().map_or_else(String::new, |u| u.id);
            QueryKey::new(["user".to_owned(), id, "summary".to_owned()])
        },
        QueryOptions::new().enabled(move || user.data().is_some()),
        |ctx| async move {
            let id = ctx.key.parts().get(1).map_or("", |p| p.as_ref());
            if id.is_empty() {
                return Err("missing user id".to_owned());
            }
            let section: Section =
                fetch_json(format!("https://api.example.com/users/{id}/summary")).await?;
            Ok(section.label)
        },
    );

    let settings = use_query_by::<String, String, _, _, _>(
        move || {
            let id = user.data().map_or_else(String::new, |u| u.id);
            QueryKey::new(["user".to_owned(), id, "settings".to_owned()])
        },
        QueryOptions::new().enabled(move || user.data().is_some()),
        |ctx| async move {
            let id = ctx.key.parts().get(1).map_or("", |p| p.as_ref());
            if id.is_empty() {
                return Err("missing user id".to_owned());
            }
            let section: Section =
                fetch_json(format!("https://api.example.com/users/{id}/settings")).await?;
            Ok(section.label)
        },
    );

    view()
        .child(text(move || {
            user.data().map_or_else(|| "No user".to_owned(), |u| u.name)
        }))
        .child(text(move || {
            summary.data().unwrap_or_else(|| "...".to_owned())
        }))
        .child(text(move || {
            settings.data().unwrap_or_else(|| "...".to_owned())
        }))
}
