---
title: Testing with a Manual Clock
summary: Test stale times, retries, GC timers, debouncing, and offline flows deterministically without real network or real time.
---

<!-- sample-pair: examples/docs-tsx/tests/guide_testing.test.tsx | examples/docs-rust/tests/docs.rs -->
```tsx
import { expect, open, test } from "nsh/test";

test("a remount refetches only once the data is stale", async () => {
  let count = 0;
  const app = await open("../src/guide_testing_screen.tsx", {
    clock: {},
    network: {
      "GET https://api.example.com/todos": () => ({ body: [`item-${++count}`] }),
    },
  });
  await app.waitFor("text:item-1");

  await app.press("text:Hide");
  await app.press("text:Show");
  await app.waitFor("text:item-1");
  expect(app.requests().length).toBe(1);

  await app.press("text:Hide");
  await app.clock!.runFor(31_000);
  await app.press("text:Show");
  await app.waitFor("text:item-2");
  expect(app.requests().length).toBe(2);
});
```
```rust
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
```

## Rules for reliable tests

- **No real network**: pass `network: { "GET https://api.example.com/...": ... }` in TSX (`nsh/test`), or use fake async fetchers / fake `HttpBackend` in Rust.
- **No real time**: pass `clock: {}` in TSX `open(...)` or `Clock::manual(SystemTime::UNIX_EPOCH + ...)` in Rust `EngineConfig`. Advance time explicitly with `app.clock!.runFor(ms)` (TSX) or `app.run_for(Duration)` (Rust).
- **Test through the UI**: assert rendered text (`app.waitFor("text:...")` / `app.wait_for("text:...")`) and press controls (`app.press(...)`) instead of peeking at internal state.
- **Test lifecycle changes**: use `app.setLifecycle("background")` / `"active"` / `"inactive"` in TSX, or `app.set_environment("background", |e| e.lifecycle = Lifecycle::Background)` in Rust. To verify focus refetching on return from background, transition to `background`, advance the manual clock past `staleTime` / `stale_time`, transition back to `active`, and assert the new request count or updated text.
- **Test persistence across restarts**: in TSX, capture `const stored = app.storage();` from the first `open(...)` and pass `{ storage: stored }` into a second `open(...)`.
- **Keep each test isolated**: in Rust, `query_client()` is scoped to the NSH surface; use unique query keys or call `query_client().clear()` when tests share a surface.

## Next steps

- [Diagnostics and debugging](/query/latest/docs/guides/diagnostics/)
- [Stale time, GC, and refetching](/query/latest/docs/guides/stale-gc-and-refetching/)
