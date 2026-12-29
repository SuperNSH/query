use nsh_core::prelude::*;
use nsh_query::use_query;
use serde::Deserialize;

#[derive(Clone, Deserialize)]
pub struct Profile {
    pub name: String,
    pub bio: String,
}

async fn fetch_profile(url: String) -> Result<Profile, String> {
    let res = fetch(url).await?;
    if !res.ok() {
        return Err(format!("HTTP {}", res.status()));
    }
    serde_json::from_slice(&res.body).map_err(|err| err.to_string())
}

pub fn profile_name(id: String) -> impl IntoElement {
    let url = format!("https://api.example.com/users/{id}");
    let profile = use_query(["profile", id.as_str()], move |_ctx| {
        fetch_profile(url.clone())
    });
    let name = profile.select(|profile| profile.name.clone());

    view()
        .child(text(move || {
            name.get().unwrap_or_else(|| "Loading...".to_owned())
        }))
        .child(text(move || {
            if profile.is_fetching() {
                "Syncing..."
            } else {
                "Idle"
            }
        }))
}
