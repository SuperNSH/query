use std::sync::Arc;
use std::time::{Duration, SystemTime};

use docs_rust::guide_diagnostics::query_debug_panel;
use docs_rust::guide_prefetch::article_list_item;
use nsh_core::element::Lifecycle;
use nsh_core::platform::{Network, NetworkKind};
use nsh_core::prelude::*;
use nsh_engine::{Clock, EngineConfig, Root};
use nsh_testing::{Headless, MemoryStorage};

fn start_with(root: Root, storage: Arc<MemoryStorage>) -> Headless {
    let config = EngineConfig {
        clock: Clock::manual(SystemTime::UNIX_EPOCH + Duration::from_secs(1_767_258_000)),
        storage: Some(storage),
        ..EngineConfig::new(root)
    };
    Headless::start(config).expect("engine starts")
}

fn start(root: Root) -> Headless {
    start_with(root, MemoryStorage::new([]))
}

fn run(app: &mut Headless, ms: u64) {
    app.run_for(Duration::from_millis(ms)).unwrap();
}

fn network(app: &mut Headless, kind: NetworkKind) {
    app.set_environment("network", |env| env.network = Network::new(kind))
        .unwrap();
}

#[test]
fn hero_shows_its_todo_count() {
    let mut app = start(Root::of::<docs_rust::hero::Todos>());
    app.wait_for("text:1 todos").unwrap();
}

