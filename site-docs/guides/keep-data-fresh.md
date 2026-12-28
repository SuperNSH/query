---
title: Keep data fresh
summary: Control cache freshness, background refetching, polling, seed data, and structural sharing.
kind: guide
---

## Set stale time, retention, and polling

Configure how long data stays fresh, how long unused entries remain in memory, and how often a screen polls for updates.

Place the `LiveMetrics` component in a screen file such as `src/screens/live-metrics.tsx` or `src/screens/live_metrics.rs`.

<!-- sample-pair: examples/docs-tsx/src/guide_stale_refetch.tsx | examples/docs-rust/src/guide_stale_refetch.rs -->
```tsx
import { Text } from "nsh";
import { createQuery } from "nsh-query";

export function LiveMetrics() {
  const metrics = createQuery<{ activeUsers: number }>(() => ({
    queryKey: ["metrics"],
    queryFn: ({ signal }) =>
      fetch("https://api.example.com/metrics", { signal }).then((r) => {
        if (!r.ok) throw new Error(`HTTP ${r.status}`);
        return r.json() as Promise<{ activeUsers: number }>;
      }),
    staleTime: 30_000,
    gcTime: 5 * 60_000,
    refetchOnWindowFocus: true,
    refetchOnReconnect: true,
    refetchInterval: 15_000,
    refetchIntervalInBackground: false,
  }));

  return <Text>{`${metrics.data?.activeUsers ?? 0} active`}</Text>;
}
```
```rust
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{QueryOptions, RefetchTrigger, use_query_with};

#[component]
pub fn LiveMetrics() -> impl IntoElement {
    let metrics = use_query_with::<u32, String, _, _>(
        "metrics",
        QueryOptions::new()
            .stale_time(Duration::from_secs(30))
            .gc_time(Duration::from_secs(300))
            .refetch_on_window_focus(RefetchTrigger::IfStale)
            .refetch_on_reconnect(RefetchTrigger::IfStale)
            .refetch_interval(Duration::from_secs(15))
            .refetch_interval_in_background(false),
        |_ctx| async { Ok(42) },
    );

    text(move || format!("{} active", metrics.data().unwrap_or(0)))
}
```

You see `0 active` until the first load completes, then `42 active` (or the server count). Cached values stay visible while stale queries refresh in the background.

:::tsx
Wrap your app root in `QueryClientProvider` before calling query hooks.

