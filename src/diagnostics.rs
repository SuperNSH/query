use gpui_query::{MutationStatus, QueryStatus};
use nsh_core::prelude::*;

use crate::client::{QueryClient, QueryFilters, query_client};

/// Snapshot of a single cached query's diagnostic metadata.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct QueryDiagnostic {
    pub key: String,
    pub status: QueryStatus,
    pub cache_policy: String,
    pub cache_age_ms: Option<u64>,
    pub cache_hits: u64,
    pub retry_count: u32,
}

/// Snapshot of a single mutation's diagnostic metadata.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct MutationDiagnostic {
    pub key: Option<String>,
    pub status: MutationStatus,
    pub retry_count: u32,
}

/// Aggregate snapshot of all queries and mutations in a client.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct ClientDiagnostic {
    pub query_count: usize,
    pub mutation_count: usize,
    pub queries: Vec<QueryDiagnostic>,
    pub mutations: Vec<MutationDiagnostic>,
}

impl QueryClient {
    /// Collects a diagnostic snapshot of all queries (sorted by key) and mutations.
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

/// Subscribes to live [`ClientDiagnostic`] snapshots for the global client.
pub fn use_diagnostics() -> Memo<ClientDiagnostic> {
    let client = query_client();
    computed(move || {
        client.activity();
        client.diagnostics()
    })
}