#[test]
fn quick_start_shows_data_without_a_server() {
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
fn infinite_feed_refresh_returns_to_the_newest_page_after_max_pages() {
    let mut app = start(Root::of::<docs_rust::infinite_feed::InfiniteFeed>());
    app.wait_for("text:Post 1").unwrap();
    for _ in 2..=6 {
        app.press("text:Load more").unwrap();
        run(&mut app, 30);
    }
    app.wait_for("text:Post 2, Post 3, Post 4, Post 5, Post 6")
        .unwrap();
    app.wait_for("text:End of feed").unwrap();
    app.press("text:Refresh").unwrap();
    run(&mut app, 50);
    app.wait_for("text:Post 1").unwrap();
}

#[test]
fn debounced_search_waits_for_the_typing_to_stop() {
    let mut app = start(Root::of::<docs_rust::debounced_search::DebouncedSearch>());
    app.wait_for("text:Type to search").unwrap();
    app.type_text("id:search", "ns").unwrap();
    run(&mut app, 100);
    app.type_text("id:search", "h").unwrap();
    run(&mut app, 100);
    assert!(app.shows("Type to search"));
    run(&mut app, 200);
    app.wait_for("text:Result for nsh").unwrap();
}

#[test]
fn auth_refresh_loads_the_profile_and_signs_out() {
    let mut app = start(Root::of::<docs_rust::auth_refresh::AuthenticatedProfile>());
    app.wait_for("text:Ada").unwrap();
    app.press("text:Sign out").unwrap();
    app.wait_for("text:Signed out").unwrap();
    app.press("text:Sign in again").unwrap();
    assert!(app.shows("Loading..."));
    app.wait_for("text:Ada").unwrap();
}

#[test]
fn a_refresh_running_during_sign_out_does_not_restore_the_token() {
    let mut app = start(Root::of::<docs_rust::auth_refresh::AuthenticatedProfile>());
    app.press("text:Sign out").unwrap();
    run(&mut app, 200);
    app.wait_for("text:Signed out").unwrap();
    app.press("text:Sign in again").unwrap();
    assert!(app.shows("Loading..."));
    app.wait_for("text:Ada").unwrap();
}

#[test]
fn dependent_queries_start_after_the_user_loads() {
    let mut app = start(Root::of::<
        docs_rust::guide_dependent_parallel::ProjectsScreen,
    >());
    app.wait_for("text:No user").unwrap();
    app.press("text:Load user").unwrap();
    app.wait_for("text:Ada (1)").unwrap();
    app.wait_for("text:summary").unwrap();
    app.wait_for("text:settings").unwrap();
}

#[test]
fn diagnostics_counts_the_cached_query() {
    let mut app = start(Root::of::<docs_rust::guide_diagnostics::DiagnosticsScreen>());
    app.wait_for("text:Hello").unwrap();
    app.wait_for("text:1 queries, 0 mutations").unwrap();
    app.wait_for("text:Fetching: 0, Mutating: 0").unwrap();
}

#[test]
fn the_error_boundary_retries_twice_then_shows_the_profile() {
    let mut app = start(Root::of::<
        docs_rust::guide_error_boundary::ProfileWithBoundary,
    >());
    app.wait_for("text:Failed: \"attempt 1\"").unwrap();
    app.press("text:Try again").unwrap();
    app.wait_for("text:Failed: \"attempt 2\"").unwrap();
    app.press("text:Try again").unwrap();
    app.wait_for("text:Ada").unwrap();
}

#[test]
fn the_infinite_guide_loads_the_next_page() {
    let mut app = start(Root::of::<docs_rust::guide_infinite::PagedFeed>());
    app.wait_for("text:Item 1").unwrap();
    app.press("text:Load more").unwrap();
    app.wait_for("text:Item 1, Item 2").unwrap();
}

#[test]
fn initial_data_shows_and_stays_fresh() {
    let mut app = start(Root::of::<docs_rust::guide_initial_data::ArticleScreen>());
    app.wait_for("text:Draft title").unwrap();
    app.wait_for("text:Fresh").unwrap();
}

#[test]
fn adding_a_todo_writes_it_to_the_list_and_refetches() {
    let mut app = start(Root::of::<docs_rust::guide_invalidation::TodoScreen>());
    app.wait_for("text:Existing").unwrap();
    app.press("text:Add").unwrap();
    app.wait_for("text:Write docs, Existing").unwrap();
}

#[test]
fn the_mutation_guide_renames_and_resets() {
    let mut app = start(Root::of::<docs_rust::guide_mutations::RenameScreen>());
    app.press("text:Rename").unwrap();
    app.wait_for("text:Ada").unwrap();
    app.press("text:Reset").unwrap();
    assert!(!app.shows("Ada"));
}

#[test]
fn the_offline_guide_follows_the_device_network() {
    let mut app = start(Root::of::<docs_rust::guide_offline::OfflineBanner>());
    app.wait_for("text:1 notes").unwrap();
    network(&mut app, NetworkKind::None);
    app.wait_for("text:Offline").unwrap();
    app.press("text:Add note").unwrap();
    app.wait_for("text:Will be sent when back online").unwrap();
    network(&mut app, NetworkKind::Wifi);
    app.wait_for("text:Online").unwrap();
    run(&mut app, 50);
    assert!(!app.shows("Will be sent when back online"));
}

#[test]
fn an_optimistic_like_rolls_back_when_the_server_refuses() {
    let mut app = start(Root::of::<docs_rust::guide_optimistic::LikeButton>());
    app.wait_for("text:Like").unwrap();
    app.press("text:Like").unwrap();
    app.wait_for("text:Liked").unwrap();
    run(&mut app, 600);
    app.wait_for("text:Like").unwrap();
}

#[test]
fn persisted_data_is_shown_after_a_restart() {
    let storage = MemoryStorage::new([]);
    let root = Root::of::<docs_rust::guide_persistence::CachedTodos>;
    let mut first = start_with(root(), storage.clone());
    first.wait_for("text:Write docs").unwrap();
    first
        .wait_until("the cache is stored", Duration::from_secs(5), |_| {
            storage
                .entries()
                .get("app-query-cache")
                .is_some_and(|value| value.contains("Write docs"))
        })
        .unwrap();
    drop(first);

    let second = start_with(root(), storage.clone());
    assert!(second.shows("Write docs"));
}

#[test]
fn the_previous_article_stays_visible_while_the_next_loads() {
    let mut app = start(Root::of::<
        docs_rust::guide_placeholder_initial::ArticleScreen,
    >());
    app.wait_for("text:Article 1").unwrap();
    app.wait_for("text:Current").unwrap();
    app.press("text:Next article").unwrap();
    app.wait_for("text:Previous page").unwrap();
    assert!(app.shows("Article 1"));
    run(&mut app, 1_100);
    app.wait_for("text:Article 2").unwrap();
    app.wait_for("text:Current").unwrap();
}

#[component]
pub fn PrefetchProbe() -> impl IntoElement {
    view()
        .child(article_list_item("1".to_owned()))
        .child(query_debug_panel())
}

#[test]
fn prefetching_shares_the_entry_and_adds_comments_on_press() {
    let mut app = start(Root::of::<PrefetchProbe>());
    app.wait_for("text:Loaded article").unwrap();
    app.wait_for("text:1 queries, 0 mutations").unwrap();
    app.press("text:Loaded article").unwrap();
    app.wait_for("text:2 queries, 0 mutations").unwrap();
}

#[test]
fn the_prefetch_guide_root_loads_the_article() {
    let mut app = start(Root::of::<docs_rust::guide_prefetch::ArticleList>());
    app.wait_for("text:Loaded article").unwrap();
}

#[test]
fn a_successful_mutation_invalidates_the_list() {
    let mut app = start(Root::of::<docs_rust::guide_queries_and_mutations::TodoScreen>());
    app.wait_for("text:Existing").unwrap();
    app.press("text:Add todo").unwrap();
    app.wait_for("text:Existing, Ship docs").unwrap();
}

#[test]
fn a_query_function_loads_the_user() {
    let mut app = start(Root::of::<docs_rust::guide_query_fn::UserScreen>());
    run(&mut app, 1_100);
    app.wait_for("text:User 1").unwrap();
}

#[test]
fn cancel_stops_the_query() {
    let mut app = start(Root::of::<docs_rust::guide_query_fn::UserScreen>());
    app.press("text:Cancel").unwrap();
    run(&mut app, 2_000);
    assert!(!app.shows("User 1"));
}

#[test]
fn invalidating_by_key_prefix_refetches_the_list() {
    let mut app = start(Root::of::<docs_rust::guide_query_keys::OpenTodoCount>());
    app.wait_for("text:1 open").unwrap();
    app.press("text:1 open").unwrap();
    app.wait_for("text:2 open").unwrap();
}

#[test]
fn a_failing_request_is_retried_until_it_succeeds() {
    let mut app = start(Root::of::<docs_rust::guide_retries::ProfileScreen>());
    app.wait_for("text:Attempt 2").unwrap();
    run(&mut app, 8_000);
    app.wait_for("text:Ada").unwrap();
}

#[test]
fn select_shows_only_the_name() {
    let mut app = start(Root::of::<docs_rust::guide_select_fine::ProfileScreen>());
    app.wait_for("text:Ada").unwrap();
    app.wait_for("text:Idle").unwrap();
}

#[test]
fn the_interval_refetches_in_the_foreground_and_stops_in_the_background() {
    let mut app = start(Root::of::<docs_rust::guide_stale_refetch::LiveMetrics>());
    app.wait_for("text:1 active").unwrap();
    run(&mut app, 15_100);
    app.wait_for("text:2 active").unwrap();
    app.set_environment("background", |env| env.lifecycle = Lifecycle::Background)
        .unwrap();
    run(&mut app, 60_000);
    assert!(app.shows("2 active"));
}

#[test]
fn the_status_screen_loads_its_items() {
    let mut app = start(Root::of::<docs_rust::guide_status::StatusScreen>());
    app.wait_for("text:1 items").unwrap();
}

#[test]
fn unsent_notes_survive_a_restart_and_are_sent() {
    let storage = MemoryStorage::new([]);
    let root = Root::of::<docs_rust::offline_notes::OfflineNotes>;
    let mut first = start_with(root(), storage.clone());
    first.wait_for("text:Initial note").unwrap();
    network(&mut first, NetworkKind::None);
    first.type_text("id:note-input", "Saved offline").unwrap();
    first.press("text:Save note").unwrap();
    first.wait_for("text:1 waiting to be sent").unwrap();
    first
        .wait_for("text:Initial note | Saved offline (not sent)")
        .unwrap();
    first
        .wait_until("the outbox is stored", Duration::from_secs(5), |_| {
            storage
                .entries()
                .get("notes-outbox")
                .is_some_and(|value| value.contains("Saved offline"))
        })
        .unwrap();
    drop(first);

    let mut second = start_with(root(), storage.clone());
    second.wait_for("text:All sent").unwrap();
    second
        .wait_for("text:Initial note | Saved offline")
        .unwrap();
    second
        .wait_until("the outbox is empty", Duration::from_secs(5), |_| {
            storage
                .entries()
                .get("notes-outbox")
                .is_some_and(|value| value == "[]")
        })
        .unwrap();
}
