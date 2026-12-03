use std::rc::Rc;

use gpui_query::QueryKey;

use crate::client::{MutationFilters, QueryClient, QueryFilters, QueryState};
use crate::mutation::MutationState;

#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CacheEvent {
    Added(QueryKey),
    Removed(QueryKey),
}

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

#[derive(Clone, Default)]
#[non_exhaustive]
pub struct QueryCacheCallbacks {
    pub on_error: Option<QueryCallback>,
    pub on_success: Option<QueryCallback>,
    pub on_settled: Option<QueryCallback>,
}

impl QueryCacheCallbacks {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn on_error(mut self, f: impl Fn(&QueryState) + 'static) -> Self {
        self.on_error = Some(Rc::new(f));
        self
    }

    pub fn on_success(mut self, f: impl Fn(&QueryState) + 'static) -> Self {
        self.on_success = Some(Rc::new(f));
        self
    }

    pub fn on_settled(mut self, f: impl Fn(&QueryState) + 'static) -> Self {
        self.on_settled = Some(Rc::new(f));
        self
    }
}

#[derive(Clone, Default)]
#[non_exhaustive]
pub struct MutationCacheCallbacks {
    pub on_mutate: Option<MutationCallback>,
    pub on_error: Option<MutationCallback>,
    pub on_success: Option<MutationCallback>,
    pub on_settled: Option<MutationCallback>,
}

impl MutationCacheCallbacks {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn on_mutate(mut self, f: impl Fn(&MutationState) + 'static) -> Self {
        self.on_mutate = Some(Rc::new(f));
        self
    }

    pub fn on_error(mut self, f: impl Fn(&MutationState) + 'static) -> Self {
        self.on_error = Some(Rc::new(f));
        self
    }

    pub fn on_success(mut self, f: impl Fn(&MutationState) + 'static) -> Self {
        self.on_success = Some(Rc::new(f));
        self
    }

    pub fn on_settled(mut self, f: impl Fn(&MutationState) + 'static) -> Self {
        self.on_settled = Some(Rc::new(f));
        self
    }
}

#[derive(Clone, Default)]
#[non_exhaustive]
pub struct QueryClientConfig {
    pub query_cache: QueryCacheCallbacks,
    pub mutation_cache: MutationCacheCallbacks,
}

impl QueryClientConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn query_cache(mut self, callbacks: QueryCacheCallbacks) -> Self {
        self.query_cache = callbacks;
        self
    }

    pub fn mutation_cache(mut self, callbacks: MutationCacheCallbacks) -> Self {
        self.mutation_cache = callbacks;
        self
    }
}

#[must_use = "a subscription runs until it is stopped"]
pub struct CacheSubscription {
    client: QueryClient,
    id: u64,
    query: bool,
}

impl CacheSubscription {
    pub fn stop(self) {
        if self.query {
            self.client.remove_query_listener(self.id);
        } else {
            self.client.remove_mutation_listener(self.id);
        }
    }
}

#[derive(Clone, Copy)]
pub struct QueryCache {
    client: QueryClient,
}

impl QueryCache {
    pub(crate) fn new(client: QueryClient) -> Self {
        Self { client }
    }

    pub fn find(&self, key: impl Into<QueryKey>) -> Option<QueryState> {
        self.client.get_query_state(key)
    }

    pub fn find_all(&self, filters: impl Into<QueryFilters>) -> Vec<QueryState> {
        self.client.query_states(filters)
    }

    pub fn get_all(&self) -> Vec<QueryState> {
        self.client.query_states(QueryFilters::default())
    }

    pub fn subscribe(&self, f: impl Fn(&CacheEvent) + 'static) -> CacheSubscription {
        CacheSubscription {
            client: self.client,
            id: self.client.add_query_listener(Rc::new(f)),
            query: true,
        }
    }

    pub fn clear(&self) {
        self.client.remove_queries(QueryFilters::default());
    }

    pub fn remove(&self, key: impl Into<QueryKey>) {
        self.client.remove_queries(QueryFilters {
            query_key: Some(key.into()),
            exact: true,
            ..QueryFilters::default()
        });
    }
}

#[derive(Clone, Copy)]
pub struct MutationCache {
    client: QueryClient,
}

impl MutationCache {
    pub(crate) fn new(client: QueryClient) -> Self {
        Self { client }
    }

    pub fn find(&self, filters: impl Into<MutationFilters>) -> Option<MutationState> {
        self.client
            .mutation_states(&filters.into())
            .into_iter()
            .next()
    }

    pub fn find_all(&self, filters: impl Into<MutationFilters>) -> Vec<MutationState> {
        self.client.mutation_states(&filters.into())
    }

    pub fn get_all(&self) -> Vec<MutationState> {
        self.client.mutation_states(&MutationFilters::default())
    }

    pub fn subscribe(&self, f: impl Fn(&MutationCacheEvent) + 'static) -> CacheSubscription {
        CacheSubscription {
            client: self.client,
            id: self.client.add_mutation_listener(Rc::new(f)),
            query: false,
        }
    }

    pub fn clear(&self) {
        self.client
            .remove_settled_mutations(MutationFilters::default());
    }

    pub fn remove(&self, filters: impl Into<MutationFilters>) {
        self.client.remove_settled_mutations(filters.into());
    }
}
