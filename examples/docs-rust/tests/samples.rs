use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime};

use nsh_core::platform::NetworkKind;
use nsh_core::prelude::*;
use nsh_engine::{Clock, EngineConfig, Root};
use nsh_query::{
    MutationStatus, QueryOptions, online_manager, query_client, use_diagnostics, use_query,
    use_query_with,
};
use nsh_testing::{Headless, StubHandler, StubNetwork, StubReply, StubResponse, StubRoute};

fn start(root: Root) -> Headless {
    let config = EngineConfig {
        clock: Clock::manual(SystemTime::UNIX_EPOCH + Duration::from_secs(1_767_258_000)),
        ..EngineConfig::new(root)
    };
    Headless::start(config).expect("engine starts")
}

fn start_with_network(root: Root, routes: Vec<(String, StubRoute)>) -> Headless {
    let mut config = EngineConfig::new(root);
    config.clock = Clock::manual(SystemTime::UNIX_EPOCH + Duration::from_secs(1_767_258_000));
    config.network = Some(Arc::new(StubNetwork::new(routes)));
    Headless::start(config).expect("engine starts")
}

fn json_response(status: u16, body: &str) -> StubResponse {
    let mut response = StubResponse::default();
    response.status = status;
    response.headers = vec![("content-type".to_owned(), "application/json".to_owned())];
    response.body = body.as_bytes().to_vec();
    response
}

#[component]
pub fn OfflineRoot() -> impl IntoElement {
    view()
        .child(text(|| format!("online {}", online_manager().is_online())))
        .child(docs_rust::guide_offline::offline_banner())
}

