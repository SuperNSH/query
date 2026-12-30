use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, SystemTime};

use docs_rust::cache::CACHE_KEY;
use nsh_core::platform::{Lifecycle, NetworkKind};
use nsh_core::prelude::*;
use nsh_engine::{Clock, EngineConfig, Root};
use nsh_query::{
    InfiniteQueryOptions, MutationStatus, QueryOptions, online_manager, query_client,
    use_diagnostics, use_infinite_query, use_queries, use_query, use_query_with,
};
use nsh_testing::{
    Headless, MemoryStorage, StubHandler, StubNetwork, StubReply, StubResponse, StubRoute,
};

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

fn start_recorded(
    root: Root,
    routes: Vec<(String, StubRoute)>,
    storage: Arc<MemoryStorage>,
) -> (Headless, Arc<StubNetwork>) {
    start_recorded_at(1_767_258_000, root, routes, storage)
}

fn start_recorded_at(
    unix_seconds: u64,
    root: Root,
    routes: Vec<(String, StubRoute)>,
    storage: Arc<MemoryStorage>,
) -> (Headless, Arc<StubNetwork>) {
    let mut config = EngineConfig::new(root);
    config.clock = Clock::manual(SystemTime::UNIX_EPOCH + Duration::from_secs(unix_seconds));
    let network = Arc::new(StubNetwork::new(routes).with_clock(config.clock.clone()));
    config.network = Some(network.clone());
    config.storage = Some(storage);
    (Headless::start(config).expect("engine starts"), network)
}

fn start_with_requests(
    root: Root,
    routes: Vec<(String, StubRoute)>,
) -> (Headless, Arc<StubNetwork>) {
    start_recorded(root, routes, MemoryStorage::new([]))
}

fn run_until(app: &mut Headless, what: &str, done: impl Fn() -> bool) {
    for _ in 0..200 {
        if done() {
            return;
        }
        app.run_for(Duration::from_millis(50)).unwrap();
    }
    panic!("timed out waiting for {what}");
}

