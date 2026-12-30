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

/// One saved query.
#[derive(Clone, Debug, PartialEq)]
pub struct DehydratedQuery {
    /// The key of the query.
    pub key: QueryKey,
    /// Its data as JSON.
    pub value: Value,
    /// When the data last loaded, in Unix milliseconds.
    pub updated_at: u64,
}

/// One saved paused mutation. It holds no input, so it cannot run again.
#[derive(Clone, Debug, PartialEq)]
pub struct DehydratedMutation {
    /// The key you set, if any.
    pub mutation_key: Option<QueryKey>,
    /// When it started, in Unix milliseconds.
    pub submitted_at: u64,
}

/// A copy of the cache that you can save. `dehydrate` makes it and `hydrate` loads it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DehydratedState {
    /// The saved queries.
    pub queries: Vec<DehydratedQuery>,
    /// The saved mutations.
    pub mutations: Vec<DehydratedMutation>,
}

/// Picks what `dehydrate_with` copies.
#[non_exhaustive]
#[derive(Clone)]
pub struct DehydrateOptions {
    /// Returns `true` for each query to copy. Default: queries that have data.
    pub should_dehydrate_query: Rc<dyn Fn(&QueryState) -> bool>,
    /// Returns `true` for each mutation to copy. Default: paused mutations.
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
    /// Creates options with every default listed here.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets which queries to copy. Default: queries that have data.
    pub fn should_dehydrate_query(mut self, f: impl Fn(&QueryState) -> bool + 'static) -> Self {
        self.should_dehydrate_query = Rc::new(f);
        self
    }

    /// Sets which mutations to copy. Default: paused mutations.
    pub fn should_dehydrate_mutation(
        mut self,
        f: impl Fn(&MutationState) -> bool + 'static,
    ) -> Self {
        self.should_dehydrate_mutation = Rc::new(f);
        self
    }
}

/// Settings for loading saved data.
#[non_exhaustive]
#[derive(Clone, Default)]
pub struct HydrateOptions {
    /// Options to set as defaults for each loaded query. Default: `None`.
    pub query_defaults: Option<QueryOptions>,
}

impl HydrateOptions {
    /// Creates options with every default listed here.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets default options for each loaded query. Default: none.
    pub fn query_defaults(mut self, options: QueryOptions) -> Self {
        self.query_defaults = Some(options);
        self
    }
}

/// Settings for how long saved data stays valid.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub struct PersistOptions {
    /// How old saved data can be. Older data is ignored. Default: 24 hours.
    pub max_age: Duration,
    /// A version text. Change it to ignore all data saved before. Default: empty.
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
    /// Creates options with every default listed here.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets how old saved data can be. Older data is ignored. Default: 24 hours.
    pub fn max_age(mut self, max_age: Duration) -> Self {
        self.max_age = max_age;
        self
    }

    /// Sets a version text. Change it to ignore all data saved before. Default: empty.
    pub fn buster(mut self, buster: impl Into<String>) -> Self {
        self.buster = buster.into();
        self
    }
}

/// The same as `dehydrate`, with options that pick what to copy.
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

/// Copies every cached query that uses `QueryConfig::persist`, and every paused mutation.
pub fn dehydrate(client: &QueryClient) -> DehydratedState {
    dehydrate_with(client, &DehydrateOptions::default())
}

/// The same as `hydrate`, with options for the loaded queries.
pub fn hydrate_with(client: &QueryClient, state: DehydratedState, options: &HydrateOptions) {
    for query in state.queries {
        if let Some(defaults) = &options.query_defaults {
            client.set_query_defaults(query.key.clone(), defaults.clone());
        }
        client.push_hydrated(query.key, query.value, query.updated_at);
    }
}

/// Loads a copy made by `dehydrate`. Each query picks up its saved data when a hook first uses it.
pub fn hydrate(client: &QueryClient, state: DehydratedState) {
    hydrate_with(client, state, &HydrateOptions::default());
}

/// The same as `persist_to_storage`, with your own `PersistOptions`.
///
/// # Errors
///
/// `StorageFull` when the app's storage would grow past 5 MB, or when the device or browser refuses the save. The last saved copy stays.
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

/// Saves every cached query that uses `QueryConfig::persist` in the app storage under `storage_key`.
///
/// # Errors
///
/// `StorageFull` when the app's storage would grow past 5 MB, or when the device or browser refuses the save. The last saved copy stays.
pub fn persist_to_storage(client: &QueryClient, storage_key: &str) -> Result<(), StorageFull> {
    persist_to_storage_with(client, storage_key, &PersistOptions::default())
}

/// The same as `restore_from_storage`, with your own options. It also returns `false` when `buster` differs or the data is older than `max_age`.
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

/// Loads the data saved by `persist_to_storage`. Call it before your first query. Returns `false` when there is nothing valid to load.
pub fn restore_from_storage(client: &QueryClient, storage_key: &str) -> bool {
    restore_from_storage_with(
        client,
        storage_key,
        &PersistOptions::default(),
        &HydrateOptions::default(),
    )
}

/// Always `false` today, because a restore finishes at once. It is there to match the TSX API.
pub fn use_is_restoring() -> Memo<bool> {
    let client = query_client();
    computed(move || client.restoring().get())
}
