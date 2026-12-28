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
