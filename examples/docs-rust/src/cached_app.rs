use nsh_core::platform::Lifecycle;
use nsh_core::prelude::*;
use nsh_query::{QueryCacheCallbacks, QueryClientConfig, query_client};

use crate::cache::{restore_cache, save_cache, use_saved_todos};

#[component]
pub fn CachedApp() -> impl IntoElement {
    restore_cache();
    let callbacks = QueryCacheCallbacks::new().on_success(|_query| save_cache());
    query_client().set_config(QueryClientConfig::new().query_cache(callbacks));
    effect(|| {
        if lifecycle() == Lifecycle::Background {
            untracked(save_cache);
        }
    });

    let todos = use_saved_todos();
    text(move || match todos.data() {
        Some(list) => list.join(", "),
        None => todos.error().unwrap_or_else(|| "Loading...".to_owned()),
    })
}
