use std::rc::Rc;
use std::time::Duration;

use gpui_query::QueryKey;
use nsh_core::prelude::*;
use nsh_core::storage::{Storage, StorageFull};
use serde_json::{Map, Value, json};

use crate::client::{MutationFilters, QueryClient, QueryFilters, QueryState, query_client};
use crate::mutation::MutationState;
use crate::options::QueryOptions;
use crate::status::{FetchStatus, Status};

#[derive(Clone, Debug, PartialEq)]
pub struct DehydratedQuery {
    pub key: QueryKey,
    pub value: Value,
    pub updated_at: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DehydratedMutation {
    pub mutation_key: Option<QueryKey>,
    pub submitted_at: u64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DehydratedState {
    pub queries: Vec<DehydratedQuery>,
    pub mutations: Vec<DehydratedMutation>,
}

#[non_exhaustive]
#[derive(Clone)]
pub struct DehydrateOptions {
    pub should_dehydrate_query: Rc<dyn Fn(&QueryState) -> bool>,
    pub should_dehydrate_mutation: Rc<dyn Fn(&MutationState) -> bool>,
}

impl Default for DehydrateOptions {
    fn default() -> Self {
        Self {
            should_dehydrate_query: Rc::new(|state: &QueryState| state.has_data),
            should_dehydrate_mutation: Rc::new(|state: &MutationState| state.is_paused),
        }
    }
}

impl DehydrateOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn should_dehydrate_query(mut self, f: impl Fn(&QueryState) -> bool + 'static) -> Self {
        self.should_dehydrate_query = Rc::new(f);
        self
    }

    pub fn should_dehydrate_mutation(
        mut self,
        f: impl Fn(&MutationState) -> bool + 'static,
    ) -> Self {
        self.should_dehydrate_mutation = Rc::new(f);
        self
    }
}

#[non_exhaustive]
#[derive(Clone, Default)]
pub struct HydrateOptions {
    pub query_defaults: Option<QueryOptions>,
}

impl HydrateOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn query_defaults(mut self, options: QueryOptions) -> Self {
        self.query_defaults = Some(options);
        self
    }
}

#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub struct PersistOptions {
    pub max_age: Duration,
    pub buster: String,
}

impl Default for PersistOptions {
    fn default() -> Self {
        Self {
            max_age: Duration::from_secs(24 * 60 * 60),
            buster: String::new(),
        }
    }
}

impl PersistOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn max_age(mut self, max_age: Duration) -> Self {
        self.max_age = max_age;
        self
    }

    pub fn buster(mut self, buster: impl Into<String>) -> Self {
        self.buster = buster.into();
        self
    }
}

pub fn dehydrate_with(client: &QueryClient, options: &DehydrateOptions) -> DehydratedState {
    let states = client.query_states(QueryFilters::default());
    let mut queries: Vec<DehydratedQuery> = client
        .dehydrated()
        .into_iter()
        .filter_map(|(key, value, updated_at)| {
            let state = states.iter().find(|s| s.key == key)?;
            (options.should_dehydrate_query)(state).then_some(DehydratedQuery {
                key,
                value,
                updated_at,
            })
        })
        .collect();
    for (key, value, updated_at) in client.hydrated_pending() {
        if queries.iter().any(|q| q.key == key) {
            continue;
        }
        let state = QueryState {
            key: key.clone(),
            status: Status::Success,
            fetch_status: FetchStatus::Idle,
            data_updated_at: updated_at,
            error_updated_at: 0,
            data_update_count: 0,
            error_update_count: 0,
            failure_count: 0,
            is_invalidated: false,
            is_stale: false,
            observers: 0,
            has_data: true,
        };
        if (options.should_dehydrate_query)(&state) {
            queries.push(DehydratedQuery {
                key,
                value,
                updated_at,
            });
        }
    }
    let mutations = client
        .mutation_states(&MutationFilters::default())
        .into_iter()
        .filter(|m| (options.should_dehydrate_mutation)(m))
        .map(|m| DehydratedMutation {
            mutation_key: m.mutation_key,
            submitted_at: m.submitted_at,
        })
        .collect();
    DehydratedState { queries, mutations }
}

