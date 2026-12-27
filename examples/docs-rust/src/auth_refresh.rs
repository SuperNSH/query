use std::cell::{Cell, RefCell};
use std::rc::Rc;

use nsh_core::prelude::*;
use nsh_query::{QueryConfig, QueryFilters, QueryOptions, query_client, use_query_config};

#[derive(Clone, Debug, PartialEq)]
pub struct AuthError {
    pub status: u16,
}

async fn fetch_with_auth(
    token: Rc<RefCell<Option<String>>>,
    epoch: u64,
    session_epoch: Rc<Cell<u64>>,
) -> Result<String, AuthError> {
    if epoch != session_epoch.get() {
        return Err(AuthError { status: 401 });
    }
    if token.borrow().as_deref() == Some("expired") {
        *token.borrow_mut() = Some("fresh".to_owned());
    }
    match token.borrow().as_deref() {
        Some("fresh") => Ok("Ada".to_owned()),
        _ => Err(AuthError { status: 401 }),
    }
}

#[component]
pub fn AuthenticatedProfile() -> impl IntoElement {
    let client = query_client();
    let token = Rc::new(RefCell::new(Some("expired".to_owned())));
    let session_epoch = Rc::new(Cell::new(0_u64));
    let signed_out = signal(false);

    let config = QueryConfig::<String, AuthError>::from(
        QueryOptions::new().enabled(move || !signed_out.get()),
    )
    .retry_if(|failure_count, error: &AuthError| {
        error.status != 401 && error.status != 403 && failure_count < 2
    });

    let fetch_token = token.clone();
    let fetch_epoch = session_epoch.clone();
    let profile = use_query_config::<String, AuthError, _, _>("me", config, move |_ctx| {
        let token = fetch_token.clone();
        let epoch = fetch_epoch.get();
        let session_epoch = fetch_epoch.clone();
        async move { fetch_with_auth(token, epoch, session_epoch).await }
    });

    view()
        .gap_2()
        .p_4()
        .child(text(move || {
            if signed_out.get() {
                "Signed out".to_owned()
            } else if profile.is_pending() {
                "Loading...".to_owned()
            } else if let Some(err) = profile.error() {
                format!("Auth error: HTTP {}", err.status)
            } else {
                profile.data().unwrap_or_default()
            }
        }))
        .child(text("Sign out").on_press(move || {
            session_epoch.set(session_epoch.get() + 1);
            *token.borrow_mut() = None;
            signed_out.set(true);
            client.cancel_queries(QueryFilters::default());
            client.clear();
        }))
}
