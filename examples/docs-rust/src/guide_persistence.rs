use std::time::Duration;

use nsh_core::platform::HttpRequest;
use nsh_core::prelude::fetch;
use nsh_query::{
    HydrateOptions, PersistOptions, Query, QueryConfig, QueryOptions, persist_to_storage_with,
    query_client, restore_from_storage_with, use_query_config,
};

const CACHE_KEY: &str = "app-query-cache";
const ONE_DAY: Duration = Duration::from_secs(24 * 60 * 60);

pub fn todos_query() -> Query<Vec<String>, String> {
    let config =
        QueryConfig::<Vec<String>, String>::from(QueryOptions::new().gc_time(ONE_DAY)).persist();
    use_query_config("todos", config, |_ctx| async {
        let res = fetch(HttpRequest::new("GET", "https://api.example.com/todos")).await?;
        if !(200..300).contains(&res.status()) {
            return Err(format!("HTTP {}", res.status()));
        }
        serde_json::from_slice::<Vec<String>>(&res.body).map_err(|err| err.to_string())
    })
}

pub fn restore_cache() -> bool {
    restore_from_storage_with(
        &query_client(),
        CACHE_KEY,
        &PersistOptions::new().max_age(ONE_DAY).buster("v1"),
        &HydrateOptions::new(),
    )
}

pub fn save_cache() -> bool {
    persist_to_storage_with(
        &query_client(),
        CACHE_KEY,
        &PersistOptions::new().buster("v1"),
    )
    .is_ok()
}
