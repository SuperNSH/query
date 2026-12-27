use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime};

use nsh_core::platform::Lifecycle;
use nsh_core::prelude::*;
use nsh_engine::{Clock, EngineConfig, Root};
#[cfg(feature = "persist")]
use nsh_query::{DehydratedQuery, DehydratedState, dehydrate, hydrate};
use nsh_query::{
    FetchQueryError, InfiniteQueryOptions, MutationCacheEvent, MutationDefaults, MutationOptions,
    QueryConfig, QueryKey, QueryOptions, RefetchTrigger, RetryPolicy, hash_key, online_manager,
    query_client, use_infinite_query, use_mutation_with, use_query_config, use_query_with,
};
use nsh_testing::Headless;

fn start(root: Root) -> Headless {
    let mut config = EngineConfig::new(root);
    config.clock = Clock::manual(SystemTime::UNIX_EPOCH + Duration::from_secs(1_767_258_000));
    Headless::start(config).unwrap()
}

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn seconds(n: u64) -> Duration {
    Duration::from_secs(n)
}

static INF_REFETCH_CALLS: AtomicUsize = AtomicUsize::new(0);

#[component]
pub fn InfiniteRefetchErrorApp() -> impl IntoElement {
    let client = query_client();
    let result = signal(String::from("none"));
    let pages = use_infinite_query::<u32, String, String, _, _>(
        "inf-refetch-err",
        InfiniteQueryOptions::new(1_u32, |_: &String| None).retry(RetryPolicy::no_retries()),
        |n, _| async move {
            let call = INF_REFETCH_CALLS.fetch_add(1, Ordering::SeqCst) + 1;
            if call == 1 {
                Ok(format!("p{n}"))
            } else {
                Err("boom".to_owned())
            }
        },
    );
    view()
        .child(text(move || {
            format!(
                "pages {}",
                pages
                    .pages()
                    .iter()
                    .map(|p| p.as_str().to_owned())
                    .collect::<Vec<_>>()
                    .join(",")
            )
        }))
        .child(text(move || format!("result {}", result.get())))
        .child(text("refetch").on_press(move || {
            spawn(async move {
                let fetched = client
                    .fetch_infinite_query(
                        "inf-refetch-err",
                        InfiniteQueryOptions::new(1_u32, |_: &String| None)
                            .retry(RetryPolicy::no_retries()),
                        |_, _| async { Err::<String, String>("boom".to_owned()) },
                    )
                    .await;
                let ensured = client
                    .ensure_infinite_query_data(
                        "inf-refetch-err",
                        InfiniteQueryOptions::new(1_u32, |_: &String| None)
                            .retry(RetryPolicy::no_retries()),
                        |_, _| async { Err::<String, String>("unused".to_owned()) },
                    )
                    .await;
                let f = matches!(fetched, Err(FetchQueryError::Failed(ref e)) if e == "boom");
                let e = matches!(ensured, Err(FetchQueryError::Failed(ref e)) if e == "boom");
                result.set(format!("{f} {e}"));
            });
        }))
}

#[test]
fn fetch_infinite_query_returns_error_when_refetch_fails_with_existing_pages() {
    let mut app = start(Root::of::<InfiniteRefetchErrorApp>());
    app.wait_for("text:pages p1").unwrap();
    app.press("text:refetch").unwrap();
    app.wait_for("text:result true true").unwrap();
    assert!(app.shows("pages p1"));
}

#[component]
pub fn ClearEmitsMutationRemovedApp() -> impl IntoElement {
    let client = query_client();
    let removed = signal(String::new());
    let _sub = client.get_mutation_cache().subscribe(move |event| {
        if let MutationCacheEvent::Removed(state) = event {
            let name = state
                .mutation_key
                .as_ref()
                .map(|k| k.parts()[0].clone())
                .unwrap_or_default();
            removed.update(|s| {
                if !s.is_empty() {
                    s.push(',');
                }
                s.push_str(&name);
            });
        }
    });
    let settled = use_mutation_with::<u32, u32, String, _, _>(
        MutationOptions::new().mutation_key(QueryKey::from(["m-settled"])),
        |v, _| async move { Ok(v) },
    );
    let inflight = use_mutation_with::<u32, u32, String, _, _>(
        MutationOptions::new().mutation_key(QueryKey::from(["m-inflight"])),
        |v, _| async move {
            timer(seconds(30)).await;
            Ok(v)
        },
    );
    view()
        .child(text(move || format!("removed {}", removed.get())))
        .child(text(move || {
            removed.get();
            format!("count {}", client.get_mutation_cache().get_all().len())
        }))
        .child(text("start").on_press(move || {
            settled.mutate(1);
            inflight.mutate(2);
        }))
        .child(text("clear").on_press(move || {
            query_client().clear();
        }))
}

