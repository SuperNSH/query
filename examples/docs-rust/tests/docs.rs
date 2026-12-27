use std::time::{Duration, SystemTime};

use nsh_core::prelude::*;
use nsh_engine::{Clock, EngineConfig, Root};
use nsh_testing::Headless;

fn start(root: Root) -> Headless {
    let config = EngineConfig {
        clock: Clock::manual(SystemTime::UNIX_EPOCH + Duration::from_secs(1_767_258_000)),
        ..EngineConfig::new(root)
    };
    Headless::start(config).expect("engine starts")
}

#[test]
fn quick_start_loads_todos() {
    let mut app = start(Root::of::<docs_rust::quick_start::TodoList>());
    app.wait_for("text:Ship docs, Verify samples").unwrap();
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

#[test]
fn infinite_feed_loads_pages() {
    let mut app = start(Root::of::<docs_rust::infinite_feed::InfiniteFeed>());
    app.run_for(Duration::from_millis(25)).unwrap();
    app.wait_for("text:Post 1").unwrap();
    app.press("text:Load more").unwrap();
    app.run_for(Duration::from_millis(25)).unwrap();
    app.wait_for("text:Post 1, Post 2").unwrap();
    app.press("text:Refresh").unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    app.wait_for("text:Post 1, Post 2").unwrap();
}

#[component]
pub fn DebouncedSearchRoot() -> impl IntoElement {
    let input = signal(String::new());
    view()
        .child(text("Search").on_press(move || input.set("nsh".to_owned())))
        .child(docs_rust::debounced_search::debounced_search(input))
}

#[test]
fn debounced_search_waits_for_debounce_window() {
    let mut app = start(Root::of::<DebouncedSearchRoot>());
    app.wait_for("text:Type to search").unwrap();
    app.press("text:Search").unwrap();
    app.run_for(Duration::from_millis(250)).unwrap();
    app.run_for(Duration::from_millis(25)).unwrap();
    app.wait_for("text:Result for nsh").unwrap();
}

#[test]
fn auth_refresh_loads_and_signs_out() {
    let mut app = start(Root::of::<docs_rust::auth_refresh::AuthenticatedProfile>());
    app.wait_for("text:Ada").unwrap();
    app.press("text:Sign out").unwrap();
    app.wait_for("text:Signed out").unwrap();
}
