use std::rc::Rc;

use gpui_query::QueryKey;

use crate::client::{MutationFilters, QueryClient, QueryFilters, QueryState};
use crate::mutation::MutationState;

/// What a `QueryCache` listener receives.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CacheEvent {
    /// A query with this key was added.
    Added(QueryKey),
    /// The query with this key was removed.
    Removed(QueryKey),
}

/// What a `MutationCache` listener receives.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum MutationCacheEvent {
    /// A mutation was added.
    Added(MutationState),
    /// A mutation was removed.
    Removed(MutationState),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MutationEvent {
    Mutate,
    Success,
    Error,
    Settled,
}

pub(crate) type QueryCallback = Rc<dyn Fn(&QueryState)>;

pub(crate) type QueryListener = Rc<dyn Fn(&CacheEvent)>;

pub(crate) type MutationListener = Rc<dyn Fn(&MutationCacheEvent)>;
pub(crate) type MutationCallback = Rc<dyn Fn(&MutationState)>;

/// Functions that run after any query in the app loads or fails. They do not run for infinite queries.
#[derive(Clone, Default)]
#[non_exhaustive]
pub struct QueryCacheCallbacks {
    /// Runs after a query fails. Default: `None`.
    pub on_error: Option<QueryCallback>,
    /// Runs after a query loads. Default: `None`.
    pub on_success: Option<QueryCallback>,
    /// Runs after a query loads or fails. Default: `None`.
    pub on_settled: Option<QueryCallback>,
}

impl QueryCacheCallbacks {
    /// Creates an empty set of callbacks.
    pub fn new() -> Self {
        Self::default()
    }

    /// Runs `f` after a query fails, once all retries are used. Default: none.
    pub fn on_error(mut self, f: impl Fn(&QueryState) + 'static) -> Self {
        self.on_error = Some(Rc::new(f));
        self
    }

    /// Runs `f` after a query loads. Default: none.
    pub fn on_success(mut self, f: impl Fn(&QueryState) + 'static) -> Self {
        self.on_success = Some(Rc::new(f));
        self
    }

    /// Runs `f` after a query loads or fails. Default: none.
    pub fn on_settled(mut self, f: impl Fn(&QueryState) + 'static) -> Self {
        self.on_settled = Some(Rc::new(f));
        self
    }
}

/// Functions that run for every mutation in the app.
#[derive(Clone, Default)]
#[non_exhaustive]
pub struct MutationCacheCallbacks {
    /// Runs when a mutation starts. Default: `None`.
    pub on_mutate: Option<MutationCallback>,
    /// Runs after a mutation fails. Default: `None`.
    pub on_error: Option<MutationCallback>,
    /// Runs after a mutation succeeds. Default: `None`.
    pub on_success: Option<MutationCallback>,
    /// Runs after a mutation succeeds or fails. Default: `None`.
    pub on_settled: Option<MutationCallback>,
}

impl MutationCacheCallbacks {
    /// Creates an empty set of callbacks.
    pub fn new() -> Self {
        Self::default()
    }

    /// Runs `f` when a mutation starts. Default: none.
    pub fn on_mutate(mut self, f: impl Fn(&MutationState) + 'static) -> Self {
        self.on_mutate = Some(Rc::new(f));
        self
    }

    /// Runs `f` after a mutation fails, once all retries are used. Default: none.
    pub fn on_error(mut self, f: impl Fn(&MutationState) + 'static) -> Self {
        self.on_error = Some(Rc::new(f));
        self
    }

    /// Runs `f` after a mutation succeeds. Default: none.
    pub fn on_success(mut self, f: impl Fn(&MutationState) + 'static) -> Self {
        self.on_success = Some(Rc::new(f));
        self
    }

    /// Runs `f` after a mutation succeeds or fails. Default: none.
    pub fn on_settled(mut self, f: impl Fn(&MutationState) + 'static) -> Self {
        self.on_settled = Some(Rc::new(f));
        self
    }
}

/// App-wide callbacks. Pass it to `QueryClient::set_config`.
#[derive(Clone, Default)]
#[non_exhaustive]
pub struct QueryClientConfig {
    /// Callbacks for all queries. Default: empty.
    pub query_cache: QueryCacheCallbacks,
    /// Callbacks for all mutations. Default: empty.
    pub mutation_cache: MutationCacheCallbacks,
}