By default, `staleTime` is `0` ms, so data becomes stale immediately and refetches on mount or focus. Retention (`gcTime`) defaults to `300_000` ms (5 minutes). See the [TanStack Query v5 docs](https://tanstack.com/query/v5/docs/framework/react/reference/useQuery) for all options, or the [TSX API reference](/query/latest/docs/api/tsx/) for exported names.
:::

:::rust
By default, `stale_time` is 60 seconds. Pass `stale_time(Duration::ZERO)` if you want every mount or focus to refetch immediately. Retention (`gc_time`) defaults to 5 minutes. For server-driven freshness, use `use_query_with_policy` with `Fetched::with_policy` or `QueryOptions::stale_while_revalidate`. Check the [Rust API reference](/query/latest/docs/api/rust/) for all options.
:::

## Stale time vs retention time

Freshness and retention are independent clocks:

- **Freshness** decides whether mounting a screen or refocusing the app reuses cached data or triggers a background refetch. Each observer evaluates freshness using its own stale time.
- **Retention** decides how long an unused entry stays in memory. While a screen observes a key, the entry stays in memory indefinitely. When the last observer unmounts, a timer removes it after 5 minutes by default. Unobserved writes and prefetches start that timer immediately.

During a background refetch, existing data stays on screen and the previous error remains readable until the request settles. Without data, the query returns to pending with an empty error. Cancelling a refetch restores the previous state.

## Refetch on focus and reconnect

Focus tracking follows the app lifecycle. Both `Active` and `Inactive` count as focused; only `Background` counts as unfocused. Returning from `Background` refetches stale queries by default.

Reconnect refetching runs when connectivity changes from offline to online. Mount refetching reloads stale data when a screen opens. When no data is cached after a previous error, disabling retry on mount skips the retry.

:::tsx
`QueryClientProvider` tracks focus on `focusManager` with reference counting, so unmounting one provider keeps focus tracking active while another remains mounted. Configure `refetchOnWindowFocus`, `refetchOnReconnect`, `refetchOnMount`, and `retryOnMount` on query options.
:::

:::rust
`focus_manager()` drives focus refetches. Configure `refetch_on_foreground` (alias `refetch_on_window_focus`), `refetch_on_reconnect`, and `refetch_on_mount` with `RefetchTrigger::IfStale`, `Always`, or `Never`, plus `retry_on_mount`. A `CachePolicy` returned from `Fetched::with_policy` applies to every observer of that key.
:::

## Poll on an interval

Pass a fixed duration or a callback to refetch on a schedule. Polling pauses while the app is in `Background` unless you opt in to background polling.

:::tsx
Set `refetchInterval` to milliseconds or `(query) => number | false`. Set `refetchIntervalInBackground: true` to keep polling while backgrounded.
:::

:::rust
Set `refetch_interval(Duration)` or `refetch_interval_fn(|| Option<Duration>)`. `refetch_interval_fn` runs in an independent timer loop starting at mount and then after each delay; it does not track other fetches, and signals read inside it are not reactive. Returning `None` ends polling permanently. Set `refetch_interval_in_background(true)` to keep polling while backgrounded.
:::

## Seed cache with initial data

Use initial data when you already have a valid value to write into the cache immediately.

Place the `ArticleInitialDataView` component in `src/screens/article.tsx` or `src/screens/article.rs`.

<!-- sample-pair: examples/docs-tsx/src/guide_initial_data.tsx | examples/docs-rust/src/guide_initial_data.rs -->
```tsx
import { Text, View } from "nsh";
import { createQuery } from "nsh-query";

interface Article {
  id: string;
  title: string;
}

export function ArticleInitialDataView(props: { id: string; seededAt: number }) {
  const article = createQuery<Article>(() => ({
    queryKey: ["article", props.id],
    queryFn: ({ signal }) =>
      fetch(`https://api.example.com/articles/${props.id}`, { signal }).then((r) => {
        if (!r.ok) throw new Error(`HTTP ${r.status}`);
        return r.json() as Promise<Article>;
      }),
    initialData: { id: props.id, title: "Draft title" },
    initialDataUpdatedAt: props.seededAt,
    staleTime: 60_000,
  }));

  return (
    <View>
      <Text>{article.data.title}</Text>
      <Text>{article.isStale ? "Stale" : "Fresh"}</Text>
    </View>
  );
}
```
```rust
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{QueryConfig, QueryKey, QueryOptions, use_query_by_config};

pub fn article_initial_data_view(id: Signal<String>, seeded_at_ms: u64) -> impl IntoElement {
    let config = QueryConfig::<String, String>::from(
        QueryOptions::new()
            .stale_time(Duration::from_secs(60))
            .initial_data_updated_at(seeded_at_ms),
    )
    .initial_data(|| "Draft title".to_owned());

    let article = use_query_by_config::<String, String, _, _, _>(
        move || QueryKey::new(["article".to_owned(), id.get()]),
        config,
        |ctx| async move { Ok(format!("Article {}", ctx.key.parts()[1])) },
    );

    view()
        .child(text(move || article.data().unwrap_or_default()))
        .child(text(
            move || {
                if article.is_stale() { "Stale" } else { "Fresh" }
            },
        ))
}
```

You see `Draft title` immediately along with `Fresh` if the seed is within 60 seconds, or `Stale` if older. Stale seeds refetch in the background right away.

:::tsx
Initial data is stored in cache and persisted when dehydrated with status `success`. Pass `initialDataUpdatedAt` to set the seed timestamp.
:::

:::rust
Pass `QueryConfig::initial_data` and `QueryOptions::initial_data_updated_at`. Initial data is stored in cache and persisted only if you also enable `QueryConfig::persist()`.
:::

## Keep previous data while loading a new key

Use placeholder data to keep the previous key's result visible while the next key loads. Placeholder data is display-only, never written to cache, and never persisted.

Place the `ArticleView` component in `src/screens/article-view.tsx` or `src/screens/article_view.rs`.

<!-- sample-pair: examples/docs-tsx/src/guide_placeholder_initial.tsx | examples/docs-rust/src/guide_placeholder_initial.rs -->
```tsx
import { Text, View } from "nsh";
import { createQuery, keepPreviousData } from "nsh-query";

