---
title: HTTP Caching (Rust)
summary: Use the optional http-cache Cargo feature to feed HTTP cache semantics into Rust queries.
---

After this page, you can enable the `http-cache` Cargo feature and wrap an HTTP backend in `HttpCache` inside a Rust query fetcher.

This feature is Rust-only. TSX apps rely on `QueryClient` caching and HTTP client headers directly.

## Enable the feature

```toml
[dependencies]
nsh-query = { version = "0.5", features = ["http-cache"] }
```

This adds `gpui-query-http` (`0.1`) and re-exports `HttpBackend` and `HttpCache` from the crate root.

## Implement `HttpBackend` and use `HttpCache`

<!-- sample: examples/docs-rust/src/guide_http_cache.rs -->
```rust
use std::fmt;
use std::rc::Rc;

use bytes::Bytes;
use gpui_query_http::{BackendResponse, Conditionals};
use nsh_core::prelude::*;
use nsh_query::{HttpBackend, HttpCache, QueryOptions, use_query_with};

struct FakeBackend;

#[derive(Debug)]
struct FakeError;

impl fmt::Display for FakeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("backend failed")
    }
}

impl std::error::Error for FakeError {}

impl HttpBackend for FakeBackend {
    type Error = FakeError;

    async fn fetch(
        &self,
        _url: &str,
        _conditionals: Conditionals,
    ) -> Result<BackendResponse, FakeError> {
        Ok(BackendResponse {
            status: 200,
            headers: Default::default(),
            body: Bytes::from_static(b"cached response"),
        })
    }
}

#[component]
pub fn HttpCachedText() -> impl IntoElement {
    let cache = Rc::new(HttpCache::new(FakeBackend));
    let body =
        use_query_with::<String, String, _, _>("http-body", QueryOptions::new(), move |_| {
            let cache = cache.clone();
            async move {
                let (bytes, _policy, _meta) = cache
                    .fetch("https://example.test/data")
                    .await
                    .map_err(|err| err.to_string())?;
                Ok(String::from_utf8_lossy(&bytes).into_owned())
            }
        });

    text(move || body.data().unwrap_or_default())
}
```

## Notes

- `HttpCache::fetch(url)` returns `Result<(Bytes, CachePolicy, ...), E>` (see `tests/http_cache.rs`).
- `nsh-query` does not bundle an HTTP transport client; implement `HttpBackend` for your app's HTTP client or a fake backend in tests.
- You can pass the returned `CachePolicy` into `Fetched::with_policy(value, policy)` with `use_query_with_policy` or `QueryClient::fetch_query_with_policy` to let server cache headers drive query freshness.
- Note: `gpui-query-http` types such as `Conditionals` and `BackendResponse` are not re-exported by `nsh-query`; depend on `gpui-query-http = "0.1"` directly when implementing `HttpBackend`.

## Next steps

- [Stale time, GC, and refetching](/query/latest/docs/guides/stale-gc-and-refetching/)
- [Rust API: Managers, Persist & Diagnostics](/query/latest/docs/api/rust/managers-persist-and-diagnostics/)