#[test]
fn offline_banner_follows_the_platform_network() {
    let routes = vec![(
        "GET https://api.example.com/notes".to_owned(),
        StubRoute::Response(json_response(200, r#"["Saved note"]"#)),
    )];
    let mut app = start_with_network(Root::of::<OfflineRoot>(), routes);
    app.wait_for("text:1 notes").unwrap();
    app.set_environment("offline", |e| e.network.kind = NetworkKind::None)
        .unwrap();
    app.wait_for("text:online false").unwrap();
    app.set_environment("wifi", |e| e.network.kind = NetworkKind::Wifi)
        .unwrap();
    app.wait_for("text:online true").unwrap();
}

#[test]
fn error_boundary_shows_the_failure_then_recovers() {
    let calls = Arc::new(AtomicUsize::new(0));
    let handler: StubHandler = Arc::new(move |_req, reply: StubReply| {
        if calls.fetch_add(1, Ordering::SeqCst) == 0 {
            reply.send(json_response(500, r#"{"error":"boom"}"#));
        } else {
            reply.send(json_response(200, r#"{"name":"Ada"}"#));
        }
    });
    let routes = vec![(
        "GET https://api.example.com/profile".to_owned(),
        StubRoute::Handler(handler),
    )];
    let mut app = start_with_network(
        Root::of::<docs_rust::guide_error_boundary::ProfileWithBoundary>(),
        routes,
    );
    app.wait_for("text:Failed: \"HTTP 500\"").unwrap();
    app.press("text:Try again").unwrap();
    app.wait_for("text:Ada").unwrap();
}

fn counted_item(requests: Signal<u32>) -> impl IntoElement {
    let item = use_query_with::<u32, String, _, _>(
        "testing-remount",
        QueryOptions::new().stale_time(Duration::from_secs(30)),
        move |_| async move {
            requests.update(|n| *n += 1);
            Ok(requests.get_untracked())
        },
    );
    text(move || format!("item {}", item.data().unwrap_or(0)))
}

#[component]
pub fn RemountApp() -> impl IntoElement {
    let requests = signal(0_u32);
    let shown = signal(true);
    view()
        .child(text(move || format!("requests {}", requests.get())))
        .child(text("toggle").on_press(move || shown.update(|s| *s = !*s)))
        .child(when(move || shown.get(), move || counted_item(requests)))
}

#[test]
fn a_stale_query_refetches_on_remount() {
    let mut app = start(Root::of::<RemountApp>());
    app.wait_for("text:item 1").unwrap();
    app.press("text:toggle").unwrap();
    app.run_for(Duration::from_secs(31)).unwrap();
    app.press("text:toggle").unwrap();
    app.wait_for("text:item 2").unwrap();
    assert!(app.shows("requests 2"));
}

#[component]
pub fn HttpCacheRoot() -> impl IntoElement {
    let cache = docs_rust::guide_http_cache::create_http_cache();
    docs_rust::guide_http_cache::http_cached_text(cache)
}

#[test]
fn http_cache_displays_fetched_body() {
    let mut response = StubResponse::default();
    response.status = 200;
    response.headers = vec![("cache-control".to_owned(), "max-age=60".to_owned())];
    response.body = b"cached response".to_vec();
    let routes = vec![(
        "GET https://api.example.com/data".to_owned(),
        StubRoute::Response(response),
    )];
    let mut app = start_with_network(Root::of::<HttpCacheRoot>(), routes);
    app.wait_for("text:cached response").unwrap();
}

#[component]
pub fn ToggleTodoRoot() -> impl IntoElement {
    let diagnostics = use_diagnostics();
    let failed = move || {
        diagnostics
            .get()
            .mutations
            .iter()
            .filter(|m| m.status == MutationStatus::Failure)
            .count()
    };
    view()
        .child(docs_rust::guide_optimistic::toggle_todo("1".to_owned()))
        .child(text(move || format!("failed {}", failed())))
}

#[test]
fn toggle_todo_rolls_back_failed_mutation() {
    let routes = vec![
        (
            "GET https://api.example.com/todos".to_owned(),
            StubRoute::Response(json_response(
                200,
                r#"[{"id":"1","title":"Demo","done":false}]"#,
            )),
        ),
        (
            "PATCH https://api.example.com/todos/1".to_owned(),
            StubRoute::Response(json_response(500, r#"{"error":"offline"}"#)),
        ),
    ];
    let mut app = start_with_network(Root::of::<ToggleTodoRoot>(), routes);
    app.wait_for("text:Open").unwrap();
    assert!(app.shows("failed 0"));
    app.press("text:Open").unwrap();
    app.wait_for("text:failed 1").unwrap();
    assert!(app.shows("Open"));
    assert!(!app.shows("Done"));
}

#[test]
fn paged_feed_loads_all_pages() {
    let routes = vec![
        (
            "GET https://api.example.com/feed?page=1".to_owned(),
            StubRoute::Response(json_response(200, r#"{"items":["Item 1"],"nextCursor":2}"#)),
        ),
        (
            "GET https://api.example.com/feed?page=2".to_owned(),
            StubRoute::Response(json_response(200, r#"{"items":["Item 2"],"nextCursor":3}"#)),
        ),
        (
            "GET https://api.example.com/feed?page=3".to_owned(),
            StubRoute::Response(json_response(
                200,
                r#"{"items":["Item 3"],"nextCursor":null}"#,
            )),
        ),
    ];
    let mut app = start_with_network(Root::of::<docs_rust::guide_infinite::PagedFeed>(), routes);
    app.wait_for("text:Item 1").unwrap();
    app.press("text:Load more").unwrap();
    app.wait_for("text:Item 1, Item 2").unwrap();
    app.press("text:Load more").unwrap();
    app.wait_for("text:Item 1, Item 2, Item 3").unwrap();
    assert!(app.shows("End"));
}

#[component]
pub fn RetriesRoot() -> impl IntoElement {
    docs_rust::guide_retries::resilient_profile("ada".to_owned())
}

#[test]
fn resilient_profile_retries_then_succeeds() {
    let calls = Arc::new(AtomicUsize::new(0));
    let handler: StubHandler = Arc::new(move |_req, reply: StubReply| {
        let attempt = calls.fetch_add(1, Ordering::SeqCst) + 1;
        if attempt < 3 {
            reply.send(json_response(500, r#"{"error":"transient"}"#));
        } else {
            reply.send(json_response(200, r#"{"name":"Ada"}"#));
        }
    });
    let routes = vec![(
        "GET https://api.example.com/users/ada".to_owned(),
        StubRoute::Handler(handler),
    )];
    let mut app = start_with_network(Root::of::<RetriesRoot>(), routes);
    app.wait_for("text:Attempt 2").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(app.shows("Attempt 2"));
    assert!(!app.shows("Attempt 3"));
    app.run_for(Duration::from_millis(500)).unwrap();
    app.wait_for("text:Attempt 3").unwrap();
    app.run_for(Duration::from_secs(1)).unwrap();
    assert!(app.shows("Attempt 3"));
    assert!(!app.shows("Ada"));
    app.run_for(Duration::from_secs(1)).unwrap();
    app.wait_for("text:Ada").unwrap();
}

#[component]
pub fn AddAndPatchTodoRoot() -> impl IntoElement {
    let client = query_client();
    let todos = use_query::<Vec<docs_rust::guide_invalidation::Todo>, String, _, _>(
        "todos",
        move |_ctx| async move {
            Ok(client
                .data::<Vec<docs_rust::guide_invalidation::Todo>, String>("todos")
                .unwrap_or_default())
        },
    );
    view()
        .child(docs_rust::guide_invalidation::add_and_patch_todo())
        .child(text(move || {
            todos.data().map_or_else(String::new, |list| {
                list.into_iter()
                    .map(|item| item.title)
                    .collect::<Vec<_>>()
                    .join(", ")
            })
        }))
}

#[test]
fn add_and_patch_todo_mounts_and_adds() {
    let routes = vec![(
        "POST https://api.example.com/todos".to_owned(),
        StubRoute::Response(json_response(200, r#"{"id":"1","title":"Write docs"}"#)),
    )];
    let mut app = start_with_network(Root::of::<AddAndPatchTodoRoot>(), routes);
    app.wait_for("text:Add").unwrap();
    app.press("text:Add").unwrap();
    app.wait_for("text:Write docs").unwrap();
}
