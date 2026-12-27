---
title: Testing with a Manual Clock
summary: Test stale times, retries, GC timers, debouncing, and offline flows deterministically without real network or real time.
---

The test below opens a screen, hides it and shows it again. While the data is fresh the screen reuses it. After 31 seconds it is stale, so showing the screen sends a second request.

The screen:

<!-- sample-pair: examples/docs-tsx/src/guide_testing_screen.tsx | examples/docs-rust/src/guide_testing_screen.rs -->
```tsx
import { mount, signal, Text, View } from "nsh";
import { createQuery, QueryClient, QueryClientProvider } from "nsh-query";

const client = new QueryClient();

function Todos() {
  const todos = createQuery<string[]>(() => ({
    queryKey: ["todos"],
    queryFn: ({ signal }) =>
      fetch("https://api.example.com/todos", { signal }).then((r) => r.json() as Promise<string[]>),
    staleTime: 30_000,
  }));

  return <Text>{todos.data?.join(", ") ?? "Loading..."}</Text>;
}

function TestingScreen() {
  const shown = signal(true);

  return (
    <View class="gap-2 p-4">
      <Text role="button" onPress={() => shown.set(!shown())}>
        {shown() ? "Hide" : "Show"}
      </Text>
      {shown() ? <Todos /> : null}
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <TestingScreen />
  </QueryClientProvider>
));
```
```rust
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{QueryOptions, use_query_with};

static REQUESTS: AtomicUsize = AtomicUsize::new(0);

#[component]
pub fn Todos() -> impl IntoElement {
    let todos = use_query_with::<String, String, _, _>(
        "todos",
        QueryOptions::new().stale_time(Duration::from_secs(30)),
        |_ctx| async {
            let request = REQUESTS.fetch_add(1, Ordering::SeqCst) + 1;
            Ok(format!("item-{request}"))
        },
    );

    text(move || todos.data().unwrap_or_else(|| "Loading...".to_owned()))
}

#[component]
pub fn TestingScreen() -> impl IntoElement {
    let shown = signal(true);

    view()
        .gap_2()
        .p_4()
        .child(
            text(move || if shown.get() { "Hide" } else { "Show" })
                .on_press(move || shown.set(!shown.get_untracked())),
        )
        .child(when(shown, || view().child(todos())))
}
```

The test:

<!-- sample-pair: examples/docs-tsx/tests/guide_testing.test.tsx | examples/docs-rust/tests/guide_testing.rs -->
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

use nsh_engine::{Clock, EngineConfig, Root};
use nsh_testing::Headless;

#[test]
fn a_remount_refetches_only_once_the_data_is_stale() {
    let config = EngineConfig {
        clock: Clock::manual(SystemTime::UNIX_EPOCH + Duration::from_secs(1_767_258_000)),
        ..EngineConfig::new(Root::of::<docs_rust::guide_testing_screen::TestingScreen>())
    };
    let mut app = Headless::start(config).expect("engine starts");
    app.wait_for("text:item-1").unwrap();

    app.press("text:Hide").unwrap();
    app.press("text:Show").unwrap();
    app.wait_for("text:item-1").unwrap();

    app.press("text:Hide").unwrap();
    app.run_for(Duration::from_secs(31)).unwrap();
    app.press("text:Show").unwrap();
    app.wait_for("text:item-2").unwrap();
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
