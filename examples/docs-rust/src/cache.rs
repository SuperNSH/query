use std::time::Duration;

use nsh_core::prelude::fetch;
use nsh_query::{
    HydrateOptions, PersistOptions, Query, QueryConfig, QueryOptions, persist_to_storage_with,
    query_client, restore_from_storage_with, use_query_config,
};

pub const CACHE_KEY: &str = "app-query-cache";
const ONE_DAY: Duration = Duration::from_secs(24 * 60 * 60);

fn persist_options() -> PersistOptions {
    PersistOptions::new().max_age(ONE_DAY).buster("v1")
}

pub fn restore_cache() {
    let defaults = HydrateOptions::new();
    restore_from_storage_with(&query_client(), CACHE_KEY, &persist_options(), &defaults);
}

pub fn save_cache() {
    if let Err(err) = persist_to_storage_with(&query_client(), CACHE_KEY, &persist_options()) {
        eprintln!("The cache was not saved: {err}");
    }
}

pub fn use_saved_todos() -> Query<Vec<String>, String> {
    let options = QueryOptions::new().gc_time(ONE_DAY);
    let config = QueryConfig::<Vec<String>, String>::from(options).persist();
    use_query_config("saved-todos", config, |_ctx| async {
        let res = fetch("https://api.example.com/todos").await?;
        if !res.ok() {
            return Err(format!("HTTP {}", res.status()));
        }
        serde_json::from_slice(&res.body).map_err(|err| err.to_string())
    })
}
