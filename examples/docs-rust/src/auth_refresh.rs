use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{QueryConfig, QueryFilters, QueryOptions, query_client, use_query_config};

#[derive(Clone, Debug, PartialEq)]
pub struct AuthError {
    pub status: u16,
}

#[derive(Clone)]
struct Session {
    token: Rc<RefCell<Option<String>>>,
    epoch: Rc<Cell<u64>>,
    signed_out: Signal<bool>,
}

fn get_me(session: &Session) -> Result<String, AuthError> {
    match session.token.borrow().as_deref() {
        Some("fresh") => Ok("Ada".to_owned()),
        _ => Err(AuthError { status: 401 }),
    }
}

async fn refresh_token(session: &Session) -> Result<(), AuthError> {
    let epoch = session.epoch.get();
    timer(Duration::from_millis(50)).await;
    if session.signed_out.get_untracked() || epoch != session.epoch.get() {
        return Err(AuthError { status: 401 });
    }
    *session.token.borrow_mut() = Some("fresh".to_owned());
    Ok(())
}

async fn fetch_with_auth(session: Session) -> Result<String, AuthError> {
    match get_me(&session) {
        Err(error) if error.status == 401 => {
            refresh_token(&session).await?;
            get_me(&session)
        }
        result => result,
    }
}

#[component]
pub fn AuthenticatedProfile() -> impl IntoElement {
    let client = query_client();
    let signed_out = signal(false);
    let session = Session {
        token: Rc::new(RefCell::new(Some("expired".to_owned()))),
        epoch: Rc::new(Cell::new(0)),
        signed_out,
    };

    let config = QueryConfig::<String, AuthError>::from(
        QueryOptions::new().enabled(move || !signed_out.get()),
    )
    .retry_if(|failure_count, error: &AuthError| {
        error.status != 401 && error.status != 403 && failure_count < 2
    });

    let fetch_session = session.clone();
    let profile = use_query_config::<String, AuthError, _, _>("me", config, move |_ctx| {
        fetch_with_auth(fetch_session.clone())
    });

    view()
        .gap_2()
        .p_4()
        .child(text(move || {
            if signed_out.get() {
                "Signed out".to_owned()
            } else if let Some(err) = profile.error() {
                format!("Auth error: HTTP {}", err.status)
            } else {
                profile.data().unwrap_or_else(|| "Loading...".to_owned())
            }
        }))
        .child(text("Sign out").on_press(move || {
            session.epoch.set(session.epoch.get() + 1);
            *session.token.borrow_mut() = None;
            signed_out.set(true);
            client.cancel_queries(QueryFilters::default());
            client.reset_queries(QueryFilters::default());
            client.clear();
        }))
        .child(text("Sign in again").on_press(move || signed_out.set(false)))
}
