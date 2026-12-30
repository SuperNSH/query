use gpui_query::{MutationStatus, QueryStatus};
use nsh_core::prelude::*;

use crate::client::{QueryClient, QueryFilters, query_client};

/// One query in the debug report.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct QueryDiagnostic {
    /// The key as one string, with parts joined by `::`.
    pub key: String,
    /// The detailed state of the query.
    pub status: QueryStatus,
    /// How long its data stays fresh, as readable text.
    pub cache_policy: String,
    /// Milliseconds since the last load ended, even if it failed, or since you last wrote data with the client. `None` before that, and after `invalidate` or a reset. For an infinite query, only a successful load restarts it, and `invalidate` does not clear it.
    pub cache_age_ms: Option<u64>,
    /// How often a load found cached data it could use.
    pub cache_hits: u64,
    /// How many retries ran since the last successful load. A success sets it back to `0`.
    pub retry_count: u32,
}

/// One mutation in the debug report.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct MutationDiagnostic {
    /// The mutation key as one string, if you set one.
    pub key: Option<String>,
    /// The state of the mutation.
    pub status: MutationStatus,
    /// How many retries the current or last run made. After a failed run, it is one higher, because it also counts the last attempt.
    pub retry_count: u32,
}

/// A list of everything in the cache, for a debug screen.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct ClientDiagnostic {
    /// How many queries are cached.
    pub query_count: usize,
    /// How many mutations are tracked.
    pub mutation_count: usize,
    /// Every query, sorted by key.
    pub queries: Vec<QueryDiagnostic>,
    /// Every tracked mutation.
    pub mutations: Vec<MutationDiagnostic>,
}

impl QueryClient {
    /// Returns a report of all queries and mutations right now. For a live report, use `use_diagnostics`.
    pub fn diagnostics(&self) -> ClientDiagnostic {
        let now = crate::now_ms();
        let mut queries: Vec<QueryDiagnostic> = self
            .matching(&QueryFilters::default())
            .iter()
            .map(|entry| entry.diagnostic(now))
            .collect();
        queries.sort_by(|a, b| a.key.cmp(&b.key));
        let mutations: Vec<MutationDiagnostic> = self.0.with_untracked(|store| {
            store
                .mutations
                .borrow()
                .iter()
                .map(|(_, mutation)| mutation.diagnostic())
                .collect()
        });
        ClientDiagnostic {
            query_count: queries.len(),
            mutation_count: mutations.len(),
            queries,
            mutations,
        }
    }
}

/// Returns a live `ClientDiagnostic` that updates when the cache changes. Use it to build a debug screen.
pub fn use_diagnostics() -> Memo<ClientDiagnostic> {
    let client = query_client();
    computed(move || {
        client.activity();
        client.diagnostics()
    })
}
