use nsh_core::prelude::*;
use nsh_query::use_query;

async fn get_count(url: &'static str) -> Result<usize, String> {
    let res = fetch(url).await?;
    if !res.ok() {
        return Err(format!("HTTP {}", res.status()));
    }
    let items: Vec<String> = serde_json::from_slice(&res.body).map_err(|err| err.to_string())?;
    Ok(items.len())
}

#[component]
pub fn Dashboard() -> impl IntoElement {
    let messages = use_query::<usize, String, _, _>("messages", |_ctx| {
        get_count("https://api.example.com/messages")
    });
    let alerts = use_query::<usize, String, _, _>("alerts", |_ctx| {
        get_count("https://api.example.com/alerts")
    });

    view()
        .child(text(move || {
            messages
                .data()
                .map_or_else(|| "...".to_owned(), |count| format!("{count} messages"))
        }))
        .child(text(move || {
            alerts
                .data()
                .map_or_else(|| "...".to_owned(), |count| format!("{count} alerts"))
        }))
}
