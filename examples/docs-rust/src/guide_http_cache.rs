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
    HTTP.replace(Rc::new(HttpCache::new(NshBackend)));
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
