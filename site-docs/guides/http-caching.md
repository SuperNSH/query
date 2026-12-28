---
title: HTTP caching in Rust
summary: Reuse HTTP cache headers and conditional requests in Rust with the http-cache feature.
kind: guide
---

This feature is Rust-only. TSX apps rely on `QueryClient` caching and your HTTP client's own caching layer.

## Enable the feature

Turn on the optional `http-cache` Cargo feature in `Cargo.toml`:

```toml
[dependencies]
nsh-core = "0.11.1"
nsh-query = { version = "0.5", features = ["http-cache"] }
bytes = "1"
gpui-query-http = "0.1"
http = "1"
```

The feature re-exports `HttpBackend` and `HttpCache` from `nsh_query`. Add `nsh-core` for element types, and add `bytes`, `gpui-query-http`, and `http` directly because `nsh_query` does not re-export `Conditionals`, `BackendResponse`, or HTTP header types.

## Wrap your HTTP client with HttpCache

Implement `HttpBackend` for your HTTP client, construct one shared `Rc<HttpCache<FakeBackend>>` above your screens with `create_http_cache()`, and pass it into each screen component that calls `cache.fetch(url)` inside its query fetcher. Put your `HttpBackend` implementation in your app's data layer (for example `src/data/http.rs`) and pass the cache into `http_cached_text`.

<!-- sample: examples/docs-rust/src/guide_http_cache.rs -->
```rust
use std::fmt;
use std::rc::Rc;

use bytes::Bytes;
use gpui_query_http::{BackendResponse, Conditionals};
use nsh_core::prelude::*;
use nsh_query::{HttpBackend, HttpCache, QueryOptions, use_query_with};

pub struct FakeBackend;

#[derive(Debug)]
pub struct FakeError;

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
        let mut headers = http::HeaderMap::new();
        headers.insert(
            http::header::CACHE_CONTROL,
            http::HeaderValue::from_static("max-age=60"),
        );
        Ok(BackendResponse {
            status: 200,
            headers,
            body: Bytes::from_static(b"cached response"),
        })
    }
}

pub fn create_http_cache() -> Rc<HttpCache<FakeBackend>> {
    Rc::new(HttpCache::new(FakeBackend))
}

pub fn http_cached_text(cache: Rc<HttpCache<FakeBackend>>) -> impl IntoElement {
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

On screen, the component displays `cached response`. `FakeBackend` returns `Cache-Control: max-age=60`, so `HttpCache` caches the body and skips calling the backend while fresh. Because `FakeBackend` sends no `ETag` or `Last-Modified` header, `Conditionals` stays empty after expiry unless your backend sends validators. The sample binds `_policy` without applying it, so `QueryOptions`'s 60-second default `stale_time` controls query freshness instead of response headers.

`nsh-query` does not bundle an HTTP transport client. Implement `HttpBackend` around your app's HTTP client in production.

> [!WARNING]
> Three `HttpCache` limits matter in real apps:
> - `HttpCache::fetch` returns `Ok((body, NoCache, None))` for non-200 and non-304 HTTP statuses without exposing the status code. Do not blindly pass 404 or 500 bodies to `Fetched::with_policy`.
> - Freshness checks call `std::time::SystemTime::now()`, so manual-clock tests do not control `HttpCache` expiry, and calling it on `wasm32-unknown-unknown` panics.
> - `HttpCache` has no clear method, and `client.clear()` leaves cached HTTP bodies in memory keyed by URL.

## Drive query freshness from response headers

`cache.fetch(url)` returns `Result<(Bytes, CachePolicy, _), HttpError>`. To let response headers replace `stale_time` instead of ignoring `_policy`, return `Fetched::with_policy(value, policy)` from `use_query_with_policy` or `QueryClient::fetch_query_with_policy`.

Common options to pair with `HttpCache`:

- **`QueryOptions::stale_time(Duration::ZERO)`**: forces the query to consult `HttpCache` on each mount or focus refetch instead of holding data fresh for Rust's 60-second default.
- **`QueryOptions::stale_while_revalidate(ttl, stale)`**: sets a manual stale-while-revalidate policy when an endpoint omits cache headers.
- **Keep one `Rc<HttpCache<B>>` per client**: create the cache above individual screens so separate components share cached HTTP responses and validators.

> [!NOTE]
> `Fetched::with_policy` updates the entry's `CachePolicy` on success and applies to every observer sharing that key.

`HttpBackend`, `HttpCache`, `CachePolicy`, and `Fetched` are upstream re-exports from `gpui-query-http` and `gpui-query`; the [Rust API reference](/query/latest/docs/api/rust/) lists their names and `nsh-query`'s `use_query_with_policy` signature.

## Next steps

- [Keep data fresh](/query/latest/docs/guides/keep-data-fresh/) — tune stale times, polling, and focus refetches.
- [Handle offline mode and persistence](/query/latest/docs/guides/persistence/) — save query data across restarts with the `persist` feature.
- [Rust API reference](/query/latest/docs/api/rust/) — browse all Rust query options and types.
