use nsh_core::platform::HttpRequest;
use nsh_core::prelude::*;
use nsh_query::{QueryOptions, use_query_select, use_query_with};
use serde::Deserialize;

#[derive(Clone, PartialEq, Deserialize)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub bio: String,
}

async fn fetch_profile(id: String) -> Result<Profile, String> {
    let url = format!("https://api.example.com/users/{id}");
    let res = fetch(HttpRequest::new("GET", &url)).await?;
    if !(200..300).contains(&res.status()) {
        return Err(format!("HTTP {}", res.status()));
    }
    serde_json::from_slice(&res.body).map_err(|e| e.to_string())
}

pub fn profile_name_only(id: String) -> impl IntoElement {
    let select_id = id.clone();
    let status_id = id.clone();

    let name = use_query_select::<Profile, String, String, _, _>(
        ["profile", id.as_str()],
        QueryOptions::new(),
        move |_ctx| fetch_profile(select_id.clone()),
        |profile| profile.name.clone(),
    );

    let status = use_query_with::<Profile, String, _, _>(
        ["profile", id.as_str()],
        QueryOptions::new(),
        move |_ctx| fetch_profile(status_id.clone()),
    );

    view()
        .child(text(move || {
            name.get().unwrap_or_else(|| "Loading...".to_owned())
        }))
        .child(text(move || {
            if status.is_fetching() {
                "Syncing..."
            } else {
                "Idle"
            }
        }))
}
