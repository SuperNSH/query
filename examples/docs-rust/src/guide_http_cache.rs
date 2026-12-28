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