#[test]
fn client_clear_emits_mutation_removed_events() {
    let mut app = start(Root::of::<ClearEmitsMutationRemovedApp>());
    app.wait_for("text:count 2").unwrap();
    app.press("text:start").unwrap();
    app.run_for(ms(10)).unwrap();
    app.press("text:clear").unwrap();
    app.wait_for("text:count 0").unwrap();
    app.wait_for("text:removed m-settled,m-inflight").unwrap();
}

static OPT_STALE_LOADS: AtomicUsize = AtomicUsize::new(0);
static OPT_BG_LOADS: AtomicUsize = AtomicUsize::new(0);

fn gc_default_child() -> impl IntoElement {
    let q = use_query_with::<String, String, _, _>(
        "opt-gc",
        QueryOptions::new().gc_time(seconds(300)),
        |_| async { Ok("kept".to_owned()) },
    );
    text(move || format!("gc-data {}", q.data().unwrap_or_default()))
}

#[component]
pub fn ExplicitDefaultOverridesApp() -> impl IntoElement {
    let client = query_client();
    client.set_default_options(
        QueryOptions::new()
            .stale_time(seconds(10))
            .gc_time(seconds(1))
            .refetch_interval_in_background(true),
    );
    let shown = signal(true);
    let stale_result = signal(0_usize);
    let tick = signal(0_u32);
    spawn(async move {
        loop {
            timer(seconds(1)).await;
            tick.update(|n| *n += 1);
        }
    });
    let bg = use_query_with::<usize, String, _, _>(
        "opt-bg",
        QueryOptions::new()
            .refetch_interval(seconds(5))
            .refetch_interval_in_background(false),
        |_| async { Ok(OPT_BG_LOADS.fetch_add(1, Ordering::SeqCst) + 1) },
    );
    view()
        .child(text(move || format!("stale {}", stale_result.get())))
        .child(text(move || {
            tick.get();
            format!(
                "gc-present {}",
                query_client().get_query_state("opt-gc").is_some()
            )
        }))
        .child(text(move || format!("bg {}", bg.data().unwrap_or(0))))
        .child(text("toggle").on_press(move || shown.update(|s| *s = !*s)))
        .child(text("fetch-stale").on_press(move || {
            spawn(async move {
                let _ = client
                    .query(
                        "opt-stale",
                        QueryOptions::new()
                            .stale_time(seconds(60))
                            .gc_time(seconds(60)),
                        |_| async {
                            Ok::<usize, String>(OPT_STALE_LOADS.fetch_add(1, Ordering::SeqCst) + 1)
                        },
                    )
                    .await;
                stale_result.set(OPT_STALE_LOADS.load(Ordering::SeqCst));
            });
        }))
        .child(when(move || shown.get(), gc_default_child))
}

#[test]
fn query_options_explicit_default_overrides_client_default() {
    let mut app = start(Root::of::<ExplicitDefaultOverridesApp>());
    app.wait_for("text:gc-data kept").unwrap();
    app.wait_for("text:bg 1").unwrap();

    app.press("text:fetch-stale").unwrap();
    app.wait_for("text:stale 1").unwrap();
    app.press("text:toggle").unwrap();
    app.set_environment("background", |e| e.lifecycle = Lifecycle::Background)
        .unwrap();
    app.run_for(seconds(20)).unwrap();

    app.press("text:fetch-stale").unwrap();
    app.run_for(ms(10)).unwrap();
    assert_eq!(OPT_STALE_LOADS.load(Ordering::SeqCst), 1);
    assert!(app.shows("gc-present true"));
    assert_eq!(OPT_BG_LOADS.load(Ordering::SeqCst), 1);
}

fn mutation_gc_child() -> impl IntoElement {
    let _m = use_mutation_with::<u32, u32, String, _, _>(
        MutationOptions::new()
            .mutation_key(QueryKey::from(["mut-gc"]))
            .gc_time(seconds(300)),
        |v, _| async move { Ok(v) },
    );
    text("mounted")
}

