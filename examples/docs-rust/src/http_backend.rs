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
