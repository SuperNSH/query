use std::sync::Arc;
use std::time::{Duration, SystemTime};

use nsh_engine::{Clock, EngineConfig, Root};
use nsh_testing::{Headless, StubNetwork, StubResponse, StubRoute};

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

#[test]
fn quick_start_loads_todos() {
    let mut app = start(Root::of::<docs_rust::quick_start::TodoList>());
    app.wait_for("text:Ship docs, Verify samples").unwrap();
}

#[test]
fn quick_start_fetch_loads_todos() {
    let routes = vec![(
        "GET https://api.example.com/todos".to_owned(),
        StubRoute::Response(json_response(200, r#"["Buy milk","Walk dog"]"#)),
    )];
    let mut app = start_with_network(Root::of::<docs_rust::quick_start_fetch::TodoList>(), routes);
    app.wait_for("text:Buy milk, Walk dog").unwrap();
}

#[test]
fn todo_app_creates_edits_and_deletes() {
    let mut app = start(Root::of::<docs_rust::todo_app::TodoApp>());
    app.wait_for("text:[ ] Read the docs").unwrap();
    app.press("text:Toggle first").unwrap();
    app.wait_for("text:[x] Read the docs").unwrap();
    app.press("text:Rename first").unwrap();
    app.wait_for("text:[x] Updated").unwrap();
    app.press("text:Add").unwrap();
    app.wait_for("text:[ ] Write examples | [x] Updated")
        .unwrap();
    app.press("text:Delete first").unwrap();
    app.wait_for("text:[ ] Write examples").unwrap();
}