#[component]
pub fn MutationExplicitGcApp() -> impl IntoElement {
    let client = query_client();
    client.set_mutation_defaults(
        QueryKey::from(["mut-gc"]),
        MutationDefaults {
            retry: None,
            network_mode: None,
            gc_time: Some(seconds(1)),
        },
    );
    let shown = signal(true);
    let tick = signal(0_u32);
    spawn(async move {
        loop {
            timer(seconds(1)).await;
            tick.update(|n| *n += 1);
        }
    });
    view()
        .child(text(move || {
            tick.get();
            format!(
                "mut-count {}",
                query_client()
                    .get_mutation_cache()
                    .find_all(QueryKey::from(["mut-gc"]))
                    .len()
            )
        }))
        .child(text("toggle").on_press(move || shown.update(|s| *s = !*s)))
        .child(when(move || shown.get(), mutation_gc_child))
}

#[test]
fn mutation_defaults_do_not_overwrite_explicit_gc_time() {
    let mut app = start(Root::of::<MutationExplicitGcApp>());
    app.wait_for("text:mounted").unwrap();
    app.wait_for("text:mut-count 1").unwrap();
    app.press("text:toggle").unwrap();
    app.run_for(seconds(5)).unwrap();
    assert!(app.shows("mut-count 1"));
}

#[component]
pub fn IsPendingStatusV5App() -> impl IntoElement {
    let placeholder = use_query_config::<String, String, _, _>(
        "pending-ph",
        QueryConfig::<String, String>::from(QueryOptions::new())
            .placeholder_data(|_| Some("ph".to_owned())),
        |_| async {
            timer(ms(100)).await;
            Ok("real".to_owned())
        },
    );
    let disabled = use_query_with::<String, String, _, _>(
        "pending-disabled",
        QueryOptions::new().enabled(|| false),
        |_| async { Ok("never".to_owned()) },
    );
    let failed = use_query_with::<String, String, _, _>(
        "pending-err",
        QueryOptions::new().retry(RetryPolicy::no_retries()),
        |_| async { Err("nope".to_owned()) },
    );
    view()
        .child(text(move || {
            format!(
                "ph {:?} {}",
                placeholder.status_v5(),
                placeholder.is_pending()
            )
        }))
        .child(text(move || {
            format!("dis {:?} {}", disabled.status_v5(), disabled.is_pending())
        }))
        .child(text(move || {
            format!("err {:?} {}", failed.status_v5(), failed.is_pending())
        }))
}

#[test]
fn query_is_pending_matches_status_v5() {
    let mut app = start(Root::of::<IsPendingStatusV5App>());
    app.wait_for("text:ph Success false").unwrap();
    app.wait_for("text:dis Pending true").unwrap();
    app.wait_for("text:err Error false").unwrap();
    app.run_for(ms(100)).unwrap();
    app.wait_for("text:ph Success false").unwrap();
}

#[component]
pub fn QueryErrorThrowApp() -> impl IntoElement {
    let q = use_query_config::<String, String, _, _>(
        "error-throws",
        QueryConfig::<String, String>::from(QueryOptions::new().retry(RetryPolicy::no_retries()))
            .throw_on_error(),
        |_| async { Err("boom".to_owned()) },
    );
    catch_error(
        move || text(move || format!("error {:?}", q.error())),
        |error, _reset| text(move || format!("caught {}", error.message)),
    )
}

#[test]
fn query_error_panics_when_throw_on_error_is_set() {
    let mut app = start(Root::of::<QueryErrorThrowApp>());
    app.wait_for("text:caught \"boom\"").unwrap();
}

#[test]
fn hash_key_escapes_control_characters() {
    let key = QueryKey::new(["a\"b\\c\u{08}\u{0C}\n\r\t\u{00}\u{1f} é".to_owned()]);
    assert_eq!(
        hash_key(&key),
        "[\"a\\\"b\\\\c\\b\\f\\n\\r\\t\\u0000\\u001f é\"]"
    );
    assert_ne!(
        hash_key(&QueryKey::new(["\u{01}".to_owned()])),
        hash_key(&QueryKey::new(["\u{02}".to_owned()])),
    );
}

#[component]
pub fn InfiniteCancelRefetchApp() -> impl IntoElement {
    let pages = use_infinite_query::<u32, String, String, _, _>(
        "inf-a12",
        InfiniteQueryOptions::new(1_u32, |page: &String| match page.as_str() {
            "p1" => Some(2),
            "p2" => Some(3),
            _ => None,
        })
        .retry(RetryPolicy::no_retries()),
        |n, _| async move {
            if n > 1 {
                timer(ms(100)).await;
            }
            Ok(format!("p{n}"))
        },
    );
    view()
        .child(text(move || {
            format!(
                "pages {}",
                pages
                    .pages()
                    .iter()
                    .map(|p| p.as_str().to_owned())
                    .collect::<Vec<_>>()
                    .join(",")
            )
        }))
        .child(text(move || {
            format!("fetching {}", pages.is_fetching_next_page())
        }))
        .child(text("next").on_press(move || pages.fetch_next_page()))
        .child(text("refetch").on_press(move || pages.refetch()))
}

