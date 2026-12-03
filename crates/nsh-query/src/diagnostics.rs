use gpui_query::{MutationStatus, QueryStatus};
use nsh_core::prelude::*;

use crate::client::{QueryClient, QueryFilters, query_client};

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

#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct MutationDiagnostic {
    pub key: Option<String>,
    pub status: MutationStatus,
    pub retry_count: u32,
}

#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct ClientDiagnostic {
    pub query_count: usize,
    pub mutation_count: usize,
    pub queries: Vec<QueryDiagnostic>,
    pub mutations: Vec<MutationDiagnostic>,
}

impl QueryClient {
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

pub fn use_diagnostics() -> Memo<ClientDiagnostic> {
    let client = query_client();
    computed(move || {
        client.activity();
        client.diagnostics()
    })
}
