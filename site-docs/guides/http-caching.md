---
title: Cache HTTP responses in Rust
summary: Let your server decide how long data stays fresh, and avoid downloading data that has not changed.
kind: guide
---

Many servers say how long a response stays valid. This Rust feature follows those rules, so you do not have to choose a stale time yourself.

It helps in two ways:

- While a response is still valid, the app uses its own copy and sends no request.
- After that, the app asks the server if the data has changed. If not, the server answers `304 Not Modified` with an empty body, and the app keeps its copy.

You do not need this feature if your server sends no cache headers. A normal stale time is simpler, as shown in [Keep data fresh](/query/latest/docs/guides/keep-data-fresh/). In TSX, use `staleTime`.

## Turn on the feature

In `Cargo.toml`, add the `http-cache` feature and the crates that the next sample uses:

```toml
[dependencies]
bytes = "1"
gpui-query-http = "0.1"
http = "1"
nsh-core = "0.11.1"
nsh-query = { version = "0.5", features = ["http-cache"] }
send_wrapper = { version = "0.6", features = ["futures"] }
```

## Connect the cache to fetch

The cache does not send requests itself. You give it a **backend**, a small type that sends one request and returns the status, headers, and body.

Put this one in `src/http_backend.rs`. You can use it without changes:

<!-- sample: examples/docs-rust/src/http_backend.rs -->
```rust
use std::io;

use bytes::Bytes;
use gpui_query_http::{BackendResponse, Conditionals};
use http::HeaderMap;
use http::header::{HeaderName, HeaderValue};
use nsh_core::platform::HttpRequest;
use nsh_core::prelude::*;
use nsh_query::HttpBackend;
use send_wrapper::SendWrapper;

pub struct NshBackend;

impl HttpBackend for NshBackend {
    type Error = io::Error;

    async fn fetch(&self, url: &str, saved: Conditionals) -> io::Result<BackendResponse> {
        let mut request = HttpRequest::get(url);
        if let Some(etag) = saved.if_none_match {
            request = request.header("if-none-match", etag);
        }
        if let Some(date) = saved.if_modified_since {
            request = request.header("if-modified-since", date);
        }
        let res = SendWrapper::new(fetch(request))
            .await
            .map_err(io::Error::other)?;
        if !res.ok() && res.status() != 304 {
            return Err(io::Error::other(format!("HTTP {}", res.status())));
        }
        let headers: HeaderMap = res
            .head
            .headers
            .iter()
            .filter_map(|(name, value)| {
                let name = HeaderName::try_from(name).ok()?;
                Some((name, HeaderValue::try_from(value).ok()?))
            })
            .collect();
        Ok(BackendResponse {
            status: res.status(),
            headers,
            body: Bytes::from(res.body),
        })
    }
}
```

The cache passes in what it knows about its saved copy. The backend sends it on in two headers, `If-None-Match` and `If-Modified-Since`. The server needs them to answer `304`.

The backend returns an error for a response such as `404` or `500`. Without that check, the error page would be treated as data.

The trait asks for a future that can move between threads, and NSH's `fetch` stays on one thread. `SendWrapper` bridges the two. It is safe here because NSH runs your queries on that same thread.

## Let the server decide when data is old

Use `use_query_with_policy` and return the server's rule together with the data. Put `Headline` in `src/headline.rs`:

<!-- sample: examples/docs-rust/src/guide_http_cache.rs -->
```rust
use std::cell::RefCell;
use std::rc::Rc;

use nsh_core::prelude::*;
use nsh_query::{Fetched, HttpCache, QueryOptions, use_query_with_policy};

use crate::http_backend::NshBackend;

thread_local! {
    static HTTP: RefCell<Rc<HttpCache<NshBackend>>> =
        RefCell::new(Rc::new(HttpCache::new(NshBackend)));
}

pub fn empty_http_cache() {
    HTTP.set(Rc::new(HttpCache::new(NshBackend)));
}

#[component]
pub fn Headline() -> impl IntoElement {
    let headline = use_query_with_policy::<String, String, _, _>(
        "headline",
        QueryOptions::new(),
        |_ctx| async {
            let cache = HTTP.with_borrow(Rc::clone);
            let (body, policy, _meta) = cache
                .fetch("https://api.example.com/headline")
                .await
                .map_err(|err| err.to_string())?;
            let headline = String::from_utf8_lossy(&body).into_owned();
            Ok(Fetched::with_policy(headline, policy))
        },
    );

    view()
        .child(text(move || match headline.error() {
            Some(err) => err,
            None => headline.data().unwrap_or_else(|| "Loading...".to_owned()),
        }))
        .child(text("Reload").on_press(move || headline.refetch()))
}
```

The screen shows `Loading...`, then the headline or an error. What happens next depends on the `Cache-Control` header. An `ETag` is a version label that the server can send with a response.

| Server sends | What the app does |
|---|---|
| `max-age=300` | Uses its copy for five minutes. During that time, **Reload** sends no request, but the data then counts as new for another five minutes. |
| `max-age=0` and an `ETag` | Asks the server each time the screen opens. A `304` keeps the copy. |
| `no-cache`, `no-store`, or no `max-age` | Keeps no copy. Downloads the data each time the screen opens. |

An `ETag` alone is not enough. To get `304` answers, send `max-age=0` with the `ETag`.

The server's rule replaces `stale_time` for that key, on every screen that uses it.

Create one `HttpCache` for the whole app, as the sample does. If each screen makes its own, they cannot share copies.

## Know the limits

- Copies are kept in memory only, so they are gone after a restart. To keep data, see [Handle offline mode and persistence](/query/latest/docs/guides/persistence/).
- It keeps one copy for each exact URL and never deletes old ones. Many different URLs use more memory over time.
- `query_client().clear()` does not empty this cache. Call `empty_http_cache()` from the sample when a user signs out.
- Do not use it in web builds. It reads the system clock in a way that panics there.
- Its error text is short, such as `backend request failed`. Read `source()` on the error to get the status.
- If your tests use a fake clock, it does not change how old a copy is. The cache reads the real time.

See the [Rust API](/query/latest/docs/api/rust/) for the related types.

## Next steps

- [Keep data fresh](/query/latest/docs/guides/keep-data-fresh/)
- [Handle offline mode and persistence](/query/latest/docs/guides/persistence/)
- [Retry failed requests](/query/latest/docs/guides/errors/)
