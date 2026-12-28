use std::time::{Duration, SystemTime};

use nsh_core::platform::NetworkKind;
use nsh_core::prelude::*;
use nsh_engine::{Clock, EngineConfig, Root};
use nsh_query::{
    MutationStatus, QueryOptions, online_manager, query_client, use_diagnostics, use_query,
    use_query_with,
};
use nsh_testing::Headless;

fn start(root: Root) -> Headless {
    let config = EngineConfig {
        clock: Clock::manual(SystemTime::UNIX_EPOCH + Duration::from_secs(1_767_258_000)),
        ..EngineConfig::new(root)
    };
    Headless::start(config).expect("engine starts")
}

#[component]
pub fn OfflineRoot() -> impl IntoElement {
    view()
        .child(text(|| format!("online {}", online_manager().is_online())))
        .child(docs_rust::guide_offline::offline_banner())
}

#[test]
fn offline_banner_follows_the_platform_network() {
    let mut app = start(Root::of::<OfflineRoot>());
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
    let mut app = start(Root::of::<
        docs_rust::guide_error_boundary::ProfileWithBoundary,
    >());
    app.wait_for("text:Failed: \"boom\"").unwrap();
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
    let mut app = start(Root::of::<HttpCacheRoot>());
    app.wait_for("text:cached response").unwrap();
}

#[component]
pub fn LikeButtonRoot() -> impl IntoElement {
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
        .child(docs_rust::guide_optimistic::like_button())
        .child(text(move || format!("failed {}", failed())))
}

#[test]
fn like_button_rolls_back_failed_mutation() {
    let mut app = start(Root::of::<LikeButtonRoot>());
    app.wait_for("text:Like").unwrap();
    assert!(app.shows("failed 0"));
    app.press("text:Like").unwrap();
    app.wait_for("text:failed 1").unwrap();
    assert!(app.shows("Like"));
    assert!(!app.shows("Liked"));
}

#[test]
fn paged_feed_loads_all_pages() {
    let mut app = start(Root::of::<docs_rust::guide_infinite::PagedFeed>());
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
    let mut app = start(Root::of::<RetriesRoot>());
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
    let todos = use_query::<Vec<String>, String, _, _>("todos", move |_ctx| async move {
        Ok(client.data::<Vec<String>, String>("todos").unwrap_or_default())
    });
    view()
        .child(docs_rust::guide_invalidation::add_and_patch_todo())
        .child(text(move || {
            todos.data().map_or_else(String::new, |list| list.join(", "))
        }))
}

#[test]
fn add_and_patch_todo_mounts_and_adds() {
    let mut app = start(Root::of::<AddAndPatchTodoRoot>());
    app.wait_for("text:Add").unwrap();
    app.press("text:Add").unwrap();
    app.wait_for("text:Write docs").unwrap();
}
