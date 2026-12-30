use std::future::Future;
use std::rc::Rc;

use gpui_query::QueryKey;
use nsh_core::prelude::*;

use crate::client::{MutationFilters, QueryFilters, query_client};
use crate::mutation::MutationState;
use crate::options::{QueryContext, QueryOptions};
use crate::query::{Query, use_query_with};

/// Runs a list of queries that share one fetcher and returns them in the same order. The list cannot change after the call.
pub fn use_queries<T, E, K, F, Fut>(queries: Vec<(K, QueryOptions)>, fetcher: F) -> Vec<Query<T, E>>
where
    K: Into<QueryKey>,
    T: 'static,
    E: 'static,
    F: Fn(QueryContext) -> Fut + 'static,
    Fut: Future<Output = Result<T, E>> + 'static,
{
    let fetcher = Rc::new(fetcher);
    queries
        .into_iter()
        .map(|(key, options)| {
            let fetcher = fetcher.clone();
            use_query_with(key, options, move |context| (fetcher)(context))
        })
        .collect()
}

/// Runs a list of queries and turns all results into one value, such as a total. The list cannot change after the call.
pub fn use_queries_combined<T, E, K, F, Fut, R>(
    queries: Vec<(K, QueryOptions)>,
    fetcher: F,
    combine: impl Fn(&[Query<T, E>]) -> R + 'static,
) -> Memo<R>
where
    K: Into<QueryKey>,
    T: 'static,
    E: 'static,
    F: Fn(QueryContext) -> Fut + 'static,
    Fut: Future<Output = Result<T, E>> + 'static,
    R: PartialEq + 'static,
{
    let handles = use_queries(queries, fetcher);
    computed(move || combine(&handles))
}

/// Loads a query and returns only the part you select. The view updates only when that part changes.
pub fn use_query_select<T, E, U, F, Fut>(
    key: impl Into<QueryKey>,
    options: QueryOptions,
    fetcher: F,
    select: impl Fn(&T) -> U + 'static,
) -> Memo<Option<U>>
where
    T: 'static,
    E: 'static,
    U: PartialEq + 'static,
    F: Fn(QueryContext) -> Fut + 'static,
    Fut: Future<Output = Result<T, E>> + 'static,
{
    use_query_with(key, options, fetcher).select(select)
}

/// Starts loading a query before a screen needs it. It returns nothing and does not report errors. A failed load is tried again 3 times by default.
pub fn use_prefetch_query<T, E, F, Fut>(key: impl Into<QueryKey>, options: QueryOptions, fetcher: F)
where
    T: 'static,
    E: 'static,
    F: Fn(QueryContext) -> Fut + 'static,
    Fut: Future<Output = Result<T, E>> + 'static,
{
    query_client().prefetch(key, options, fetcher);
}

/// Starts loading the first page of an infinite query before a screen needs it. A failed load is tried again 3 times by default.
pub fn use_prefetch_infinite_query<P, T, E, F, Fut>(
    key: impl Into<QueryKey>,
    options: crate::infinite::InfiniteQueryOptions<P, T>,
    fetch_page: F,
) where
    P: Clone + 'static,
    T: 'static,
    E: 'static,
    F: Fn(P, QueryContext) -> Fut + 'static,
    Fut: Future<Output = Result<T, E>> + 'static,
{
    query_client().prefetch_infinite_query(key, options, fetch_page);
}

/// Returns the number of matching queries loading right now. Use it for an app-wide loading sign.
pub fn use_is_fetching(filters: impl Into<QueryFilters>) -> Memo<usize> {
    let filters = filters.into();
    let client = query_client();
    computed(move || {
        client.activity();
        client.is_fetching(filters.clone())
    })
}

/// Returns the number of matching mutations running right now.
pub fn use_is_mutating(filters: impl Into<MutationFilters>) -> Memo<usize> {
    let filters = filters.into();
    let client = query_client();
    computed(move || {
        client.activity();
        client.is_mutating(filters.clone())
    })
}

/// Returns one value for every matching mutation. Use it to show a pending change on another screen.
pub fn use_mutation_state<R>(
    filters: impl Into<MutationFilters>,
    select: impl Fn(&MutationState) -> R + 'static,
) -> Memo<Vec<R>>
where
    R: PartialEq + 'static,
{
    let filters = filters.into();
    let client = query_client();
    computed(move || {
        client.activity();
        client
            .mutation_states(&filters)
            .iter()
            .map(&select)
            .collect()
    })
}

/// Restarts failed queries. Get it from `use_query_error_reset_boundary`.
#[derive(Clone, Copy)]
pub struct QueryErrorResetBoundary {
    client: crate::client::QueryClient,
}

impl QueryErrorResetBoundary {
    /// Loads every failed query again. Call it before you reset the error view.
    pub fn reset(&self) {
        let failed: Vec<QueryKey> = self
            .client
            .query_states(QueryFilters::default())
            .into_iter()
            .filter(|state| state.status == crate::status::Status::Error)
            .map(|state| state.key)
            .collect();
        for key in failed {
            self.client.refetch_queries(QueryFilters {
                query_key: Some(key),
                exact: true,
                ..QueryFilters::default()
            });
        }
    }
}

/// Returns the control that a "Try again" button uses after `throw_on_error`.
pub fn use_query_error_reset_boundary() -> QueryErrorResetBoundary {
    QueryErrorResetBoundary {
        client: query_client(),
    }
}
