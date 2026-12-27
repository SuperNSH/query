use std::time::{Duration, SystemTime};

use nsh_core::prelude::*;
use nsh_engine::{Clock, EngineConfig, Root};
use nsh_query::{QueryOptions, use_query_with};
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
