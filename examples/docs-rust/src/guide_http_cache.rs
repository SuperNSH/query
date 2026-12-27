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
