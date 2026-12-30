use std::any::{Any, TypeId};
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::fmt::Write;
use std::rc::Rc;
use std::task::{Poll, Waker};

use gpui_query::{MutationStatus, QueryError, QueryKey};
use nsh_core::JsonValue;
use nsh_core::prelude::*;

use crate::cache::{
    CacheEvent, MutationCache, MutationCacheEvent, MutationEvent, MutationListener, QueryCache,
    QueryClientConfig, QueryListener,
};
use crate::diagnostics::QueryDiagnostic;
use crate::mutation::{AnyMutation, MutationState};
use crate::options::{MutationDefaults, QueryConfig, QueryOptions};
use crate::query::{Entry, plain_fetcher};
use crate::status::{FetchStatus, Status};

pub(crate) trait AnyEntry {
    fn uid(&self) -> u64;
    fn state(&self) -> QueryState;
    fn invalidate(&self);
    fn cancel(&self);
    fn reset(&self);
    fn refetch(&self);
    fn dispose(&self);
    fn is_held(&self) -> bool;
    fn diagnostic(&self, now: u64) -> QueryDiagnostic;
    #[cfg_attr(not(feature = "persist"), allow(dead_code))]
    fn dehydrate(&self) -> Option<(JsonValue, u64)>;
    fn as_any(&self) -> &dyn Any;
}

type EntryId = (TypeId, QueryKey);

/// The state of one cached query, without its data.
#[derive(Clone, Debug, PartialEq)]
pub struct QueryState {
    /// The key of the query.
    pub key: QueryKey,
    /// Whether it has data.
    pub status: Status,
    /// Whether a request is running.
    pub fetch_status: FetchStatus,
    /// When data last loaded, in Unix milliseconds. `0` before the first load.
    pub data_updated_at: u64,
    /// When it last failed, in Unix milliseconds. `0` when it never failed.
    pub error_updated_at: u64,
    /// How many times data was written.
    pub data_update_count: u32,
    /// How many loads failed after all retries.
    pub error_update_count: u32,
    /// How many attempts of the latest load failed.
    pub failure_count: u32,
    /// Whether you marked it out of date with `invalidate`.
    pub is_invalidated: bool,
    /// Whether its data is out of date.
    pub is_stale: bool,
    /// How many mounted hooks use it.
    pub observers: usize,
    /// Whether data is cached.
    pub has_data: bool,
}

/// Picks queries by whether a screen uses them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum QueryType {
    /// Every query.
    #[default]
    All,
    /// Only queries that a mounted hook uses.
    Active,
    /// Only queries that no mounted hook uses.
    Inactive,
}

/// A function that decides whether a key matches. Use it in `QueryFilters::predicate`.
pub type KeyPredicate = Rc<dyn Fn(&QueryKey) -> bool>;

/// Picks queries for methods such as `invalidate_queries`. A query must match every field you set. A key like `"todos"` also works as a filter.
#[derive(Clone, Default)]
pub struct QueryFilters {
    /// Matches keys that start with this key. Default: `None`, any key.
    pub query_key: Option<QueryKey>,
    /// Set `true` to match only the exact key. Default: `false`.
    pub exact: bool,
    /// Matches by whether a screen uses the query. Default: `QueryType::All`.
    pub query_type: QueryType,
    /// Matches only stale (`true`) or only fresh (`false`) queries. Default: `None`, both.
    pub stale: Option<bool>,
    /// Matches one fetch state. Default: `None`, any state.
    pub fetch_status: Option<FetchStatus>,
    /// Your own check on the key. Default: `None`.
    pub predicate: Option<KeyPredicate>,
}

impl QueryFilters {
    pub(crate) fn matches(&self, entry: &dyn AnyEntry) -> bool {
        self.matches_state(&entry.state())
    }

    pub(crate) fn matches_state(&self, state: &QueryState) -> bool {
        if let Some(key) = &self.query_key {
            let matched = if self.exact {
                state.key == *key
            } else {
                state.key.starts_with(key)
            };
            if !matched {
                return false;
            }
        }
        match self.query_type {
            QueryType::All => {}
            QueryType::Active if state.observers == 0 => return false,
            QueryType::Inactive if state.observers > 0 => return false,
            _ => {}
        }
        if self.stale.is_some_and(|stale| stale != state.is_stale) {
            return false;
        }
        if self
            .fetch_status
            .is_some_and(|status| status != state.fetch_status)
        {
            return false;
        }
        self.predicate.as_ref().is_none_or(|p| p(&state.key))
    }
}

