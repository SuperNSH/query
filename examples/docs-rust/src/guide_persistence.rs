use std::time::Duration;

use nsh_query::{
    HydrateOptions, PersistOptions, Query, QueryConfig, QueryOptions, persist_to_storage_with,
    query_client, restore_from_storage_with, use_query_config,
};

const CACHE_KEY: &str = "app-query-cache";

pub fn todos_query() -> Query<Vec<String>, String> {
    let config = QueryConfig::<Vec<String>, String>::from(QueryOptions::new()).persist();
    use_query_config("todos", config, |_ctx| async {
        Ok(vec!["Write docs".to_owned()])
    })
}

pub fn restore_cache() -> bool {
    restore_from_storage_with(
        &query_client(),
        CACHE_KEY,
        &PersistOptions::new()
            .max_age(Duration::from_secs(24 * 60 * 60))
            .buster("v1"),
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