#[test]
fn infinite_cancel_and_refetch_during_page_load_does_not_get_stuck() {
    let mut app = start(Root::of::<InfiniteCancelRefetchApp>());
    app.wait_for("text:pages p1").unwrap();
    app.press("text:next").unwrap();
    app.press("text:refetch").unwrap();
    app.run_for(ms(150)).unwrap();
    app.wait_for("text:fetching false").unwrap();
    assert!(app.shows("pages p1"));
    app.press("text:next").unwrap();
    app.run_for(ms(150)).unwrap();
    app.wait_for("text:pages p1,p2").unwrap();
    app.press("text:next").unwrap();
    app.run_for(ms(150)).unwrap();
    app.wait_for("text:pages p1,p2,p3").unwrap();
}

static ENABLED_FETCHES: AtomicUsize = AtomicUsize::new(0);

#[component]
pub fn EnabledFalseApp() -> impl IntoElement {
    let on = signal(true);
    let q = use_query_with::<usize, String, _, _>(
        "enabled-a6",
        QueryOptions::new()
            .enabled(move || on.get())
            .refetch_on_reconnect(RefetchTrigger::Always)
            .refetch_interval(seconds(5))
            .refetch_on_foreground(RefetchTrigger::Always),
        |_| async { Ok(ENABLED_FETCHES.fetch_add(1, Ordering::SeqCst) + 1) },
    );
    view()
        .child(text(move || format!("val {}", q.data().unwrap_or(0))))
        .child(text("disable").on_press(move || on.set(false)))
        .child(text("invalidate").on_press(move || query_client().invalidate("enabled-a6")))
        .child(text("offline").on_press(move || online_manager().set_online(false)))
        .child(text("online").on_press(move || online_manager().set_online(true)))
        .child(text("refetch").on_press(move || q.refetch()))
}

#[test]
fn enabled_false_stops_automatic_refetches() {
    let mut app = start(Root::of::<EnabledFalseApp>());
    app.wait_for("text:val 1").unwrap();
    app.press("text:disable").unwrap();
    app.press("text:invalidate").unwrap();
    app.press("text:offline").unwrap();
    app.press("text:online").unwrap();
    app.set_environment("bg", |e| e.lifecycle = Lifecycle::Background)
        .unwrap();
    app.set_environment("active", |e| e.lifecycle = Lifecycle::Active)
        .unwrap();
    app.run_for(seconds(10)).unwrap();
    assert_eq!(ENABLED_FETCHES.load(Ordering::SeqCst), 1);
    app.press("text:refetch").unwrap();
    app.wait_for("text:val 2").unwrap();
}

#[cfg(feature = "persist")]
fn persist_a11_child() -> impl IntoElement {
    let q = use_query_config::<String, String, _, _>(
        "persist-a11",
        QueryConfig::<String, String>::from(
            QueryOptions::new()
                .stale_time(seconds(600))
                .gc_time(seconds(600)),
        )
        .persist(),
        |_| async { Ok("one".to_owned()) },
    );
    text(move || format!("data {}", q.data().unwrap_or_default()))
}

#[cfg(feature = "persist")]
#[component]
pub fn PreservePersistAndGcApp() -> impl IntoElement {
    let client = query_client();
    let shown = signal(true);
    let persisted = signal(false);
    let present = signal(false);
    view()
        .child(text(move || format!("persisted {}", persisted.get())))
        .child(text(move || format!("present {}", present.get())))
        .child(text("mutate").on_press(move || {
            client.set_data::<String, String>("persist-a11", "two".to_owned());
            client.prefetch::<String, String, _, _>(
                "persist-a11",
                QueryOptions::new(),
                |_| async { Ok("three".to_owned()) },
            );
            let found = dehydrate(&client)
                .queries
                .iter()
                .any(|item| item.key == QueryKey::from("persist-a11"));
            persisted.set(found);
        }))
        .child(text("unmount").on_press(move || shown.set(false)))
        .child(text("check").on_press(move || {
            let found = dehydrate(&client)
                .queries
                .iter()
                .any(|item| item.key == QueryKey::from("persist-a11"));
            persisted.set(found);
            present.set(client.get_query_state("persist-a11").is_some());
        }))
        .child(when(move || shown.get(), persist_a11_child))
}

