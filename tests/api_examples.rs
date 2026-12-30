#![cfg(feature = "persist")]

use std::time::{Duration, SystemTime};

use nsh_core::prelude::*;
use nsh_engine::{Clock, EngineConfig, Root};
use nsh_query::{
    FetchQueryError, InfiniteQueryOptions, MutationOptions, Query, QueryConfig, QueryOptions,
    persist_to_storage, query_client, restore_from_storage, use_infinite_query, use_mutation,
    use_mutation_with, use_queries, use_query, use_query_config, use_query_with,
};
use nsh_testing::Headless;

#[derive(Clone)]
struct TodoPage {
    items: Vec<String>,
    next: Option<u32>,
}

async fn fetch_todos() -> Result<Vec<String>, String> {
    Ok(vec!["Buy milk".to_owned(), "Call Ada".to_owned()])
}

async fn fetch_todo(id: String) -> Result<String, String> {
    Ok(format!("Todo {id}"))
}

async fn fetch_page(page: u32) -> Result<TodoPage, String> {
    Ok(TodoPage {
        items: vec![format!("Todo {page}")],
        next: (page < 2).then_some(page + 1),
    })
}

async fn save_todo(title: String) -> Result<String, String> {
    Ok(title)
}

// #region use-query
fn todos() -> impl IntoElement {
    let todos = use_query::<Vec<String>, String, _, _>("todos", |_ctx| fetch_todos());
    text(move || match todos.data() {
        Some(list) => format!("{} todos", list.len()),
        None => "Loading...".to_owned(),
    })
}
// #endregion use-query

// #region use-query-with
fn fresh_todos() -> Query<Vec<String>, String> {
    let options = QueryOptions::new()
        .stale_time(Duration::from_secs(30))
        .refetch_interval(Duration::from_secs(60));
    use_query_with("fresh-todos", options, |_ctx| fetch_todos())
}
// #endregion use-query-with

// #region use-queries
fn todos_by_id() -> Vec<Query<String, String>> {
    let queries = vec![
        (["todo", "1"], QueryOptions::new()),
        (["todo", "2"], QueryOptions::new()),
    ];
    use_queries(queries, |ctx| fetch_todo(ctx.key.parts()[1].to_string()))
}
// #endregion use-queries

// #region use-infinite-query
fn feed() -> impl IntoElement {
    let feed = use_infinite_query::<u32, TodoPage, String, _, _>(
        "feed",
        InfiniteQueryOptions::new(1, |page: &TodoPage| page.next),
        |page, _ctx| fetch_page(page),
    );
    text(move || {
        let count: usize = feed.pages().iter().map(|page| page.items.len()).sum();
        format!("{count} loaded")
    })
    .on_press(move || feed.fetch_next_page())
}
// #endregion use-infinite-query

// #region use-mutation-with
fn add_todo() -> impl IntoElement {
    let add = use_mutation_with::<String, String, String, _, _>(
        MutationOptions::new().invalidates("todos"),
        |title, _signal| save_todo(title),
    );
    text(move || if add.is_pending() { "Saving..." } else { "Add" })
        .on_press(move || add.mutate("Buy milk".to_owned()))
}
// #endregion use-mutation-with

// #region mutate-async
fn add_and_report() -> impl IntoElement {
    let add = use_mutation::<String, String, String, _, _>(|title, _signal| save_todo(title));
    let message = signal(String::from("Not saved"));
    text(move || message.get()).on_press(move || {
        spawn(async move {
            match add.mutate_async("Buy milk".to_owned()).await {
                Some(Ok(title)) => message.set(format!("Saved {title}")),
                Some(Err(error)) => message.set(error),
                None => {}
            }
        });
    })
}
// #endregion mutate-async

// #region query-client
fn remove_todo(title: String) {
    let client = query_client();
    client.update_query_data::<Vec<String>, String>("todos", |todos| {
        todos.map(|list| {
            list.iter()
                .filter(|todo| **todo != title)
                .cloned()
                .collect()
        })
    });
    client.invalidate("todos");
}
// #endregion query-client

// #region fetch-query
async fn load_todos() -> Result<Vec<String>, FetchQueryError<String>> {
    query_client()
        .fetch_query("loaded-todos", QueryOptions::new(), |_ctx| fetch_todos())
        .await
}
// #endregion fetch-query

// #region persist
fn saved_todos() -> Query<Vec<String>, String> {
    let config = QueryConfig::<Vec<String>, String>::new().persist();
    use_query_config("saved-todos", config, |_ctx| fetch_todos())
}

fn save_cache() -> bool {
    persist_to_storage(&query_client(), "app-cache").is_ok()
}

fn restore_cache() -> bool {
    restore_from_storage(&query_client(), "app-cache")
}
// #endregion persist

#[component]
pub fn Examples() -> impl IntoElement {
    let fresh = fresh_todos();
    let by_id = todos_by_id();
    let saved = saved_todos();
    let report = signal(String::from("report none"));
    view()
        .child(todos())
        .child(feed())
        .child(add_todo())
        .child(add_and_report())
        .child(text(move || {
            format!("fresh {}", fresh.data().unwrap_or_default().len())
        }))
        .child(text(move || {
            let titles: Vec<String> = by_id.iter().filter_map(|todo| todo.data()).collect();
            format!("by id {}", titles.join(", "))
        }))
        .child(text(move || {
            format!("saved {}", saved.data().unwrap_or_default().len())
        }))
        .child(text(move || report.get()))
        .child(text("load").on_press(move || {
            spawn(async move {
                let count = load_todos().await.map(|list| list.len());
                report.set(format!("report {count:?}"));
            });
        }))
        .child(text("remove").on_press(|| remove_todo("Buy milk".to_owned())))
        .child(text("persist").on_press(move || {
            report.set(format!("report {} {}", save_cache(), restore_cache()));
        }))
}

#[test]
fn the_reference_examples_run() {
    let mut config = EngineConfig::new(Root::of::<Examples>());
    config.clock = Clock::manual(SystemTime::UNIX_EPOCH + Duration::from_secs(1_767_258_000));
    let mut app = Headless::start(config).unwrap();
    app.wait_for("text:2 todos").unwrap();
    app.wait_for("text:fresh 2").unwrap();
    app.wait_for("text:by id Todo 1, Todo 2").unwrap();
    app.wait_for("text:saved 2").unwrap();
    app.press("text:1 loaded").unwrap();
    app.wait_for("text:2 loaded").unwrap();
    app.press("text:Not saved").unwrap();
    app.wait_for("text:Saved Buy milk").unwrap();
    app.press("text:load").unwrap();
    app.wait_for("text:report Ok(2)").unwrap();
    app.press("text:persist").unwrap();
    app.wait_for("text:report true true").unwrap();
}