pub fn dehydrate(client: &QueryClient) -> DehydratedState {
    dehydrate_with(client, &DehydrateOptions::default())
}

pub fn hydrate_with(client: &QueryClient, state: DehydratedState, options: &HydrateOptions) {
    for query in state.queries {
        if let Some(defaults) = &options.query_defaults {
            client.set_query_defaults(query.key.clone(), defaults.clone());
        }
        client.push_hydrated(query.key, query.value, query.updated_at);
    }
}

pub fn hydrate(client: &QueryClient, state: DehydratedState) {
    hydrate_with(client, state, &HydrateOptions::default());
}

pub fn persist_to_storage_with(
    client: &QueryClient,
    storage_key: &str,
    options: &PersistOptions,
) -> Result<(), StorageFull> {
    let state = dehydrate(client);
    let live = client.query_states(QueryFilters::default());
    let now = crate::now_ms();
    let max_age = options.max_age.as_millis() as u64;
    let queries: Vec<Value> = state
        .queries
        .iter()
        .filter(|q| {
            now.saturating_sub(q.updated_at) <= max_age
                || live.iter().any(|s| s.key == q.key && s.has_data)
        })
        .map(|q| {
            json!({
                "key": serde_json::to_value(&q.key).unwrap_or(Value::Null),
                "value": q.value,
                "updated_at": q.updated_at,
            })
        })
        .collect();
    let mut root = Map::new();
    root.insert("queries".to_owned(), Value::Array(queries));
    root.insert("buster".to_owned(), Value::String(options.buster.clone()));
    root.insert("timestamp".to_owned(), json!(now));
    Storage::set_item(storage_key, Value::Object(root).to_string())
}

pub fn persist_to_storage(client: &QueryClient, storage_key: &str) -> Result<(), StorageFull> {
    persist_to_storage_with(client, storage_key, &PersistOptions::default())
}

pub fn restore_from_storage_with(
    client: &QueryClient,
    storage_key: &str,
    options: &PersistOptions,
    hydrate_options: &HydrateOptions,
) -> bool {
    let Some(text) = Storage::get_item(storage_key) else {
        return false;
    };
    let Ok(Value::Object(root)) = serde_json::from_str::<Value>(&text) else {
        return false;
    };
    let Some(Value::Array(items)) = root.get("queries") else {
        return false;
    };
    let saved_buster = root.get("buster").and_then(Value::as_str).unwrap_or("");
    if saved_buster != options.buster {
        return false;
    }
    let saved_at = root.get("timestamp").and_then(Value::as_u64).unwrap_or(0);
    let age = crate::now_ms().saturating_sub(saved_at);
    if age > options.max_age.as_millis() as u64 {
        return false;
    }
    let mut queries = Vec::new();
    for item in items {
        let Some(key) = item
            .get("key")
            .and_then(|k| serde_json::from_value::<QueryKey>(k.clone()).ok())
        else {
            continue;
        };
        let value = item.get("value").cloned().unwrap_or(Value::Null);
        let updated_at = item.get("updated_at").and_then(Value::as_u64).unwrap_or(0);
        queries.push(DehydratedQuery {
            key,
            value,
            updated_at,
        });
    }
    hydrate_with(
        client,
        DehydratedState {
            queries,
            mutations: Vec::new(),
        },
        hydrate_options,
    );
    true
}

pub fn restore_from_storage(client: &QueryClient, storage_key: &str) -> bool {
    restore_from_storage_with(
        client,
        storage_key,
        &PersistOptions::default(),
        &HydrateOptions::default(),
    )
}

pub fn use_is_restoring() -> Memo<bool> {
    let client = query_client();
    computed(move || client.restoring().get())
}