impl From<&str> for QueryFilters {
    fn from(key: &str) -> Self {
        Self::from(QueryKey::from(key))
    }
}

impl From<QueryKey> for QueryFilters {
    fn from(key: QueryKey) -> Self {
        Self {
            query_key: Some(key),
            ..Self::default()
        }
    }
}

/// Picks mutations by key and status. A mutation must match every field you set.
#[derive(Clone, Default)]
pub struct MutationFilters {
    /// Matches mutation keys that start with this key. Default: `None`, any mutation.
    pub mutation_key: Option<QueryKey>,
    /// Matches one status. Default: `None`, any status.
    pub status: Option<MutationStatus>,
}

/// Returns `true` when a query state matches the filters.
pub fn match_query(filters: &QueryFilters, state: &QueryState) -> bool {
    filters.matches_state(state)
}

/// Returns `true` when a mutation state matches the filters.
pub fn match_mutation(filters: &MutationFilters, state: &MutationState) -> bool {
    filters.matches(state)
}

/// Returns the key as a JSON array string, for example for a log line.
pub fn hash_key(key: &QueryKey) -> String {
    let parts: Vec<String> = key
        .parts()
        .iter()
        .map(|part| {
            let mut escaped = String::with_capacity(part.len());
            for c in part.chars() {
                match c {
                    '"' => escaped.push_str("\\\""),
                    '\\' => escaped.push_str("\\\\"),
                    '\u{08}' => escaped.push_str("\\b"),
                    '\u{0C}' => escaped.push_str("\\f"),
                    '\n' => escaped.push_str("\\n"),
                    '\r' => escaped.push_str("\\r"),
                    '\t' => escaped.push_str("\\t"),
                    c if c < ' ' => {
                        let _ = write!(escaped, "\\u{:04x}", c as u32);
                    }
                    c => escaped.push(c),
                }
            }
            format!("\"{escaped}\"")
        })
        .collect();
    format!("[{}]", parts.join(","))
}

impl std::fmt::Debug for QueryClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("QueryClient")
    }
}

impl MutationFilters {
    pub(crate) fn matches(&self, state: &MutationState) -> bool {
        if let Some(key) = &self.mutation_key
            && !state
                .mutation_key
                .as_ref()
                .is_some_and(|k| k.starts_with(key))
        {
            return false;
        }
        self.status.is_none_or(|status| status == state.status)
    }
}

impl From<QueryKey> for MutationFilters {
    fn from(key: QueryKey) -> Self {
        Self {
            mutation_key: Some(key),
            status: None,
        }
    }
}

#[derive(Default)]
pub(crate) struct ScopeState {
    busy: bool,
    waiters: VecDeque<Waker>,
}

#[derive(Default)]
pub(crate) struct Defaults {
    pub(crate) query: QueryOptions,
    pub(crate) query_prefixes: Vec<(QueryKey, QueryOptions)>,
    pub(crate) mutation_prefixes: Vec<(QueryKey, MutationDefaults)>,
}

pub(crate) struct Store {
    pub(crate) entries: RefCell<HashMap<EntryId, Rc<dyn AnyEntry>>>,
    pub(crate) mutations: RefCell<Vec<(u64, Rc<dyn AnyMutation>)>>,
    pub(crate) scopes: RefCell<HashMap<String, ScopeState>>,
    pub(crate) online_waiters: RefCell<Vec<Waker>>,
    pub(crate) hydrated: RefCell<Vec<(QueryKey, JsonValue, u64)>>,
    pub(crate) defaults: RefCell<Defaults>,
    pub(crate) mutation_ids: Cell<u64>,
    pub(crate) resumes: Cell<u64>,
    pub(crate) query_listeners: RefCell<Vec<(u64, QueryListener)>>,
    pub(crate) mutation_listeners: RefCell<Vec<(u64, MutationListener)>>,
    pub(crate) listener_ids: Cell<u64>,
    #[cfg_attr(not(feature = "persist"), allow(dead_code))]
    pub(crate) restoring: Signal<bool>,
    pub(crate) config: RefCell<QueryClientConfig>,
    pub(crate) activity: Signal<u64>,
}