interface Article {
  id: string;
  title: string;
}

export function ArticleView(props: { id: string }) {
  const article = createQuery<Article>(() => ({
    queryKey: ["article", props.id],
    queryFn: ({ signal }) =>
      fetch(`https://api.example.com/articles/${props.id}`, { signal }).then((r) => {
        if (!r.ok) throw new Error(`HTTP ${r.status}`);
        return r.json() as Promise<Article>;
      }),
    staleTime: 60_000,
    placeholderData: keepPreviousData,
  }));

  return (
    <View>
      <Text>{article.data?.title ?? "Loading..."}</Text>
      <Text>{article.isPlaceholderData ? "Previous page" : "Current"}</Text>
    </View>
  );
}
```
```rust
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{QueryKey, QueryOptions, use_query_by};

pub fn article_view(id: Signal<String>) -> impl IntoElement {
    let article = use_query_by::<String, String, _, _, _>(
        move || QueryKey::new(["article".to_owned(), id.get()]),
        QueryOptions::new()
            .stale_time(Duration::from_secs(60))
            .keep_previous_data(),
        |ctx| async move { Ok(format!("Article {}", ctx.key.parts()[1])) },
    );

    view()
        .child(text(move || article.data().unwrap_or_default()))
        .child(text(move || {
            if article.is_placeholder_data() {
                "Previous page"
            } else {
                "Current"
            }
        }))
}
```

When the article ID changes, the screen keeps the previous title visible and shows `Previous page`. Once the new request resolves, it updates to the new title and `Current`.

:::tsx
Pass `placeholderData: keepPreviousData`. While placeholder data renders, `isPlaceholderData` is `true`, `status` is `"success"`, and `isPending` is `false`.
:::

:::rust
Call `QueryOptions::new().keep_previous_data()`, or use `QueryConfig::placeholder_data(|prev: Option<&T>| ...)`. `is_placeholder_data()` is `true` while active, and `status_v5()` reports `Status::Success`.
:::

## Keep object identity with structural sharing

Structural sharing compares refreshed data against the cached value to preserve object identity when values match.

:::tsx
Enabled by default via `replaceEqualDeep`. The reactive grain is the result field (`data`, `isFetching`), not nested properties inside `data`—any change inside `data` wakes every binding that reads `data`.
:::

:::rust
Off by default because `T` does not need to implement `PartialEq`. Opt in with `QueryConfig::structural_sharing(|old: &T, new: &T| old == new)`.
:::

## Test freshness on a manual clock

Use a manual clock in UI tests instead of sleeping for real time. Move the app to `Background`, advance the clock past the stale window, return to `Active`, and assert the refreshed text.

:::tsx
Pass `clock: {}` and a mocked `network` map to `open("../App.tsx", ...)`. Wait for the initial value, call `await app.setLifecycle("background")`, advance with `await app.clock!.runFor(31_000)`, call `await app.setLifecycle("active")`, and assert that `app.requests().length` incremented and the new text renders.
:::

:::rust
Add `nsh-testing` and `nsh-engine` as dev-dependencies (`EngineConfig`, `Clock`, and `Root` come from `nsh-engine`). Build an `EngineConfig` with `clock: Clock::manual(start_time)` and `Root::of::<YourScreen>()`, then start it with `Headless::start(config)`. Advance timers and poll async work with `app.run_for(Duration::from_millis(...))` and assert rendered output with `app.wait_for("text:...")`.
:::

For retry timing, see [Retries and errors](/query/latest/docs/guides/errors/). To keep cached data across restarts, see [Handle offline mode and persistence](/query/latest/docs/guides/persistence/).
