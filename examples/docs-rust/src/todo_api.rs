use nsh_core::platform::HttpRequest;
use nsh_core::prelude::*;
use serde::Deserialize;

#[derive(Clone, Deserialize)]
pub struct Todo {
    pub id: String,
    pub title: String,
    pub done: bool,
}

pub async fn fetch_todos() -> Result<Vec<Todo>, String> {
    let res = fetch("https://api.example.com/todos").await?;
    if !res.ok() {
        return Err(format!("HTTP {}", res.status()));
    }
    serde_json::from_slice(&res.body).map_err(|err| err.to_string())
}

pub async fn send_new(title: String) -> Result<Todo, String> {
    let body = serde_json::json!({ "title": title }).to_string();
    let request = HttpRequest::post("https://api.example.com/todos", body)
        .header("content-type", "application/json");
    let res = fetch(request).await?;
    if !res.ok() {
        return Err(format!("HTTP {}", res.status()));
    }
    serde_json::from_slice(&res.body).map_err(|err| err.to_string())
}

pub async fn send_toggle(id: String) -> Result<(), String> {
    let url = format!("https://api.example.com/todos/{id}/toggle");
    let res = fetch(HttpRequest::new("POST", url)).await?;
    if res.ok() {
        Ok(())
    } else {
        Err(format!("HTTP {}", res.status()))
    }
}
