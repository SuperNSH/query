---
title: Cache HTTP responses in Rust
summary: Reuse HTTP cache headers in Rust with the http-cache feature.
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

The feature re-exports `HttpBackend` and `HttpCache` from `nsh_query`. Add `bytes`, `gpui-query-http`, and `http` directly because `nsh_query` does not re-export `Conditionals`, `BackendResponse`, or header types.

## Wrap your HTTP client with HttpCache

Implement `HttpBackend` around `nsh_core::prelude::fetch`. Create one shared `Rc<HttpCache<NshBackend>>` above your screens with `create_http_cache()`. Pass it into each screen that calls `cache.fetch(url)` inside a query.

Put your `HttpBackend` implementation in your app's data layer (for example `src/data/http.rs`).

<!-- sample: examples/docs-rust/src/guide_http_cache.rs -->
```rust
use std::fmt;
use std::rc::Rc;

use bytes::Bytes;
use gpui_query_http::{BackendResponse, Conditionals};
use http::header::{HeaderName, HeaderValue};
use nsh_core::platform::HttpRequest;
use nsh_core::prelude::*;
use nsh_query::{HttpBackend, HttpCache, QueryOptions, use_query_with};

pub struct NshBackend;

#[derive(Debug)]
pub struct HttpBackendError(String);

impl fmt::Display for HttpBackendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for HttpBackendError {}

impl HttpBackend for NshBackend {
    type Error = HttpBackendError;

    async fn fetch(
        &self,
        url: &str,
        _conditionals: Conditionals,
    ) -> Result<BackendResponse, HttpBackendError> {
        let res = fetch(HttpRequest::new("GET", url))
            .await
            .map_err(HttpBackendError)?;
        let mut headers = http::HeaderMap::new();
        for (name, value) in res.head.headers {
            if let (Ok(name), Ok(value)) = (
                HeaderName::from_bytes(name.as_bytes()),
                HeaderValue::from_str(&value),
            ) {
                headers.append(name, value);
            }
        }
        Ok(BackendResponse {
            status: res.status(),
            headers,
            body: Bytes::from(res.body),
        })
    }
}

pub fn create_http_cache() -> Rc<HttpCache<NshBackend>> {
    Rc::new(HttpCache::new(NshBackend))
}

pub fn http_cached_text(cache: Rc<HttpCache<NshBackend>>) -> impl IntoElement {
    let body =
        use_query_with::<String, String, _, _>("http-body", QueryOptions::new(), move |_| {
            let cache = cache.clone();
            async move {
                let (bytes, _policy, _meta) = cache
                    .fetch("https://api.example.com/data")
                    .await
                    .map_err(|err| err.to_string())?;
                Ok(String::from_utf8_lossy(&bytes).into_owned())
            }
        });

    text(move || body.data().unwrap_or_default())
}
```

The screen shows the response body from `https://api.example.com/data` (or an empty string while loading or on error, since this sample omits loading and error branches). `NshBackend` passes the HTTP status, headers, and body into `HttpCache`. If the server sends `Cache-Control: max-age=60`, `HttpCache` reuses the cached body while fresh.

This starter sample ignores `_conditionals` and `_policy`, so it does not yet send `If-None-Match` or `If-Modified-Since` after expiry, and Rust's default 60-second `stale_time` controls query freshness instead of response headers. Forward the validator headers from `conditionals` onto `HttpRequest` to enable conditional requests.

## Drive query freshness from response headers

`cache.fetch(url)` returns `Result<(Bytes, CachePolicy, _), HttpError>`. To let response headers replace `stale_time`, return `Fetched::with_policy(value, policy)` from `use_query_with_policy` or `QueryClient::fetch_query_with_policy`. That policy applies to every component sharing that key.

Common options to pair with `HttpCache`:

- **`QueryOptions::stale_time(Duration::ZERO)`**: consults `HttpCache` on each mount or focus refetch instead of holding data fresh for 60 seconds.
- **`QueryOptions::stale_while_revalidate(ttl, stale)`**: sets a manual policy when an endpoint omits cache headers.
- **One `Rc<HttpCache<B>>` per client**: create the cache above your screens so components share cached responses.

> [!WARNING]
> Three `HttpCache` limits matter in real apps:
> - `HttpCache::fetch` returns `Ok((body, NoCache, None))` for non-200 and non-304 HTTP statuses without exposing the status code. Do not blindly pass 404 or 500 bodies to `Fetched::with_policy`.
> - Freshness checks call `std::time::SystemTime::now()`, so manual-clock tests do not control `HttpCache` expiry, and calling it on `wasm32-unknown-unknown` panics.
> - `HttpCache` has no clear method, and `client.clear()` leaves cached HTTP bodies in memory keyed by URL.

`HttpBackend`, `HttpCache`, `CachePolicy`, and `Fetched` are re-exported by `nsh_query` under the `http-cache` feature. See the [Rust API](/query/latest/docs/api/rust/) for their names and `use_query_with_policy`.

## Next steps

- [Keep data fresh](/query/latest/docs/guides/keep-data-fresh/)
- [Handle offline mode and persistence](/query/latest/docs/guides/persistence/)
- [Rust API](/query/latest/docs/api/rust/)
