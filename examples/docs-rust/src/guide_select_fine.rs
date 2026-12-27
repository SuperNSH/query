use nsh_core::prelude::*;
use nsh_query::{QueryOptions, use_query_select, use_query_with};

#[derive(Clone, PartialEq)]
pub struct Profile {
    pub id: String,
    pub name: String,
}

pub fn profile_name_only(id: String) -> impl IntoElement {
    let name = use_query_select::<Profile, String, String, _, _>(
        ["profile", id.as_str()],
        QueryOptions::new(),
        |_ctx| async {
            Ok(Profile {
                id: "1".to_owned(),
                name: "Ada".to_owned(),
            })
        },
        |profile| profile.name.clone(),
    );

    let status = use_query_with::<Profile, String, _, _>(
        ["profile", id.as_str()],
        QueryOptions::new(),
        |_ctx| async {
            Ok(Profile {
                id: "1".to_owned(),
                name: "Ada".to_owned(),
            })
        },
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

#[component]
pub fn ProfileScreen() -> impl IntoElement {
    profile_name_only("1".to_owned())
}