#[cfg(feature = "persist")]
#[test]
fn set_data_and_prefetch_preserve_persist_and_gc() {
    let mut app = start(Root::of::<PreservePersistAndGcApp>());
    app.wait_for("text:data one").unwrap();
    app.press("text:mutate").unwrap();
    app.wait_for("text:persisted true").unwrap();
    app.press("text:unmount").unwrap();
    app.run_for(seconds(350)).unwrap();
    app.press("text:check").unwrap();
    app.wait_for("text:present true").unwrap();
    assert!(app.shows("persisted true"));
}

#[cfg(feature = "persist")]
#[component]
pub fn DehydrateUnopenedApp() -> impl IntoElement {
    let client = query_client();
    let result = signal(String::new());
    view()
        .child(text(move || format!("res {}", result.get())))
        .child(text("run").on_press(move || {
            hydrate(
                &client,
                DehydratedState {
                    queries: vec![DehydratedQuery {
                        key: QueryKey::from("unopened-a3"),
                        value: serde_json::json!("saved"),
                        updated_at: 42,
                    }],
                    mutations: Vec::new(),
                },
            );
            let out = dehydrate(&client);
            let entry = out
                .queries
                .iter()
                .find(|q| q.key == QueryKey::from("unopened-a3"));
            match entry {
                Some(q) => result.set(format!("ok {} {}", q.value, q.updated_at)),
                None => result.set("missing".to_owned()),
            }
        }))
}

#[cfg(feature = "persist")]
#[test]
fn dehydrate_preserves_unopened_hydrated_queries() {
    let mut app = start(Root::of::<DehydrateUnopenedApp>());
    app.wait_for("text:run").unwrap();
    app.press("text:run").unwrap();
    app.wait_for("text:res ok \"saved\" 42").unwrap();
}

#[cfg(feature = "persist")]
#[component]
pub fn ClearHydratedApp() -> impl IntoElement {
    let client = query_client();
    let res = signal(String::new());
    view()
        .child(text(move || format!("res {}", res.get())))
        .child(text("run").on_press(move || {
            hydrate(
                &client,
                DehydratedState {
                    queries: vec![
                        DehydratedQuery {
                            key: QueryKey::from("drop-remove"),
                            value: serde_json::json!("a"),
                            updated_at: 1,
                        },
                        DehydratedQuery {
                            key: QueryKey::from("drop-clear"),
                            value: serde_json::json!("b"),
                            updated_at: 2,
                        },
                    ],
                    mutations: Vec::new(),
                },
            );
            client.remove("drop-remove");
            let after_remove: Vec<String> = dehydrate(&client)
                .queries
                .into_iter()
                .map(|q| q.key.to_path())
                .collect();
            client.clear();
            let after_clear = dehydrate(&client).queries.len();
            res.set(format!("{}|{}", after_remove.join(","), after_clear));
        }))
}

#[cfg(feature = "persist")]
#[test]
fn clear_and_remove_drop_unopened_hydrated_queries() {
    let mut app = start(Root::of::<ClearHydratedApp>());
    app.wait_for("text:run").unwrap();
    app.press("text:run").unwrap();
    app.wait_for("text:res drop-clear|0").unwrap();
}

static SHARED_ENABLED_FETCHES: AtomicUsize = AtomicUsize::new(0);

#[component]
pub fn SharedEnabledApp() -> impl IntoElement {
    let a = use_query_with::<usize, String, _, _>(
        "shared-enabled",
        QueryOptions::new().enabled(|| true),
        |_| async { Ok(SHARED_ENABLED_FETCHES.fetch_add(1, Ordering::SeqCst) + 1) },
    );
    let _b = use_query_with::<usize, String, _, _>(
        "shared-enabled",
        QueryOptions::new().enabled(|| false),
        |_| async { Ok(SHARED_ENABLED_FETCHES.fetch_add(1, Ordering::SeqCst) + 1) },
    );
    view()
        .child(text(move || format!("val {}", a.data().unwrap_or(0))))
        .child(text("invalidate").on_press(move || query_client().invalidate("shared-enabled")))
}

#[test]
fn disabled_observer_does_not_suppress_enabled_sibling() {
    SHARED_ENABLED_FETCHES.store(0, Ordering::SeqCst);
    let mut app = start(Root::of::<SharedEnabledApp>());
    app.wait_for("text:val 1").unwrap();
    app.press("text:invalidate").unwrap();
    app.wait_for("text:val 2").unwrap();
}