impl QueryClientConfig {
    /// Creates a config without callbacks.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the callbacks for all queries. Default: empty.
    pub fn query_cache(mut self, callbacks: QueryCacheCallbacks) -> Self {
        self.query_cache = callbacks;
        self
    }

    /// Sets the callbacks for all mutations. Default: empty.
    pub fn mutation_cache(mut self, callbacks: MutationCacheCallbacks) -> Self {
        self.mutation_cache = callbacks;
        self
    }
}

/// What `subscribe` returns. Call `stop` on it to stop listening.
#[must_use = "a subscription runs until it is stopped"]
pub struct CacheSubscription {
    client: QueryClient,
    id: u64,
    query: bool,
}

impl CacheSubscription {
    /// Stops listening.
    pub fn stop(self) {
        if self.query {
            self.client.remove_query_listener(self.id);
        } else {
            self.client.remove_mutation_listener(self.id);
        }
    }
}

/// The list of cached queries. Get it from `QueryClient::get_query_cache`.
#[derive(Clone, Copy)]
pub struct QueryCache {
    client: QueryClient,
}

impl QueryCache {
    pub(crate) fn new(client: QueryClient) -> Self {
        Self { client }
    }

    /// Returns the state of the query with exactly this key.
    pub fn find(&self, key: impl Into<QueryKey>) -> Option<QueryState> {
        self.client.get_query_state(key)
    }

    /// Returns the state of every matching query.
    pub fn find_all(&self, filters: impl Into<QueryFilters>) -> Vec<QueryState> {
        self.client.query_states(filters)
    }

    /// Returns the state of every cached query.
    pub fn get_all(&self) -> Vec<QueryState> {
        self.client.query_states(QueryFilters::default())
    }

    /// Runs `f` each time a query is added or removed. Keep the result to stop later.
    pub fn subscribe(&self, f: impl Fn(&CacheEvent) + 'static) -> CacheSubscription {
        CacheSubscription {
            client: self.client,
            id: self.client.add_query_listener(Rc::new(f)),
            query: true,
        }
    }

    /// Removes every query and all restored data that is not used yet.
    pub fn clear(&self) {
        self.client.remove_queries(QueryFilters::default());
    }

    /// Removes the query with exactly this key.
    pub fn remove(&self, key: impl Into<QueryKey>) {
        self.client.remove_queries(QueryFilters {
            query_key: Some(key.into()),
            exact: true,
            ..QueryFilters::default()
        });
    }
}

/// The list of tracked mutations. Get it from `QueryClient::get_mutation_cache`.
#[derive(Clone, Copy)]
pub struct MutationCache {
    client: QueryClient,
}

impl MutationCache {
    pub(crate) fn new(client: QueryClient) -> Self {
        Self { client }
    }

    /// Returns the oldest matching mutation.
    pub fn find(&self, filters: impl Into<MutationFilters>) -> Option<MutationState> {
        self.client
            .mutation_states(&filters.into())
            .into_iter()
            .next()
    }

    /// Returns every matching mutation, oldest first.
    pub fn find_all(&self, filters: impl Into<MutationFilters>) -> Vec<MutationState> {
        self.client.mutation_states(&filters.into())
    }

    /// Returns every tracked mutation, oldest first.
    pub fn get_all(&self) -> Vec<MutationState> {
        self.client.mutation_states(&MutationFilters::default())
    }

    /// Runs `f` each time a mutation is added or removed. Keep the result to stop later.
    pub fn subscribe(&self, f: impl Fn(&MutationCacheEvent) + 'static) -> CacheSubscription {
        CacheSubscription {
            client: self.client,
            id: self.client.add_mutation_listener(Rc::new(f)),
            query: false,
        }
    }

    /// Removes every mutation that is not running.
    pub fn clear(&self) {
        self.client
            .remove_settled_mutations(MutationFilters::default());
    }

    /// Removes every matching mutation that is not running.
    pub fn remove(&self, filters: impl Into<MutationFilters>) {
        self.client.remove_settled_mutations(filters.into());
    }
}