fn get(path: &str, response: StubResponse) -> (String, StubRoute) {
    (
        format!("GET https://api.example.com/{path}"),
        StubRoute::Response(response),
    )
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
        .child(docs_rust::guide_mutations::rename_user("1".to_owned()))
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
fn a_change_made_offline_is_sent_when_the_network_is_back() {
    let routes = vec![
        get("notes", json_response(200, r#"["Saved note"]"#)),
        (
            "PATCH https://api.example.com/users/1".to_owned(),
            StubRoute::Response(json_response(200, r#"{"name":"Ada"}"#)),
        ),
    ];
    let (mut app, network) = start_with_requests(Root::of::<OfflineRoot>(), routes);
    app.wait_for("text:1 notes").unwrap();
    app.set_environment("offline", |e| e.network.kind = NetworkKind::None)
        .unwrap();
    app.wait_for("text:online false").unwrap();
    app.press("text:Rename").unwrap();
    app.run_for(Duration::from_secs(1)).unwrap();
    assert!(app.shows("Saving..."));
    assert_eq!(network.requests().len(), 1);
    app.set_environment("wifi", |e| e.network.kind = NetworkKind::Wifi)
        .unwrap();
    app.wait_for("text:Ada").unwrap();
}

#[component]
pub fn InitialDataRoot() -> impl IntoElement {
    let from_list = |id: &str, seeded_at_ms| {
        docs_rust::guide_initial_data::article_initial_data_view(
            id.to_owned(),
            format!("From the list {id}"),
            seeded_at_ms,
        )
    };
    view()
        .child(from_list("1", 1_767_258_000_000))
        .child(from_list("2", 1_767_257_939_000))
}

#[test]
fn only_old_initial_data_loads_again() {
    let mut article = json_response(200, r#"{"title":"Caching guide"}"#);
    article.delay = Duration::from_secs(1);
    let routes = vec![get("articles/2", article)];
    let (mut app, network) = start_with_requests(Root::of::<InitialDataRoot>(), routes);
    app.wait_for("text:From the list 1").unwrap();
    app.wait_for("text:From the list 2").unwrap();
    app.wait_for("text:Fresh").unwrap();
    app.wait_for("text:Stale").unwrap();
    app.run_for(Duration::from_secs(1)).unwrap();
    app.wait_for("text:Caching guide").unwrap();
    assert!(app.shows("From the list 1"));
    assert_eq!(network.requests().len(), 1);
}

#[component]
pub fn SelectedUsersRoot() -> impl IntoElement {
    let selected = signal(vec!["ada"]);
    view()
        .child(text("select bob").on_press(move || selected.update(|ids| ids.push("bob"))))
        .child(dynamic(move || {
            let ids = selected.get();
            untracked(|| {
                let queries = ids
                    .into_iter()
                    .map(|id| (["user", id], QueryOptions::new()));
                let users = use_queries::<String, String, _, _, _>(queries.collect(), |ctx| {
                    let url = format!("https://api.example.com/users/{}", ctx.key.parts()[1]);
                    async move { Ok(fetch(url).await?.text()) }
                });
                text(move || {
                    let names: Vec<_> = users.iter().filter_map(|user| user.data()).collect();
                    names.join(" and ")
                })
            })
        }))
}

#[test]
fn queries_follow_a_changing_list_inside_dynamic() {
    let routes = vec![
        get("users/ada", json_response(200, "Ada")),
        get("users/bob", json_response(200, "Bob")),
    ];
    let (mut app, network) = start_with_requests(Root::of::<SelectedUsersRoot>(), routes);
    app.wait_for("text:Ada").unwrap();
    app.press("text:select bob").unwrap();
    app.wait_for("text:Ada and Bob").unwrap();
    assert_eq!(network.requests().len(), 2);
}

#[test]
fn the_filtered_feed_loads_the_new_topic() {
    let routes = vec![
        get(
            "feed?topic=news&page=1",
            json_response(200, r#"{"items":["Election"],"nextCursor":null}"#),
        ),
        get(
            "feed?topic=sports&page=1",
            json_response(200, r#"{"items":["Final score"],"nextCursor":null}"#),
        ),
    ];
    let (mut app, network) =
        start_with_requests(Root::of::<docs_rust::filtered_feed::FilteredFeed>(), routes);
    app.wait_for("text:Election").unwrap();
    app.press("text:Show sports").unwrap();
    app.wait_for("text:Final score").unwrap();
    assert!(!app.shows("Election"));
    assert_eq!(network.requests().len(), 2);
}

#[component]
pub fn DroppedPagesRoot() -> impl IntoElement {
    let feed = use_infinite_query::<u32, u32, String, _, _>(
        "dropped-pages",
        InfiniteQueryOptions::new(1_u32, |page: &u32| Some(page + 1))
            .get_previous(|page: &u32| page.checked_sub(1).filter(|page| *page > 0))
            .max_pages(2),
        |page, _ctx| async move { Ok(page) },
    );
    view()
        .child(text(move || {
            let pages = feed.pages();
            let pages: Vec<_> = pages.iter().map(ToString::to_string).collect();
            format!("pages {}", pages.join(" "))
        }))
        .child(text("next").on_press(move || feed.fetch_next_page()))
        .child(text("previous").on_press(move || feed.fetch_previous_page()))
        .child(text("refetch").on_press(move || feed.refetch()))
}

#[test]
fn a_dropped_page_comes_back_after_a_refetch() {
    let mut app = start(Root::of::<DroppedPagesRoot>());
    app.wait_for("text:pages 1").unwrap();
    app.press("text:next").unwrap();
    app.wait_for("text:pages 1 2").unwrap();
    app.press("text:next").unwrap();
    app.wait_for("text:pages 2 3").unwrap();
    app.press("text:refetch").unwrap();
    app.run_for(Duration::from_secs(1)).unwrap();
    app.press("text:previous").unwrap();
    app.wait_for("text:pages 1 2").unwrap();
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
pub fn HeadlineRoot() -> impl IntoElement {
    let shown = signal(true);
    view()
        .child(text("toggle").on_press(move || shown.update(|s| *s = !*s)))
        .child(text("empty").on_press(docs_rust::guide_http_cache::empty_http_cache))
        .child(when(
            move || shown.get(),
            docs_rust::guide_http_cache::headline,
        ))
}

fn headline_routes(cache_control: &'static str) -> Vec<(String, StubRoute)> {
    let handler: StubHandler = Arc::new(move |request, reply: StubReply| {
        let unchanged = request
            .headers
            .iter()
            .any(|(name, value)| name.eq_ignore_ascii_case("if-none-match") && value == "\"v1\"");
        let mut response = StubResponse::default();
        response.status = if unchanged { 304 } else { 200 };
        response.headers = vec![
            ("cache-control".to_owned(), cache_control.to_owned()),
            ("etag".to_owned(), "\"v1\"".to_owned()),
        ];
        if !unchanged {
            response.body = b"Big news".to_vec();
        }
        reply.send(response);
    });
    vec![(
        "GET https://api.example.com/headline".to_owned(),
        StubRoute::Handler(handler),
    )]
}

#[test]
fn an_expired_headline_is_checked_with_its_etag() {
    let (mut app, network) =
        start_with_requests(Root::of::<HeadlineRoot>(), headline_routes("max-age=0"));
    app.wait_for("text:Big news").unwrap();
    app.press("text:toggle").unwrap();
    app.run_for(Duration::from_secs(1)).unwrap();
    app.press("text:toggle").unwrap();
    run_until(&mut app, "the second request", || {
        network.requests().len() == 2
    });
    let second = network.requests().remove(1);
    assert!(
        second
            .headers
            .iter()
            .any(|(name, value)| name == "if-none-match" && value == "\"v1\"")
    );
    app.run_for(Duration::from_secs(1)).unwrap();
    assert!(app.shows("Big news"));
}

#[test]
fn a_fresh_headline_is_reused_without_a_request() {
    let (mut app, network) =
        start_with_requests(Root::of::<HeadlineRoot>(), headline_routes("max-age=300"));
    app.wait_for("text:Big news").unwrap();
    app.press("text:Reload").unwrap();
    app.run_for(Duration::from_secs(1)).unwrap();
    assert!(app.shows("Big news"));
    assert_eq!(network.requests().len(), 1);

    app.press("text:empty").unwrap();
    app.press("text:Reload").unwrap();
    run_until(&mut app, "a new download", || network.requests().len() == 2);
}

#[test]
fn a_no_cache_headline_is_downloaded_in_full_each_time() {
    let (mut app, network) =
        start_with_requests(Root::of::<HeadlineRoot>(), headline_routes("no-cache"));
    app.wait_for("text:Big news").unwrap();
    app.press("text:Reload").unwrap();
    run_until(&mut app, "the second download", || {
        network.requests().len() == 2
    });
    let second = network.requests().remove(1);
    assert!(
        !second
            .headers
            .iter()
            .any(|(name, _)| name.eq_ignore_ascii_case("if-none-match"))
    );
}

#[test]
fn a_server_error_is_not_shown_as_a_headline() {
    let mut response = StubResponse::default();
    response.status = 500;
    response.body = b"server exploded".to_vec();
    let mut app = start_with_network(Root::of::<HeadlineRoot>(), vec![get("headline", response)]);
    app.wait_for("text:Loading...").unwrap();
    app.run_for(Duration::from_secs(10)).unwrap();
    app.wait_for("text:backend request failed").unwrap();
    assert!(!app.shows("server exploded"));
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
    let cached = move || {
        diagnostics.get();
        query_client()
            .data::<Vec<docs_rust::todo_api::Todo>, String>("todos")
            .map_or("nothing".to_owned(), |list| format!("{} todos", list.len()))
    };
    view()
        .child(docs_rust::guide_optimistic::toggle_todo("1".to_owned()))
        .child(text(move || format!("failed {}", failed())))
        .child(text(move || format!("cached {}", cached())))
}

#[test]
fn toggle_todo_rolls_back_failed_mutation() {
    let routes = vec![
        get(
            "todos",
            json_response(200, r#"[{"id":"1","title":"Demo","done":false}]"#),
        ),
        (
            "POST https://api.example.com/todos/1/toggle".to_owned(),
            StubRoute::Response(json_response(500, r#"{"error":"offline"}"#)),
        ),
    ];
    let mut app = start_with_network(Root::of::<ToggleTodoRoot>(), routes);
    app.wait_for("text:Open").unwrap();
    assert!(app.shows("failed 0"));
    app.press("text:Open").unwrap();
    app.wait_for("text:failed 1").unwrap();
    app.wait_for("text:Open").unwrap();
    assert!(!app.shows("Done"));
}

#[test]
fn toggle_todo_writes_nothing_before_the_list_loads() {
    let routes = vec![
        get("todos", json_response(500, r#"{"error":"down"}"#)),
        (
            "POST https://api.example.com/todos/1/toggle".to_owned(),
            StubRoute::Response(json_response(200, "{}")),
        ),
    ];
    let (mut app, network) = start_with_requests(Root::of::<ToggleTodoRoot>(), routes);
    app.wait_for("text:Loading...").unwrap();
    app.press("text:Loading...").unwrap();
    run_until(&mut app, "the write", || {
        network.requests().iter().any(|r| r.method == "POST")
    });
    app.run_for(Duration::from_secs(1)).unwrap();
    assert!(app.shows("Loading..."));
    assert!(app.shows("cached nothing"));
}

#[component]
pub fn FeedRoot() -> impl IntoElement {
    view()
        .child(docs_rust::paged_feed::paged_feed())
        .child(docs_rust::feed_actions::feed_actions())
}

#[test]
fn paged_feed_loads_all_pages() {
    let mut first_page = json_response(200, r#"{"items":["Item 1"],"nextCursor":2}"#);
    first_page.delay = Duration::from_secs(1);
    let routes = vec![
        get("feed?page=1", first_page),
        get(
            "feed?page=2",
            json_response(200, r#"{"items":["Item 2"],"nextCursor":3}"#),
        ),
        get(
            "feed?page=3",
            json_response(200, r#"{"items":["Item 3"],"nextCursor":null}"#),
        ),
    ];
    let mut app = start_with_network(Root::of::<docs_rust::paged_feed::PagedFeed>(), routes);
    app.wait_for("text:Loading more...").unwrap();
    app.run_for(Duration::from_secs(1)).unwrap();
    app.wait_for("text:Item 1").unwrap();
    app.press("text:Load more").unwrap();
    app.wait_for("text:Item 1, Item 2").unwrap();
    app.press("text:Load more").unwrap();
    app.wait_for("text:Item 1, Item 2, Item 3").unwrap();
    assert!(app.shows("End"));
}

#[test]
fn feed_actions_retry_a_page_reload_and_start_over() {
    let broken = Arc::new(AtomicBool::new(true));
    let page_two_broken = broken.clone();
    let handler: StubHandler = Arc::new(move |_request, reply: StubReply| {
        if page_two_broken.load(Ordering::SeqCst) {
            reply.send(json_response(500, r#"{"error":"boom"}"#));
        } else {
            reply.send(json_response(
                200,
                r#"{"items":["Item 2"],"nextCursor":null}"#,
            ));
        }
    });
    let routes = vec![
        get(
            "feed?page=1",
            json_response(200, r#"{"items":["Item 1"],"nextCursor":2}"#),
        ),
        (
            "GET https://api.example.com/feed?page=2".to_owned(),
            StubRoute::Handler(handler),
        ),
    ];
    let (mut app, network) = start_with_requests(Root::of::<FeedRoot>(), routes);
    app.wait_for("text:Item 1").unwrap();
    app.press("text:Load more").unwrap();
    app.run_for(Duration::from_secs(10)).unwrap();
    app.wait_for("text:Page failed. Try again").unwrap();
    assert!(app.shows("Item 1"));

    broken.store(false, Ordering::SeqCst);
    app.press("text:Page failed. Try again").unwrap();
    app.wait_for("text:Item 1, Item 2").unwrap();

    let before = network.requests().len();
    app.press("text:Reload").unwrap();
    run_until(&mut app, "both pages again", || {
        network.requests().len() == before + 2
    });
    app.wait_for("text:Item 1, Item 2").unwrap();

    app.press("text:Start over").unwrap();
    app.wait_for("text:Item 1").unwrap();
    assert_eq!(network.requests().len(), before + 3);
}

#[component]
pub fn PrefetchRoot() -> impl IntoElement {
    let open = signal(false);
    view()
        .child(docs_rust::guide_prefetch::article_row("1".to_owned()))
        .child(text("open").on_press(move || open.set(true)))
        .child(when(
            move || open.get(),
            || docs_rust::guide_prefetch::article_screen("1".to_owned()),
        ))
}

#[test]
fn a_prefetched_article_opens_without_a_second_request() {
    let routes = vec![get(
        "articles/1",
        json_response(200, r#"{"title":"Caching guide"}"#),
    )];
    let (mut app, network) = start_with_requests(Root::of::<PrefetchRoot>(), routes);
    app.wait_for("text:Read the article").unwrap();
    app.press("text:Read the article").unwrap();
    run_until(&mut app, "the prefetch", || network.requests().len() == 1);
    app.run_for(Duration::from_secs(1)).unwrap();
    app.press("text:open").unwrap();
    app.wait_for("text:Caching guide").unwrap();
    app.run_for(Duration::from_secs(1)).unwrap();
    assert_eq!(network.requests().len(), 1);
}

#[component]
pub fn SummaryRoot() -> impl IntoElement {
    docs_rust::guide_dependent::user_summary("1".to_owned())
}

#[test]
fn the_summary_waits_for_the_user() {
    let mut user = json_response(200, r#"{"id":"1","name":"Ada"}"#);
    user.delay = Duration::from_secs(1);
    let routes = vec![
        get("users/1", user),
        get(
            "users/1/summary",
            json_response(200, r#"{"label":"Admin"}"#),
        ),
    ];
    let (mut app, network) = start_with_requests(Root::of::<SummaryRoot>(), routes);
    app.wait_for("text:Loading user...").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert_eq!(network.requests().len(), 1);
    app.run_for(Duration::from_secs(1)).unwrap();
    app.wait_for("text:Ada: Admin").unwrap();
    assert_eq!(network.requests().len(), 2);
}

#[test]
fn the_dashboard_starts_both_requests_together() {
    let mut messages = json_response(200, r#"["Hi","Hello"]"#);
    messages.delay = Duration::from_secs(1);
    let mut alerts = json_response(200, r#"["Low disk"]"#);
    alerts.delay = Duration::from_secs(1);
    let routes = vec![get("messages", messages), get("alerts", alerts)];
    let (mut app, network) =
        start_with_requests(Root::of::<docs_rust::guide_parallel::Dashboard>(), routes);
    app.run_for(Duration::from_millis(500)).unwrap();
    assert_eq!(network.requests().len(), 2);
    app.run_for(Duration::from_secs(1)).unwrap();
    app.wait_for("text:2 messages").unwrap();
    app.wait_for("text:1 alerts").unwrap();
}

#[component]
pub fn ProfileNameRoot() -> impl IntoElement {
    docs_rust::guide_select_fine::profile_name("1".to_owned())
}

#[test]
fn the_profile_shows_only_the_name() {
    let routes = vec![get(
        "users/1",
        json_response(200, r#"{"name":"Ada","bio":"Mathematician"}"#),
    )];
    let mut app = start_with_network(Root::of::<ProfileNameRoot>(), routes);
    app.wait_for("text:Ada").unwrap();
    app.wait_for("text:Idle").unwrap();
}

#[component]
pub fn CachedRoot() -> impl IntoElement {
    let edit = || {
        query_client()
            .set_query_data::<Vec<String>, String>("saved-todos", vec!["Edited".to_owned()]);
    };
    view()
        .child(docs_rust::cached_app::cached_app())
        .child(text("edit").on_press(edit))
        .child(text("sign out").on_press(docs_rust::sign_out::sign_out))
}

fn saved_todos_route() -> Vec<(String, StubRoute)> {
    vec![get("todos", json_response(200, r#"["Buy milk"]"#))]
}

#[test]
fn a_restart_shows_the_saved_todos_without_a_request() {
    let storage = MemoryStorage::new([]);
    let (mut app, _) = start_recorded(
        Root::of::<CachedRoot>(),
        saved_todos_route(),
        storage.clone(),
    );
    app.wait_for("text:Buy milk").unwrap();
    run_until(&mut app, "the save", || {
        storage.entries().contains_key(CACHE_KEY)
    });
    drop(app);

    let half_a_minute_later = 1_767_258_030;
    let (mut app, network) = start_recorded_at(
        half_a_minute_later,
        Root::of::<CachedRoot>(),
        Vec::new(),
        storage,
    );
    app.wait_for("text:Buy milk").unwrap();
    assert!(network.requests().is_empty());
}

#[test]
fn moving_to_the_background_saves_local_changes() {
    let storage = MemoryStorage::new([]);
    let (mut app, _) = start_recorded(
        Root::of::<CachedRoot>(),
        saved_todos_route(),
        storage.clone(),
    );
    app.wait_for("text:Buy milk").unwrap();
    app.press("text:edit").unwrap();
    app.wait_for("text:Edited").unwrap();
    app.set_environment("background", |e| e.lifecycle = Lifecycle::Background)
        .unwrap();
    run_until(&mut app, "the edited copy", || {
        storage
            .entries()
            .get(CACHE_KEY)
            .is_some_and(|saved| saved.contains("Edited"))
    });
}

#[test]
fn signing_out_deletes_the_saved_cache() {
    let storage = MemoryStorage::new([]);
    let (mut app, _) = start_recorded(
        Root::of::<CachedRoot>(),
        saved_todos_route(),
        storage.clone(),
    );
    app.wait_for("text:Buy milk").unwrap();
    run_until(&mut app, "the save", || {
        storage.entries().contains_key(CACHE_KEY)
    });
    app.press("text:sign out").unwrap();
    run_until(&mut app, "the removal", || {
        !storage.entries().contains_key(CACHE_KEY)
    });
    app.run_for(Duration::from_secs(5)).unwrap();
    assert!(!storage.entries().contains_key(CACHE_KEY));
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
    let todos = use_query::<Vec<docs_rust::todo_api::Todo>, String, _, _>(
        "todos",
        move |_ctx| async move {
            Ok(client
                .data::<Vec<docs_rust::todo_api::Todo>, String>("todos")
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
        StubRoute::Response(json_response(
            200,
            r#"{"id":"1","title":"Write docs","done":false}"#,
        )),
    )];
    let mut app = start_with_network(Root::of::<AddAndPatchTodoRoot>(), routes);
    app.wait_for("text:Add").unwrap();
    app.press("text:Add").unwrap();
    app.wait_for("text:Write docs").unwrap();
}