impl Default for Store {
    fn default() -> Self {
        Self {
            entries: RefCell::default(),
            mutations: RefCell::default(),
            scopes: RefCell::default(),
            online_waiters: RefCell::default(),
            hydrated: RefCell::default(),
            defaults: RefCell::default(),
            mutation_ids: Cell::new(0),
            resumes: Cell::new(0),
            query_listeners: RefCell::default(),
            mutation_listeners: RefCell::default(),
            listener_ids: Cell::new(0),
            restoring: signal(false),
            config: RefCell::default(),
            activity: signal(0),
        }
    }
}

/// Reads and changes the cache of the whole app. Get it from `query_client`.
#[derive(Clone, Copy)]
pub struct QueryClient(pub(crate) Signal<Store>);

/// Returns the app-wide `QueryClient`. Copies of it share one cache.
pub fn query_client() -> QueryClient {
    QueryClient(global::<Store>())
}

pub(crate) fn prefix_filters(prefix: impl Into<QueryKey>) -> QueryFilters {
    QueryFilters::from(prefix.into())
}

impl QueryClient {
    pub(crate) fn lookup<T: Clone + 'static>(&self, id: &EntryId) -> Option<T> {
        self.0.with_untracked(|store| {
            store
                .entries
                .borrow()
                .get(id)
                .and_then(|e| e.as_any().downcast_ref::<T>().cloned())
        })
    }

    pub(crate) fn insert(&self, id: EntryId, entry: Rc<dyn AnyEntry>) {
        let key = entry.state().key;
        self.0.with_untracked(|store| {
            store.entries.borrow_mut().insert(id, entry);
        });
        self.touch();
        self.emit_query(CacheEvent::Added(key));
    }

    pub(crate) fn is_registered(&self, uid: u64) -> bool {
        self.0
            .with_untracked(|store| store.entries.borrow().values().any(|e| e.uid() == uid))
    }

    pub(crate) fn evict_uid(&self, id: &EntryId, uid: u64) {
        let removed = self.0.with_untracked(|store| {
            let mut entries = store.entries.borrow_mut();
            match entries.get(id) {
                Some(entry) if entry.uid() == uid => entries.remove(id),
                _ => None,
            }
        });
        let key = removed.as_ref().map(|entry| entry.state().key);
        if let Some(entry) = &removed
            && let Some(key) = key.clone()
            && let Some((value, at)) = entry.dehydrate()
        {
            self.push_hydrated(key, value, at);
        }
        if let Some(entry) = removed
            && !entry.is_held()
        {
            entry.dispose();
        }
        self.touch();
        if let Some(key) = key {
            self.emit_query(CacheEvent::Removed(key));
        }
    }

    pub(crate) fn touch(&self) {
        self.0
            .with_untracked(|store| store.activity.update(|v| *v = v.wrapping_add(1)));
    }

    pub(crate) fn activity(&self) -> u64 {
        self.0.with(|store| store.activity.get())
    }

    pub(crate) fn matching(&self, filters: &QueryFilters) -> Vec<Rc<dyn AnyEntry>> {
        self.0.with_untracked(|store| {
            store
                .entries
                .borrow()
                .values()
                .filter(|e| filters.matches(e.as_ref()))
                .cloned()
                .collect()
        })
    }

    /// Marks every query whose key starts with `prefix` as out of date. Queries on screen load again.
    pub fn invalidate(&self, prefix: impl Into<QueryKey>) {
        self.invalidate_queries(prefix_filters(prefix));
    }

    /// Cancels running loads of every query whose key starts with `prefix`.
    pub fn cancel(&self, prefix: impl Into<QueryKey>) {
        self.cancel_queries(prefix_filters(prefix));
    }

    /// Removes every query whose key starts with `prefix` from the cache.
    pub fn remove(&self, prefix: impl Into<QueryKey>) {
        self.remove_queries(prefix_filters(prefix));
    }

    /// Marks matching queries as out of date. Queries on screen load again.
    pub fn invalidate_queries(&self, filters: impl Into<QueryFilters>) {
        for entry in self.matching(&filters.into()) {
            entry.invalidate();
        }
    }

    /// Cancels running loads of matching queries. Cached data stays.
    pub fn cancel_queries(&self, filters: impl Into<QueryFilters>) {
        for entry in self.matching(&filters.into()) {
            entry.cancel();
        }
    }

    /// Loads matching queries again, even when their data is fresh. Disabled queries are skipped.
    pub fn refetch_queries(&self, filters: impl Into<QueryFilters>) {
        for entry in self.matching(&filters.into()) {
            entry.refetch();
        }
    }

    /// Puts matching queries back to their first state. Queries on screen load again.
    pub fn reset_queries(&self, filters: impl Into<QueryFilters>) {
        let filters = filters.into();
        let saved = self.hydrated_matching(&filters);
        self.0.with_untracked(|store| {
            store
                .hydrated
                .borrow_mut()
                .retain(|(key, _, _)| !saved.contains(key));
        });
        for entry in self.matching(&filters) {
            entry.reset();
        }
    }

    /// Removes matching queries from the cache.
    pub fn remove_queries(&self, filters: impl Into<QueryFilters>) {
        let filters = filters.into();
        let matched = self.matching(&filters);
        let uids: Vec<u64> = matched.iter().map(|e| e.uid()).collect();
        let mut keys: Vec<QueryKey> = matched.iter().map(|e| e.state().key).collect();
        let dropped_hydrated = self.hydrated_matching(&filters);
        if matched.is_empty() && dropped_hydrated.is_empty() {
            return;
        }
        self.0.with_untracked(|store| {
            store
                .entries
                .borrow_mut()
                .retain(|_, e| !uids.contains(&e.uid()));
            if !dropped_hydrated.is_empty() {
                store
                    .hydrated
                    .borrow_mut()
                    .retain(|(key, _, _)| !dropped_hydrated.contains(key));
            }
        });
        for key in dropped_hydrated {
            if !keys.contains(&key) {
                keys.push(key);
            }
        }
        for entry in matched {
            if !entry.is_held() {
                entry.dispose();
            }
        }
        self.touch();
        for key in keys {
            self.emit_query(CacheEvent::Removed(key));
        }
    }

    fn hydrated_matching(&self, filters: &QueryFilters) -> Vec<QueryKey> {
        let hydrated_snapshot = self
            .0
            .with_untracked(|store| store.hydrated.borrow().clone());
        hydrated_snapshot
            .into_iter()
            .filter_map(|(key, _, updated_at)| {
                let state = QueryState {
                    key: key.clone(),
                    status: crate::status::Status::Success,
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
                filters.matches_state(&state).then_some(key)
            })
            .collect()
    }

    /// Empties the cache: all queries, all restored data, and all mutations.
    pub fn clear(&self) {
        self.remove_queries(QueryFilters::default());
        let removed: Vec<MutationState> = self.0.with_untracked(|store| {
            store.hydrated.borrow_mut().clear();
            store
                .mutations
                .borrow_mut()
                .drain(..)
                .map(|(_, m)| m.state())
                .collect()
        });
        self.touch();
        for state in removed {
            self.emit_mutation(MutationCacheEvent::Removed(state));
        }
    }

    /// Returns the state of the query with exactly this key.
    pub fn get_query_state(&self, key: impl Into<QueryKey>) -> Option<QueryState> {
        let key = key.into();
        self.matching(&QueryFilters {
            query_key: Some(key.clone()),
            exact: true,
            ..QueryFilters::default()
        })
        .first()
        .map(|e| e.state())
    }

    /// Returns the number of matching queries loading right now.
    pub fn is_fetching(&self, filters: impl Into<QueryFilters>) -> usize {
        self.matching(&filters.into())
            .iter()
            .filter(|e| e.state().fetch_status == FetchStatus::Fetching)
            .count()
    }

    /// Returns the number of matching mutations running right now.
    pub fn is_mutating(&self, filters: impl Into<MutationFilters>) -> usize {
        self.mutation_states(&filters.into())
            .iter()
            .filter(|s| s.status == MutationStatus::Loading)
            .count()
    }

    /// Returns a copy of the cached data. The types must match the ones the query uses. Your view does not update when the data changes.
    pub fn data<T: Clone + 'static, E: 'static>(&self, key: impl Into<QueryKey>) -> Option<T> {
        Entry::<T, E>::find(self, &key.into()).and_then(|entry| entry.data_untracked())
    }

    /// The same as `data` for queries with the error type `QueryError`.
    pub fn data_of<T: Clone + 'static>(&self, key: impl Into<QueryKey>) -> Option<T> {
        self.data::<T, QueryError>(key)
    }

    /// The same as `data`, under the name TanStack Query uses.
    pub fn get_query_data<T: Clone + 'static, E: 'static>(
        &self,
        key: impl Into<QueryKey>,
    ) -> Option<T> {
        self.data::<T, E>(key)
    }

    /// Returns the key and data of every matching query with these data and error types.
    pub fn get_queries_data<T: Clone + 'static, E: 'static>(
        &self,
        filters: impl Into<QueryFilters>,
    ) -> Vec<(QueryKey, T)> {
        self.matching(&filters.into())
            .into_iter()
            .filter_map(|entry| {
                let typed = entry.as_any().downcast_ref::<Entry<T, E>>()?;
                let data = typed.data_untracked()?;
                Some((entry.state().key, data))
            })
            .collect()
    }

    /// Runs `f` with the cached data, without copying it. A view that calls it updates when the data changes.
    ///
    /// # Panics
    ///
    /// When your function reads or changes the data of the same query.
    pub fn with_query_data<T: 'static, E: 'static, R>(
        &self,
        key: impl Into<QueryKey>,
        f: impl FnOnce(&T) -> R,
    ) -> Option<R> {
        Entry::<T, E>::find(self, &key.into())?.with_data(f)
    }

    /// Writes data to the cache and creates the query if needed. The types must match the ones the query uses.
    pub fn set_data<T: 'static, E: 'static>(&self, key: impl Into<QueryKey>, data: T) {
        let key = key.into();
        if let Some(entry) = Entry::<T, E>::find(self, &key) {
            entry.write(data, crate::now_ms(), true);
            return;
        }
        let config = self.resolve_query_config::<T, E>(&key, &QueryConfig::default());
        Entry::<T, E>::get_or_create(self, &key, &config).write(data, crate::now_ms(), true);
    }

    /// The same as `set_data` for queries with the error type `QueryError`.
    pub fn set_data_of<T: 'static>(&self, key: impl Into<QueryKey>, data: T) {
        self.set_data::<T, QueryError>(key, data);
    }

    /// The same as `set_data`, under the name TanStack Query uses.
    pub fn set_query_data<T: 'static, E: 'static>(&self, key: impl Into<QueryKey>, data: T) {
        self.set_data::<T, E>(key, data);
    }

    /// Changes the cached data with your function. Returns `false` when the query is not cached or your function returns `None`.
    ///
    /// # Panics
    ///
    /// When your function reads or changes the data of the same query.
    pub fn update_query_data<T: Clone + 'static, E: 'static>(
        &self,
        key: impl Into<QueryKey>,
        updater: impl FnOnce(Option<&T>) -> Option<T>,
    ) -> bool {
        match Entry::<T, E>::find(self, &key.into()) {
            Some(entry) => entry.update_data(updater),
            None => false,
        }
    }

    /// Changes the data of every matching query with your function. Return `None` to leave a query as it is.
    ///
    /// # Panics
    ///
    /// When your function reads or changes the data of the same query.
    pub fn set_queries_data<T: Clone + 'static, E: 'static>(
        &self,
        filters: impl Into<QueryFilters>,
        updater: impl Fn(Option<&T>) -> Option<T>,
    ) {
        for entry in self.matching(&filters.into()) {
            if let Some(typed) = entry.as_any().downcast_ref::<Entry<T, E>>() {
                typed.update_data(&updater);
            }
        }
    }

    /// Starts loading a query in the background when its data is missing or stale. It returns at once. A failed load is tried again 3 times by default.
    pub fn prefetch<T, E, F, Fut>(
        &self,
        key: impl Into<QueryKey>,
        options: QueryOptions,
        fetcher: F,
    ) where
        T: 'static,
        E: 'static,
        F: Fn(crate::QueryContext) -> Fut + 'static,
        Fut: std::future::Future<Output = Result<T, E>> + 'static,
    {
        let key = key.into();
        let config = self.resolve_query_config::<T, E>(&key, &QueryConfig::from(options));
        let entry = Entry::<T, E>::get_or_create(self, &key, &config);
        let stale = config.options.chosen_cache();
        entry.fetch_for_call(plain_fetcher(fetcher), false, stale);
    }

    /// Sets the options that every query starts from. An option that a query sets itself wins. Infinite queries do not use them.
    pub fn set_default_options(&self, options: QueryOptions) {
        self.0
            .with_untracked(|s| s.defaults.borrow_mut().query = options);
    }

    /// Returns the options that every query starts from.
    pub fn get_default_options(&self) -> QueryOptions {
        self.0.with_untracked(|s| s.defaults.borrow().query.clone())
    }

    /// Sets default options for every query whose key starts with `prefix`. Infinite queries do not use them.
    pub fn set_query_defaults(&self, prefix: impl Into<QueryKey>, options: QueryOptions) {
        let prefix = prefix.into();
        self.0.with_untracked(|s| {
            let mut defaults = s.defaults.borrow_mut();
            defaults.query_prefixes.retain(|(p, _)| *p != prefix);
            defaults.query_prefixes.push((prefix, options));
        });
    }

    /// Returns the defaults you set for exactly this prefix.
    pub fn get_query_defaults(&self, prefix: impl Into<QueryKey>) -> Option<QueryOptions> {
        let prefix = prefix.into();
        self.0.with_untracked(|s| {
            s.defaults
                .borrow()
                .query_prefixes
                .iter()
                .find(|(p, _)| *p == prefix)
                .map(|(_, o)| o.clone())
        })
    }

    /// Sets defaults for every mutation whose key starts with `prefix`.
    pub fn set_mutation_defaults(&self, prefix: impl Into<QueryKey>, defaults: MutationDefaults) {
        let prefix = prefix.into();
        self.0.with_untracked(|s| {
            let mut all = s.defaults.borrow_mut();
            all.mutation_prefixes.retain(|(p, _)| *p != prefix);
            all.mutation_prefixes.push((prefix, defaults));
        });
    }

    /// Returns the defaults you set for exactly this prefix.
    pub fn get_mutation_defaults(&self, prefix: impl Into<QueryKey>) -> Option<MutationDefaults> {
        let prefix = prefix.into();
        self.0.with_untracked(|s| {
            s.defaults
                .borrow()
                .mutation_prefixes
                .iter()
                .find(|(p, _)| *p == prefix)
                .map(|(_, d)| d.clone())
        })
    }

    pub(crate) fn resolve_query_config<T: 'static, E: 'static>(
        &self,
        key: &QueryKey,
        config: &QueryConfig<T, E>,
    ) -> QueryConfig<T, E> {
        let base = self.0.with_untracked(|s| {
            let defaults = s.defaults.borrow();
            let mut base = defaults.query.clone();
            let mut best = 0;
            for (prefix, options) in &defaults.query_prefixes {
                if key.starts_with(prefix) && prefix.parts().len() >= best {
                    best = prefix.parts().len();
                    base = options.clone().over(&defaults.query);
                }
            }
            base
        });
        let mut resolved = config.clone();
        resolved.options = config.options.clone().over(&base);
        resolved
    }

    #[cfg_attr(not(feature = "persist"), allow(dead_code))]
    pub(crate) fn push_hydrated(&self, key: QueryKey, value: JsonValue, updated_at: u64) {
        self.0.with_untracked(|s| {
            let mut hydrated = s.hydrated.borrow_mut();
            hydrated.retain(|(k, _, _)| *k != key);
            hydrated.push((key, value, updated_at));
        });
    }

    pub(crate) fn take_hydrated(&self, key: &QueryKey) -> Option<(JsonValue, u64)> {
        self.0.with_untracked(|s| {
            let mut hydrated = s.hydrated.borrow_mut();
            let index = hydrated.iter().position(|(k, _, _)| k == key)?;
            let (_, value, at) = hydrated.remove(index);
            Some((value, at))
        })
    }

    #[cfg_attr(not(feature = "persist"), allow(dead_code))]
    pub(crate) fn hydrated_pending(&self) -> Vec<(QueryKey, JsonValue, u64)> {
        self.0.with_untracked(|s| s.hydrated.borrow().clone())
    }

    #[cfg_attr(not(feature = "persist"), allow(dead_code))]
    pub(crate) fn dehydrated(&self) -> Vec<(QueryKey, JsonValue, u64)> {
        self.0.with_untracked(|s| {
            s.entries
                .borrow()
                .values()
                .filter_map(|e| {
                    let (value, at) = e.dehydrate()?;
                    Some((e.state().key, value, at))
                })
                .collect()
        })
    }

    pub(crate) fn mutation_defaults_for(&self, key: &QueryKey) -> Option<MutationDefaults> {
        self.0.with_untracked(|s| {
            let defaults = s.defaults.borrow();
            defaults
                .mutation_prefixes
                .iter()
                .filter(|(prefix, _)| key.starts_with(prefix))
                .max_by_key(|(prefix, _)| prefix.parts().len())
                .map(|(_, d)| d.clone())
        })
    }

    pub(crate) fn add_online_waiter(&self, waker: Waker) {
        self.0
            .with_untracked(|s| s.online_waiters.borrow_mut().push(waker));
    }

    /// Continues mutations that wait for a connection, even when `OnlineManager` still says offline.
    pub fn resume_paused_mutations(&self) {
        self.0
            .with_untracked(|s| s.resumes.set(s.resumes.get() + 1));
        self.wake_online_waiters();
    }

    pub(crate) fn resume_count(&self) -> u64 {
        self.0.with_untracked(|s| s.resumes.get())
    }

    pub(crate) fn wake_online_waiters(&self) {
        let waiters = self
            .0
            .with_untracked(|s| std::mem::take(&mut *s.online_waiters.borrow_mut()));
        for waker in waiters {
            waker.wake();
        }
        self.touch();
    }

    pub(crate) fn poll_scope(&self, scope: &str, waker: &Waker) -> Poll<()> {
        self.0.with_untracked(|s| {
            let mut scopes = s.scopes.borrow_mut();
            let state = scopes.entry(scope.to_owned()).or_default();
            if state.busy {
                state.waiters.push_back(waker.clone());
                Poll::Pending
            } else {
                state.busy = true;
                Poll::Ready(())
            }
        })
    }

    pub(crate) fn release_scope(&self, scope: &str) {
        let next = self.0.with_untracked(|s| {
            let mut scopes = s.scopes.borrow_mut();
            scopes.get_mut(scope).and_then(|state| {
                state.busy = false;
                state.waiters.pop_front()
            })
        });
        if let Some(waker) = next {
            waker.wake();
        }
    }

    pub(crate) fn register_mutation(&self, id: u64, mutation: Rc<dyn AnyMutation>) {
        let state = mutation.state();
        self.0
            .with_untracked(|s| s.mutations.borrow_mut().push((id, mutation)));
        self.touch();
        self.emit_mutation(MutationCacheEvent::Added(state));
    }

    pub(crate) fn unregister_mutation(&self, id: u64) {
        let removed = self.0.with_untracked(|s| {
            let mut all = s.mutations.borrow_mut();
            let state = all.iter().find(|(i, _)| *i == id).map(|(_, m)| m.state());
            all.retain(|(i, _)| *i != id);
            state
        });
        self.touch();
        if let Some(state) = removed {
            self.emit_mutation(MutationCacheEvent::Removed(state));
        }
    }

    pub(crate) fn remove_settled_mutations(&self, filters: MutationFilters) {
        let removed: Vec<MutationState> = self.0.with_untracked(|s| {
            let mut all = s.mutations.borrow_mut();
            let mut removed = Vec::new();
            all.retain(|(_, m)| {
                let state = m.state();
                let drop = filters.matches(&state) && state.status != MutationStatus::Loading;
                if drop {
                    removed.push(state);
                }
                !drop
            });
            removed
        });
        self.touch();
        for state in removed {
            self.emit_mutation(MutationCacheEvent::Removed(state));
        }
    }

    fn emit_query(&self, event: CacheEvent) {
        let listeners: Vec<QueryListener> = self.0.with_untracked(|s| {
            s.query_listeners
                .borrow()
                .iter()
                .map(|(_, f)| f.clone())
                .collect()
        });
        for listener in listeners {
            listener(&event);
        }
    }

    fn emit_mutation(&self, event: MutationCacheEvent) {
        let listeners: Vec<MutationListener> = self.0.with_untracked(|s| {
            s.mutation_listeners
                .borrow()
                .iter()
                .map(|(_, f)| f.clone())
                .collect()
        });
        for listener in listeners {
            listener(&event);
        }
    }

    pub(crate) fn add_query_listener(&self, f: Rc<dyn Fn(&CacheEvent)>) -> u64 {
        self.0.with_untracked(|s| {
            let id = s.listener_ids.get() + 1;
            s.listener_ids.set(id);
            s.query_listeners.borrow_mut().push((id, f));
            id
        })
    }

    pub(crate) fn remove_query_listener(&self, id: u64) {
        self.0
            .with_untracked(|s| s.query_listeners.borrow_mut().retain(|(i, _)| *i != id));
    }

    pub(crate) fn add_mutation_listener(&self, f: Rc<dyn Fn(&MutationCacheEvent)>) -> u64 {
        self.0.with_untracked(|s| {
            let id = s.listener_ids.get() + 1;
            s.listener_ids.set(id);
            s.mutation_listeners.borrow_mut().push((id, f));
            id
        })
    }

    pub(crate) fn remove_mutation_listener(&self, id: u64) {
        self.0
            .with_untracked(|s| s.mutation_listeners.borrow_mut().retain(|(i, _)| *i != id));
    }

    pub(crate) fn notify_query(&self, state: &QueryState, success: bool) {
        let callbacks = self
            .0
            .with_untracked(|s| s.config.borrow().query_cache.clone());
        if success {
            if let Some(f) = &callbacks.on_success {
                f(state);
            }
        } else if let Some(f) = &callbacks.on_error {
            f(state);
        }
        if let Some(f) = &callbacks.on_settled {
            f(state);
        }
    }

    pub(crate) fn notify_mutation(&self, state: &MutationState, event: MutationEvent) {
        let callbacks = self
            .0
            .with_untracked(|s| s.config.borrow().mutation_cache.clone());
        let callback = match event {
            MutationEvent::Mutate => &callbacks.on_mutate,
            MutationEvent::Success => &callbacks.on_success,
            MutationEvent::Error => &callbacks.on_error,
            MutationEvent::Settled => &callbacks.on_settled,
        };
        if let Some(f) = callback {
            f(state);
        }
    }

    /// Sets the app-wide callbacks. It replaces the ones you set before.
    pub fn set_config(&self, config: QueryClientConfig) {
        self.0.with_untracked(|s| *s.config.borrow_mut() = config);
    }

    /// Returns the list of cached queries.
    pub fn get_query_cache(&self) -> QueryCache {
        QueryCache::new(*self)
    }

    /// Returns the list of tracked mutations.
    pub fn get_mutation_cache(&self) -> MutationCache {
        MutationCache::new(*self)
    }

    #[cfg_attr(not(feature = "persist"), allow(dead_code))]
    pub(crate) fn restoring(&self) -> Signal<bool> {
        self.0.with_untracked(|s| s.restoring)
    }

    /// Returns the state of every matching query.
    pub fn query_states(&self, filters: impl Into<QueryFilters>) -> Vec<QueryState> {
        let filters = filters.into();
        self.matching(&filters).iter().map(|e| e.state()).collect()
    }

    pub(crate) fn next_mutation_id(&self) -> u64 {
        self.0.with_untracked(|s| {
            let id = s.mutation_ids.get() + 1;
            s.mutation_ids.set(id);
            id
        })
    }

    /// Returns the state of every matching mutation, oldest first.
    pub fn mutation_states(&self, filters: &MutationFilters) -> Vec<MutationState> {
        let mut states: Vec<MutationState> = self.0.with_untracked(|s| {
            s.mutations
                .borrow()
                .iter()
                .map(|(_, m)| m.state())
                .filter(|state| filters.matches(state))
                .collect()
        });
        states.sort_by_key(|s| s.submitted_at);
        states
    }
}
