use nsh_core::platform::HttpRequest;
use nsh_core::prelude::*;
use nsh_query::{MutationOptions, use_mutation_with};
use serde::Deserialize;

#[derive(Deserialize)]
struct UserName {
    name: String,
}

pub fn rename_user(id: String) -> impl IntoElement {
    let fetch_id = id.clone();
    let rename = use_mutation_with::<String, String, String, _, _>(
        MutationOptions::new().scope(format!("user-{id}")),
        move |name, _signal| {
            let id = fetch_id.clone();
            async move {
                let body = serde_json::to_vec(&serde_json::json!({ "name": name }))
                    .map_err(|e| e.to_string())?;
                let url = format!("https://api.example.com/users/{id}");
                let res = fetch(
                    HttpRequest::new("PATCH", &url)
                        .header("content-type", "application/json")
                        .body(body),
                )
                .await?;
                if !(200..300).contains(&res.status()) {
                    return Err(format!("HTTP {}", res.status()));
                }
                let updated: UserName =
                    serde_json::from_slice(&res.body).map_err(|e| e.to_string())?;
                Ok(updated.name)
            }
        },
    );

    view()
        .gap_2()
        .child(
            text(move || {
                if rename.is_pending() {
                    "Saving..."
                } else {
                    "Rename"
                }
            })
            .on_press(move || rename.mutate("Ada".to_owned())),
        )
        .child(text(move || match rename.error() {
            Some(err) => err,
            None => rename.data().unwrap_or_default(),
        }))
        .child(text("Reset").on_press(move || rename.reset()))
}
