use nsh_core::storage::Storage;
use nsh_query::{QueryFilters, query_client};

use crate::cache::CACHE_KEY;

pub fn sign_out() {
    let client = query_client();
    client.cancel_queries(QueryFilters::default());
    client.clear();
    Storage::remove_item(CACHE_KEY);
}
