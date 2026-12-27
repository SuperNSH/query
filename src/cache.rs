use std::rc::Rc;

use gpui_query::QueryKey;

use crate::client::{MutationFilters, QueryClient, QueryFilters, QueryState};
use crate::mutation::MutationState;

/// Emitted when a query entry is added to or removed from the cache.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CacheEvent {
    Added(QueryKey),
    Removed(QueryKey),
}

/// Emitted when a mutation is added to or removed from the cache.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum MutationCacheEvent {
    Added(MutationState),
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

/// Global lifecycle callbacks invoked when queries settle.
#[derive(Clone, Default)]
#[non_exhaustive]
pub struct QueryCacheCallbacks {
    pub on_error: Option<QueryCallback>,
    pub on_success: Option<QueryCallback>,
    pub on_settled: Option<QueryCallback>,
}

impl QueryCacheCallbacks {
    /// Creates an empty set of query cache callbacks.
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a callback invoked after a query fails.
    pub fn on_error(mut self, f: impl Fn(&QueryState) + 'static) -> Self {
        self.on_error = Some(Rc::new(f));
        self
    }

    /// Registers a callback invoked after a query succeeds.
    pub fn on_success(mut self, f: impl Fn(&QueryState) + 'static) -> Self {
        self.on_success = Some(Rc::new(f));
        self
    }

    /// Registers a callback invoked after a query succeeds or fails.
    pub fn on_settled(mut self, f: impl Fn(&QueryState) + 'static) -> Self {
        self.on_settled = Some(Rc::new(f));
        self
    }
}

/// Global lifecycle callbacks invoked across mutation execution.
#[derive(Clone, Default)]
#[non_exhaustive]
pub struct MutationCacheCallbacks {
    pub on_mutate: Option<MutationCallback>,
    pub on_error: Option<MutationCallback>,
    pub on_success: Option<MutationCallback>,
    pub on_settled: Option<MutationCallback>,
}

impl MutationCacheCallbacks {
    /// Creates an empty set of mutation cache callbacks.
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a callback invoked when a mutation starts.
    pub fn on_mutate(mut self, f: impl Fn(&MutationState) + 'static) -> Self {
        self.on_mutate = Some(Rc::new(f));
        self
    }

    /// Registers a callback invoked after a mutation fails.
    pub fn on_error(mut self, f: impl Fn(&MutationState) + 'static) -> Self {
        self.on_error = Some(Rc::new(f));
        self
    }

    /// Registers a callback invoked after a mutation succeeds.
    pub fn on_success(mut self, f: impl Fn(&MutationState) + 'static) -> Self {
        self.on_success = Some(Rc::new(f));
        self
    }

    /// Registers a callback invoked after a mutation succeeds or fails.
    pub fn on_settled(mut self, f: impl Fn(&MutationState) + 'static) -> Self {
        self.on_settled = Some(Rc::new(f));
        self
    }
}

/// Configuration holding global query and mutation cache callbacks.
#[derive(Clone, Default)]
#[non_exhaustive]
pub struct QueryClientConfig {
    pub query_cache: QueryCacheCallbacks,
    pub mutation_cache: MutationCacheCallbacks,
}

impl QueryClientConfig {
    /// Creates a default [`QueryClientConfig`] with no callbacks.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the global query cache callbacks.
    pub fn query_cache(mut self, callbacks: QueryCacheCallbacks) -> Self {
        self.query_cache = callbacks;
        self
    }

    /// Sets the global mutation cache callbacks.
    pub fn mutation_cache(mut self, callbacks: MutationCacheCallbacks) -> Self {
        self.mutation_cache = callbacks;
        self
    }
}

/// Handle for an active cache event subscription.
#[must_use = "a subscription runs until it is stopped"]
pub struct CacheSubscription {
    client: QueryClient,
    id: u64,
    query: bool,
}

impl CacheSubscription {
    /// Unregisters this listener from the cache.
    pub fn stop(self) {
        if self.query {
            self.client.remove_query_listener(self.id);
        } else {
            self.client.remove_mutation_listener(self.id);
        }
    }
}

/// View over cached query entries managed by a [`QueryClient`].
#[derive(Clone, Copy)]
pub struct QueryCache {
    client: QueryClient,
}

impl QueryCache {
    pub(crate) fn new(client: QueryClient) -> Self {
        Self { client }
    }

    /// Returns the state of the query matching `key` exactly.
    pub fn find(&self, key: impl Into<QueryKey>) -> Option<QueryState> {
        self.client.get_query_state(key)
    }

    /// Returns states for all queries matching `filters`.
    pub fn find_all(&self, filters: impl Into<QueryFilters>) -> Vec<QueryState> {
        self.client.query_states(filters)
    }

    /// Returns states for all queries in the cache.
    pub fn get_all(&self) -> Vec<QueryState> {
        self.client.query_states(QueryFilters::default())
    }

    /// Subscribes to query cache addition and removal events.
    pub fn subscribe(&self, f: impl Fn(&CacheEvent) + 'static) -> CacheSubscription {
        CacheSubscription {
            client: self.client,
            id: self.client.add_query_listener(Rc::new(f)),
            query: true,
        }
    }

    /// Removes all queries and pending hydrated entries from the cache.
    pub fn clear(&self) {
        self.client.remove_queries(QueryFilters::default());
    }

    /// Removes the query matching `key` exactly.
    pub fn remove(&self, key: impl Into<QueryKey>) {
        self.client.remove_queries(QueryFilters {
            query_key: Some(key.into()),
            exact: true,
            ..QueryFilters::default()
        });
    }
}

/// View over tracked mutations managed by a [`QueryClient`].
#[derive(Clone, Copy)]
pub struct MutationCache {
    client: QueryClient,
}

impl MutationCache {
    pub(crate) fn new(client: QueryClient) -> Self {
        Self { client }
    }

    /// Returns the earliest-submitted mutation matching `filters`.
    pub fn find(&self, filters: impl Into<MutationFilters>) -> Option<MutationState> {
        self.client
            .mutation_states(&filters.into())
            .into_iter()
            .next()
    }

    /// Returns all mutations matching `filters`, sorted by `submitted_at`.
    pub fn find_all(&self, filters: impl Into<MutationFilters>) -> Vec<MutationState> {
        self.client.mutation_states(&filters.into())
    }

    /// Returns all tracked mutations sorted by `submitted_at`.
    pub fn get_all(&self) -> Vec<MutationState> {
        self.client.mutation_states(&MutationFilters::default())
    }

    /// Subscribes to mutation cache addition and removal events.
    pub fn subscribe(&self, f: impl Fn(&MutationCacheEvent) + 'static) -> CacheSubscription {
        CacheSubscription {
            client: self.client,
            id: self.client.add_mutation_listener(Rc::new(f)),
            query: false,
        }
    }

    /// Removes all non-loading mutations from the cache.
    pub fn clear(&self) {
        self.client
            .remove_settled_mutations(MutationFilters::default());
    }

    /// Removes non-loading mutations matching `filters`.
    pub fn remove(&self, filters: impl Into<MutationFilters>) {
        self.client.remove_settled_mutations(filters.into());
    }
}
