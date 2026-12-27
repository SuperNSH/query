use std::time::{Duration, SystemTime};

use nsh_core::platform::Lifecycle;
use nsh_core::prelude::*;
use nsh_engine::{Clock, EngineConfig, Root};
use nsh_query::{
    InfiniteQueryOptions, MutateOptions, MutationOptions, QueryFilters, QueryOptions, RetryPolicy,
    online_manager, query_client, use_infinite_query, use_mutation_with, use_mutation_with_context,
    use_query_manual, use_query_with,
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

fn background(app: &mut Headless) {
    app.set_environment("background", |e| e.lifecycle = Lifecycle::Background)
        .unwrap();
}

fn foreground(app: &mut Headless) {
    app.set_environment("active", |e| e.lifecycle = Lifecycle::Active)
        .unwrap();
}

fn note(log: Signal<String>, entry: String) {
    log.update(|s| {
        s.push_str(&entry);
        s.push(';');
    });
}

#[component]
pub fn RefreshDuringPageApp() -> impl IntoElement {
    let pages = use_infinite_query::<u32, u32, String, _, _>(
        "audit-stuck",
        InfiniteQueryOptions::new(1_u32, |page: &u32| Some(page + 1)),
        |page, _| async move {
            timer(ms(100)).await;
            Ok(page)
        },
    );
    view()
        .child(text(move || format!("pages {}", pages.page_count())))
        .child(text(move || {
            format!("next {}", pages.is_fetching_next_page())
        }))
        .child(text("more").on_press(move || pages.fetch_next_page()))
        .child(text("refetch").on_press(move || pages.refetch()))
        .child(text("cancel").on_press(|| query_client().cancel("audit-stuck")))
}

#[test]
fn a12_a_refresh_during_a_page_load_does_not_block_later_pages() {
    let mut app = start(Root::of::<RefreshDuringPageApp>());
    app.run_for(ms(150)).unwrap();
    app.wait_for("text:pages 1").unwrap();
    app.press("text:more").unwrap();
    app.run_for(ms(10)).unwrap();
    app.press("text:refetch").unwrap();
    app.run_for(ms(300)).unwrap();
    app.press("text:more").unwrap();
    app.run_for(ms(300)).unwrap();
    assert!(app.shows("pages 2"));
    assert!(app.shows("next false"));
}

#[test]
fn a12_a_cancelled_page_load_can_be_asked_for_again() {
    let mut app = start(Root::of::<RefreshDuringPageApp>());
    app.run_for(ms(150)).unwrap();
    app.wait_for("text:pages 1").unwrap();
    app.press("text:more").unwrap();
    app.run_for(ms(10)).unwrap();
    app.press("text:cancel").unwrap();
    app.run_for(ms(10)).unwrap();
    assert!(app.shows("next false"));
    app.press("text:more").unwrap();
    app.run_for(ms(150)).unwrap();
    assert!(app.shows("pages 2"));
}

#[component]
pub fn DisabledApp() -> impl IntoElement {
    let on = signal(false);
    let loads = signal(0_u32);
    let query = use_query_with::<u32, String, _, _>(
        "audit-disabled",
        QueryOptions::new()
            .enabled(move || on.get())
            .refetch_interval(seconds(10)),
        move |_| async move {
            loads.update(|n| *n += 1);
            Ok(1)
        },
    );
    view()
        .child(text(move || format!("loads {}", loads.get())))
        .child(text(move || format!("data {}", query.data().unwrap_or(0))))
        .child(text("enable").on_press(move || on.set(true)))
        .child(text("disable").on_press(move || on.set(false)))
        .child(text("invalidate").on_press(|| query_client().invalidate("audit-disabled")))
        .child(
            text("refetch all")
                .on_press(|| query_client().refetch_queries(QueryFilters::default())),
        )
        .child(text("reset").on_press(|| query_client().reset_queries(QueryFilters::default())))
        .child(text("offline").on_press(|| online_manager().set_online(false)))
        .child(text("online").on_press(|| online_manager().set_online(true)))
}

fn poke(app: &mut Headless) {
    app.press("text:invalidate").unwrap();
    app.press("text:refetch all").unwrap();
    app.press("text:reset").unwrap();
    app.press("text:offline").unwrap();
    app.press("text:online").unwrap();
    background(app);
    app.run_for(seconds(61)).unwrap();
    foreground(app);
    app.run_for(seconds(61)).unwrap();
}

#[test]
fn a6_a_disabled_query_makes_no_automatic_request() {
    let mut app = start(Root::of::<DisabledApp>());
    app.wait_for("text:loads 0").unwrap();
    poke(&mut app);
    assert!(app.shows("loads 0"));
    app.press("text:enable").unwrap();
    app.wait_for("text:data 1").unwrap();
    assert!(app.shows("loads 1"));
    app.press("text:disable").unwrap();
    app.run_for(ms(10)).unwrap();
    app.press("text:invalidate").unwrap();
    app.press("text:refetch all").unwrap();
    app.run_for(seconds(61)).unwrap();
    assert!(app.shows("loads 1"));
}

#[component]
pub fn ManualApp() -> impl IntoElement {
    let loads = signal(0_u32);
    let query = use_query_manual::<u32, String, _, _>("audit-manual", move |_| async move {
        loads.update(|n| *n += 1);
        Ok(1)
    });
    view()
        .child(text(move || format!("loads {}", loads.get())))
        .child(text("ask").on_press(move || query.refetch()))
        .child(text("invalidate").on_press(|| query_client().invalidate("audit-manual")))
        .child(
            text("refetch all")
                .on_press(|| query_client().refetch_queries(QueryFilters::default())),
        )
        .child(text("reset").on_press(|| query_client().reset_queries(QueryFilters::default())))
        .child(text("offline").on_press(|| online_manager().set_online(false)))
        .child(text("online").on_press(|| online_manager().set_online(true)))
}

#[test]
fn a6_a_manual_query_runs_only_when_asked() {
    let mut app = start(Root::of::<ManualApp>());
    app.wait_for("text:loads 0").unwrap();
    poke(&mut app);
    assert!(app.shows("loads 0"));
    app.press("text:ask").unwrap();
    app.wait_for("text:loads 1").unwrap();
}

#[component]
pub fn SupersededApp() -> impl IntoElement {
    let log = signal(String::new());
    let calls = signal(String::new());
    let options = MutationOptions::new()
        .on_mutate(|v: &u32| format!("ctx{v}"))
        .on_success_ctx(move |_: &u32, v: &u32, c: &String| note(log, format!("ok {v} {c}")))
        .on_settled(move |v: &u32| note(log, format!("settled {v}")));
    let save = use_mutation_with_context::<u32, u32, String, String, _, _>(
        options,
        |v, signal| async move {
            timer(ms(if v == 1 { 200 } else { 50 })).await;
            if signal.is_cancelled() {
                return Err("cancelled".to_owned());
            }
            Ok(v)
        },
    );
    let per_call = move || {
        MutateOptions::new().on_success(move |_: &u32, v: &u32| note(calls, format!("call {v}")))
    };
    view()
        .child(text(move || format!("log {}", log.get())))
        .child(text(move || format!("calls {}", calls.get())))
        .child(text(move || format!("data {}", save.data().unwrap_or(0))))
        .child(text("save").on_press(move || {
            save.mutate_with(1, per_call());
            save.mutate_with(2, per_call());
        }))
}

#[test]
fn a7_a_newer_mutate_keeps_the_callbacks_of_the_older_one() {
    let mut app = start(Root::of::<SupersededApp>());
    app.wait_for("text:data 0").unwrap();
    app.press("text:save").unwrap();
    app.run_for(ms(400)).unwrap();
    assert!(app.shows("log ok 2 ctx2;settled 2;ok 1 ctx1;settled 1;"));
    assert!(app.shows("calls call 2;"));
    assert!(app.shows("data 2"));
}

#[component]
pub fn ScopedApp() -> impl IntoElement {
    let log = signal(String::new());
    let options = MutationOptions::new()
        .scope("audit-scope")
        .on_success(move |_: &u32, v: &u32| note(log, format!("ok {v}")));
    let save = use_mutation_with::<u32, u32, String, _, _>(options, |v, _| async move {
        timer(ms(50)).await;
        Ok(v)
    });
    view()
        .child(text(move || format!("log {}", log.get())))
        .child(text("save").on_press(move || {
            save.mutate(1);
            save.mutate(2);
        }))
}

#[test]
fn a7_scoped_calls_on_one_handle_all_run_their_callbacks() {
    let mut app = start(Root::of::<ScopedApp>());
    app.wait_for("text:save").unwrap();
    app.press("text:save").unwrap();
    app.run_for(ms(400)).unwrap();
    assert!(app.shows("log ok 1;ok 2;"));
}

#[component]
pub fn SupersededInvalidateApp() -> impl IntoElement {
    let loads = signal(0_u32);
    let count = use_query_with::<u32, String, _, _>(
        "audit-invalidated",
        QueryOptions::new(),
        move |_| async move {
            loads.update(|n| *n += 1);
            Ok(1)
        },
    );
    let save = use_mutation_with::<u32, u32, String, _, _>(
        MutationOptions::new().invalidates("audit-invalidated"),
        |v, _| async move {
            timer(ms(if v == 1 { 200 } else { 50 })).await;
            if v == 1 { Ok(v) } else { Err("no".to_owned()) }
        },
    );
    view()
        .child(text(move || format!("loads {}", loads.get())))
        .child(text(move || format!("data {}", count.data().unwrap_or(0))))
        .child(text("save").on_press(move || {
            save.mutate(1);
            save.mutate(2);
        }))
}

#[test]
fn a7_a_superseded_success_still_invalidates() {
    let mut app = start(Root::of::<SupersededInvalidateApp>());
    app.wait_for("text:data 1").unwrap();
    app.press("text:save").unwrap();
    app.run_for(ms(400)).unwrap();
    assert!(app.shows("loads 2"));
}

#[component]
pub fn KeptSettingsApp() -> impl IntoElement {
    let loads = signal(0_u32);
    let query = use_query_with::<String, String, _, _>(
        "audit-settings",
        QueryOptions::new().retry(RetryPolicy::no_retries()),
        move |_| async move {
            loads.update(|n| *n += 1);
            if loads.get_untracked() == 1 {
                Ok("observer".to_owned())
            } else {
                Err("down".to_owned())
            }
        },
    );
    view()
        .child(text(move || format!("loads {}", loads.get())))
        .child(text(move || {
            format!("data {}", query.data().unwrap_or_default())
        }))
        .child(text("write").on_press(|| {
            query_client().set_query_data::<String, String>("audit-settings", "written".to_owned());
        }))
        .child(text("refetch").on_press(move || query.refetch()))
}

#[test]
fn a11_set_query_data_keeps_the_retry_setting() {
    let mut app = start(Root::of::<KeptSettingsApp>());
    app.wait_for("text:data observer").unwrap();
    app.press("text:write").unwrap();
    app.wait_for("text:data written").unwrap();
    app.press("text:refetch").unwrap();
    app.run_for(seconds(60)).unwrap();
    assert!(app.shows("loads 2"));
}

#[component]
pub fn KeptFetcherApp() -> impl IntoElement {
    let loads = signal(0_u32);
    let query = use_query_with::<String, String, _, _>(
        "audit-fetcher",
        QueryOptions::new(),
        move |_| async move {
            loads.update(|n| *n += 1);
            Ok(format!("observer {}", loads.get_untracked()))
        },
    );
    view()
        .child(text(move || {
            format!("data {}", query.data().unwrap_or_default())
        }))
        .child(text("prefetch").on_press(|| {
            query_client().prefetch("audit-fetcher", QueryOptions::new(), |_| async {
                Ok::<String, String>("prefetch".to_owned())
            });
        }))
        .child(text("refetch").on_press(move || query.refetch()))
}

#[test]
fn a11_prefetch_keeps_the_fetcher_of_a_mounted_query() {
    let mut app = start(Root::of::<KeptFetcherApp>());
    app.wait_for("text:data observer 1").unwrap();
    app.press("text:prefetch").unwrap();
    app.press("text:refetch").unwrap();
    app.run_for(ms(50)).unwrap();
    assert!(app.shows("data observer 2"));
}

fn failing_reader(loads: Signal<u32>) -> impl IntoElement {
    let query = use_query_with::<u32, String, _, _>(
        "audit-one-shot",
        QueryOptions::new(),
        move |_| async move {
            loads.update(|n| *n += 1);
            Err("down".to_owned())
        },
    );
    text(move || format!("failed {}", query.is_failure()))
}

#[component]
pub fn OneShotApp() -> impl IntoElement {
    let loads = signal(0_u32);
    let shown = signal(false);
    view()
        .child(text(move || format!("loads {}", loads.get())))
        .child(text("seed").on_press(|| {
            query_client().set_query_data::<u32, String>("audit-one-shot", 0);
        }))
        .child(text("query").on_press(move || {
            spawn(async move {
                let _ = query_client()
                    .query::<u32, String, _, _>(
                        "audit-one-shot",
                        QueryOptions::new(),
                        move |_| async move {
                            loads.update(|n| *n += 1);
                            Err("down".to_owned())
                        },
                    )
                    .await;
            });
        }))
        .child(text("open").on_press(move || shown.set(true)))
        .child(when(move || shown.get(), move || failing_reader(loads)))
}

#[test]
fn a11_a_one_shot_query_on_an_existing_entry_does_not_retry() {
    let mut app = start(Root::of::<OneShotApp>());
    app.wait_for("text:loads 0").unwrap();
    app.press("text:seed").unwrap();
    app.run_for(seconds(61)).unwrap();
    app.press("text:query").unwrap();
    app.run_for(seconds(60)).unwrap();
    assert!(app.shows("loads 1"));
}

#[test]
fn a11_a_one_shot_query_does_not_turn_off_retries_for_a_later_observer() {
    let mut app = start(Root::of::<OneShotApp>());
    app.wait_for("text:loads 0").unwrap();
    app.press("text:query").unwrap();
    app.run_for(ms(50)).unwrap();
    assert!(app.shows("loads 1"));
    app.press("text:open").unwrap();
    app.run_for(seconds(60)).unwrap();
    assert!(app.shows("loads 5"));
}

fn feed(loads: Signal<u32>) -> impl IntoElement {
    let pages = use_infinite_query::<u32, u32, String, _, _>(
        "audit-feed",
        InfiniteQueryOptions::new(1_u32, |_: &u32| None),
        move |page, _| async move {
            loads.update(|n| *n += 1);
            Ok(page)
        },
    );
    view()
        .child(text(move || format!("pages {}", pages.page_count())))
        .child(text(move || {
            format!("state {} {}", pages.is_paused(), pages.is_fetching())
        }))
        .child(text("refetch").on_press(move || pages.refetch()))
}

#[component]
pub fn FeedApp() -> impl IntoElement {
    let loads = signal(0_u32);
    let shown = signal(true);
    view()
        .child(text(move || format!("loads {}", loads.get())))
        .child(text("toggle").on_press(move || shown.update(|s| *s = !*s)))
        .child(text("offline").on_press(|| online_manager().set_online(false)))
        .child(text("online").on_press(|| online_manager().set_online(true)))
        .child(when(move || shown.get(), move || feed(loads)))
}

fn loaded_feed() -> Headless {
    let mut app = start(Root::of::<FeedApp>());
    app.wait_for("text:pages 1").unwrap();
    assert!(app.shows("loads 1"));
    app
}

#[test]
fn a13_fresh_infinite_pages_are_kept_on_remount_and_foreground() {
    let mut app = loaded_feed();
    app.press("text:toggle").unwrap();
    app.run_for(seconds(5)).unwrap();
    app.press("text:toggle").unwrap();
    background(&mut app);
    foreground(&mut app);
    app.run_for(ms(50)).unwrap();
    assert!(app.shows("loads 1"));
}

#[test]
fn a13_stale_infinite_pages_refresh_on_remount() {
    let mut app = loaded_feed();
    app.press("text:toggle").unwrap();
    app.run_for(seconds(61)).unwrap();
    app.press("text:toggle").unwrap();
    app.run_for(ms(50)).unwrap();
    assert!(app.shows("loads 2"));
}

#[test]
fn a13_stale_infinite_pages_refresh_on_foreground() {
    let mut app = loaded_feed();
    background(&mut app);
    app.run_for(seconds(61)).unwrap();
    foreground(&mut app);
    app.run_for(ms(50)).unwrap();
    assert!(app.shows("loads 2"));
}

#[test]
fn a13_stale_infinite_pages_refresh_on_reconnect() {
    let mut app = loaded_feed();
    app.press("text:offline").unwrap();
    app.run_for(seconds(61)).unwrap();
    app.press("text:online").unwrap();
    app.run_for(ms(50)).unwrap();
    assert!(app.shows("loads 2"));
}

#[test]
fn a13_an_infinite_refresh_pauses_offline() {
    let mut app = loaded_feed();
    app.press("text:offline").unwrap();
    app.press("text:refetch").unwrap();
    app.run_for(seconds(5)).unwrap();
    assert!(app.shows("loads 1"));
    assert!(app.shows("state true false"));
    app.press("text:online").unwrap();
    app.run_for(ms(50)).unwrap();
    assert!(app.shows("loads 2"));
}

fn short_lived_reader(loads: Signal<u32>) -> impl IntoElement {
    let query = use_query_with::<u32, String, _, _>(
        "audit-stale-time",
        QueryOptions::new().stale_time(seconds(1)),
        move |_| async move {
            loads.update(|n| *n += 1);
            Ok(1)
        },
    );
    text(move || format!("child {}", query.data().unwrap_or(0)))
}

#[component]
pub fn StaleTimeApp() -> impl IntoElement {
    let loads = signal(0_u32);
    let shown = signal(false);
    let parent = use_query_with::<u32, String, _, _>(
        "audit-stale-time",
        QueryOptions::new().stale_time(seconds(3600)),
        move |_| async move {
            loads.update(|n| *n += 1);
            Ok(1)
        },
    );
    view()
        .child(text(move || format!("loads {}", loads.get())))
        .child(text(move || format!("data {}", parent.data().unwrap_or(0))))
        .child(text("open").on_press(move || shown.set(true)))
        .child(when(move || shown.get(), move || short_lived_reader(loads)))
}

#[test]
fn b12_a_later_observer_uses_its_own_stale_time() {
    let mut app = start(Root::of::<StaleTimeApp>());
    app.wait_for("text:data 1").unwrap();
    app.run_for(seconds(10)).unwrap();
    app.press("text:open").unwrap();
    app.run_for(ms(50)).unwrap();
    assert!(app.shows("loads 2"));
}

#[component]
pub fn ErrorDuringRefetchApp() -> impl IntoElement {
    let loads = signal(0_u32);
    let empty = use_query_with::<u32, String, _, _>(
        "audit-error-empty",
        QueryOptions::new().retry(RetryPolicy::no_retries()),
        |_| async {
            timer(ms(100)).await;
            Err("down".to_owned())
        },
    );
    let kept = use_query_with::<u32, String, _, _>(
        "audit-error-kept",
        QueryOptions::new().retry(RetryPolicy::no_retries()),
        move |_| async move {
            loads.update(|n| *n += 1);
            let call = loads.get_untracked();
            timer(ms(100)).await;
            if call == 1 {
                Ok(1)
            } else {
                Err("gone".to_owned())
            }
        },
    );
    view()
        .child(text(move || {
            format!("empty {:?} {:?}", empty.status_v5(), empty.error())
        }))
        .child(text(move || {
            format!("kept {:?} {:?}", kept.status_v5(), kept.error())
        }))
        .child(text(move || format!("core {:?}", kept.status())))
        .child(text("refetch empty").on_press(move || empty.refetch()))
        .child(text("refetch kept").on_press(move || kept.refetch()))
        .child(text("cancel").on_press(|| {
            query_client().cancel("audit-error-empty");
            query_client().cancel("audit-error-kept");
        }))
}

#[test]
fn b12_status_and_error_agree_while_refetching() {
    let mut app = start(Root::of::<ErrorDuringRefetchApp>());
    app.run_for(ms(150)).unwrap();
    app.press("text:refetch kept").unwrap();
    app.run_for(ms(150)).unwrap();
    app.wait_for("text:kept Error Some(\"gone\")").unwrap();
    app.wait_for("text:empty Error Some(\"down\")").unwrap();

    app.press("text:refetch empty").unwrap();
    app.press("text:refetch kept").unwrap();
    app.run_for(ms(10)).unwrap();
    assert!(app.shows("empty Pending None"));
    assert!(app.shows("kept Error Some(\"gone\")"));

    app.press("text:cancel").unwrap();
    app.run_for(ms(10)).unwrap();
    assert!(app.shows("empty Error Some(\"down\")"));
    assert!(app.shows("kept Error Some(\"gone\")"));
}

#[component]
pub fn CancelledRefetchApp() -> impl IntoElement {
    let query =
        use_query_with::<u32, String, _, _>("audit-cancelled", QueryOptions::new(), |_| async {
            timer(ms(100)).await;
            Ok(1)
        });
    view()
        .child(text(move || format!("core {:?}", query.status())))
        .child(text("refetch").on_press(move || query.refetch()))
        .child(text("cancel").on_press(|| query_client().cancel("audit-cancelled")))
}

#[test]
fn b12_a_cancelled_refetch_leaves_the_loading_status() {
    let mut app = start(Root::of::<CancelledRefetchApp>());
    app.run_for(ms(150)).unwrap();
    app.wait_for("text:core Success").unwrap();
    app.press("text:refetch").unwrap();
    app.run_for(ms(10)).unwrap();
    app.press("text:cancel").unwrap();
    app.run_for(ms(10)).unwrap();
    assert!(app.shows("core Success"));
}

#[cfg(feature = "persist")]
mod persisted {
    use nsh_core::storage::Storage;
    use nsh_query::{
        DehydratedQuery, DehydratedState, PersistOptions, QueryConfig, QueryKey, dehydrate,
        hydrate, persist_to_storage_with, use_query_config,
    };

    use super::*;

    fn seed() {
        seed_at(1_767_258_000_000);
    }

    fn seed_at(updated_at: u64) {
        hydrate(
            &query_client(),
            DehydratedState {
                queries: vec![DehydratedQuery {
                    key: QueryKey::from("audit-saved"),
                    value: serde_json::json!("old"),
                    updated_at,
                }],
                mutations: Vec::new(),
            },
        );
    }

    fn reader() -> impl IntoElement {
        let loads = signal(0_u32);
        let config = QueryConfig::<String, String>::from(
            QueryOptions::new()
                .gc_time(seconds(1))
                .retry(RetryPolicy::no_retries()),
        )
        .persist();
        let query =
            use_query_config::<String, String, _, _>("audit-saved", config, move |_| async move {
                loads.update(|n| *n += 1);
                let call = loads.get_untracked();
                timer(ms(100)).await;
                if call == 1 {
                    Ok("new".to_owned())
                } else {
                    Err("down".to_owned())
                }
            });
        view()
            .child(text(move || {
                format!("data {}", query.data().unwrap_or_default())
            }))
            .child(text(move || format!("failed {}", query.is_failure())))
            .child(text("refetch").on_press(move || query.refetch()))
    }

    #[component]
    pub fn SavedApp() -> impl IntoElement {
        let shown = signal(false);
        let count = signal(0_usize);
        let stored = signal(String::from("unsaved"));
        view()
            .child(text(move || format!("saved {}", count.get())))
            .child(text(move || stored.get()))
            .child(text("seed old").on_press(|| seed_at(1_767_258_000_000 - 2 * 86_400_000)))
            .child(text("store").on_press(move || {
                let options = PersistOptions::new().max_age(seconds(86_400));
                let written = persist_to_storage_with(&query_client(), "audit-store", &options);
                let kept = Storage::get_item("audit-store")
                    .is_some_and(|text| text.contains("audit-saved"));
                stored.set(format!("stored {} {kept}", written.is_ok()));
            }))
            .child(text("seed").on_press(seed))
            .child(text("clear").on_press(|| query_client().clear()))
            .child(text("reset").on_press(|| query_client().reset_queries(QueryFilters::default())))
            .child(text("toggle").on_press(move || shown.update(|s| *s = !*s)))
            .child(
                text("save").on_press(move || count.set(dehydrate(&query_client()).queries.len())),
            )
            .child(when(move || shown.get(), reader))
    }

    #[test]
    fn a3_a_restored_query_nobody_opened_is_saved_again() {
        let mut app = start(Root::of::<SavedApp>());
        app.wait_for("text:saved 0").unwrap();
        app.press("text:seed").unwrap();
        app.press("text:save").unwrap();
        app.wait_for("text:saved 1").unwrap();
    }

    #[test]
    fn a3_a_collected_query_is_saved_again() {
        let mut app = start(Root::of::<SavedApp>());
        app.wait_for("text:saved 0").unwrap();
        app.press("text:toggle").unwrap();
        app.run_for(ms(150)).unwrap();
        app.wait_for("text:data new").unwrap();
        app.press("text:toggle").unwrap();
        app.run_for(seconds(5)).unwrap();
        app.press("text:save").unwrap();
        app.wait_for("text:saved 1").unwrap();
    }

    #[test]
    fn a3_reset_queries_forgets_a_collected_query() {
        let mut app = start(Root::of::<SavedApp>());
        app.wait_for("text:saved 0").unwrap();
        app.press("text:toggle").unwrap();
        app.run_for(ms(150)).unwrap();
        app.press("text:toggle").unwrap();
        app.run_for(seconds(5)).unwrap();
        app.press("text:reset").unwrap();
        app.press("text:save").unwrap();
        app.run_for(ms(10)).unwrap();
        assert!(app.shows("saved 0"));
    }

    #[test]
    fn a3_a_failed_refetch_does_not_drop_the_saved_data() {
        let mut app = start(Root::of::<SavedApp>());
        app.wait_for("text:saved 0").unwrap();
        app.press("text:toggle").unwrap();
        app.run_for(ms(150)).unwrap();
        app.press("text:refetch").unwrap();
        app.run_for(ms(150)).unwrap();
        app.wait_for("text:failed true").unwrap();
        app.press("text:save").unwrap();
        app.wait_for("text:saved 1").unwrap();
    }

    #[test]
    fn a3_saving_again_does_not_keep_unopened_data_past_max_age() {
        let mut app = start(Root::of::<SavedApp>());
        app.wait_for("text:saved 0").unwrap();
        app.press("text:seed old").unwrap();
        app.press("text:store").unwrap();
        app.wait_for("text:stored true false").unwrap();
    }

    #[test]
    fn a14_clear_forgets_restored_data_that_was_not_opened() {
        let mut app = start(Root::of::<SavedApp>());
        app.wait_for("text:saved 0").unwrap();
        app.press("text:seed").unwrap();
        app.press("text:clear").unwrap();
        app.press("text:toggle").unwrap();
        app.run_for(ms(10)).unwrap();
        assert!(!app.shows("data old"));
        app.press("text:save").unwrap();
        app.wait_for("text:saved 0").unwrap();
    }
}
