use std::time::Duration;
use nsh_query::{QueryOptions, use_query_with};

pub fn todos_query() -> nsh_query::Query<Vec<String>, String> {
    use_query_with(
        ["todos"],
        QueryOptions::default().stale_time(Duration::from_secs(30)),
        |_ctx| async { Ok(vec!["Ship multi-repo docs".to_string()]) },
    )
}
