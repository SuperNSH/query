---
title: Keep data fresh
summary: Control cache freshness, memory retention, background refetching, polling, and seed data.
kind: guide
---

## Set stale time, retention, and polling

Configure how long data stays fresh, how long unused entries stay in memory, and how often a screen polls for updates.

Put `LiveMetrics` in `src/screens/live-metrics.tsx` or `src/screens/live_metrics.rs`.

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

  return (
    <Text>
      {metrics.isPending
        ? "Loading..."
        : metrics.isError
          ? `Error: ${metrics.error.message}`
          : `${metrics.data.activeUsers} active`}
    </Text>
  );
}
```
```rust
use std::time::Duration;

use nsh_core::platform::HttpRequest;
use nsh_core::prelude::*;
use nsh_query::{QueryOptions, RefetchTrigger, Status, use_query_with};
use serde::Deserialize;

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Metrics {
    active_users: u32,
}

#[component]
pub fn LiveMetrics() -> impl IntoElement {
    let metrics = use_query_with::<Metrics, String, _, _>(
        "metrics",
        QueryOptions::new()
            .stale_time(Duration::from_secs(30))
            .gc_time(Duration::from_secs(300))
            .refetch_on_window_focus(RefetchTrigger::IfStale)
            .refetch_on_reconnect(RefetchTrigger::IfStale)
            .refetch_interval(Duration::from_secs(15))
            .refetch_interval_in_background(false),
        |_ctx| async {
            let response =
                fetch(HttpRequest::new("GET", "https://api.example.com/metrics")).await?;
            if !(200..300).contains(&response.status()) {
                return Err(format!("HTTP {}", response.status()));
            }
            serde_json::from_slice(&response.body).map_err(|err| err.to_string())
        },
    );

    text(move || match metrics.status_v5() {
        Status::Pending => "Loading...".to_owned(),
        Status::Error => match metrics.error() {
            Some(err) if !err.is_empty() => format!("Error: {err}"),
            _ => "Request failed".to_owned(),
        },
        Status::Success => metrics
            .data()
            .map_or_else(String::new, |m| format!("{} active", m.active_users)),
    })
}
```

The screen shows `Loading...` until the first load completes, shows the error if it fails, or renders the count (for example, `42 active`). Cached values stay visible while stale queries refresh in the background.

:::tsx
By default, `staleTime` is `0` ms, so data goes stale immediately and reloads when you open a screen or return to the app. Retention (`gcTime`) defaults to 5 minutes. See the [TSX API](/query/latest/docs/api/tsx/).
:::

:::rust
By default, `stale_time` is 60 seconds. Pass `stale_time(Duration::ZERO)` to reload on every screen open or app return. Retention (`gc_time`) defaults to 5 minutes. For server-driven freshness, see [Cache HTTP responses in Rust](/query/latest/docs/guides/http-caching/) or the [Rust API](/query/latest/docs/api/rust/).
:::

## Stale time vs retention time

Two timers control cached data: when to reload it, and when to forget it.

- **Stale time** controls when data should reload. When you open a screen or return to the app, the app reuses fresh data and reloads stale data in the background.
- **Retention time** controls how long unused data stays in memory. While a screen displays a key, its data stays cached. When you leave that screen, its data stays in memory for 5 minutes. Come back inside that window and it appears right away. Unopened cache entries start that timer immediately.

During a background reload, existing data stays on screen and any previous error remains readable until the request finishes. Cancelling a reload restores the previous state.

## Refetch on focus and reconnect

Focus tracking follows Native Shell app lifecycle states. Both `Active` and `Inactive` count as focused; only `Background` counts as unfocused. Returning from `Background` reloads stale queries by default.

Reconnect refetching runs when connectivity changes from offline to online. Opening a screen also reloads stale data. Turning off retry on mount skips automatic retries after a failed load with no cached data.

:::tsx
Configure `refetchOnWindowFocus`, `refetchOnReconnect`, `refetchOnMount`, and `retryOnMount` on query options. See the [TSX API](/query/latest/docs/api/tsx/).
:::

:::rust
Configure `refetch_on_foreground` (alias `refetch_on_window_focus`), `refetch_on_reconnect`, and `refetch_on_mount` with `RefetchTrigger::IfStale`, `Always`, or `Never`, plus `retry_on_mount`. See the [Rust API](/query/latest/docs/api/rust/).
:::

## Poll on an interval

Pass a fixed duration or a callback to reload on a schedule. Polling pauses while the app is in `Background` unless you opt in to background polling.

:::tsx
Set `refetchInterval` to milliseconds or `(query) => number | false`. Set `refetchIntervalInBackground: true` to keep polling in the background. See the [TSX API](/query/latest/docs/api/tsx/).
:::

:::rust
Set `refetch_interval(Duration)` or `refetch_interval_fn(|| Option<Duration>)`. Returning `None` stops polling permanently. Set `refetch_interval_in_background(true)` to keep polling in the background. See the [Rust API](/query/latest/docs/api/rust/).
:::

## Seed cache with initial data

Use initial data when you already have a valid value to store in the cache right away. Pass a Unix millisecond timestamp (such as `Date.now()`) as `seededAt` or `seeded_at_ms`.

Put `ArticleInitialDataView` in `src/screens/article.tsx` or `article_initial_data_view` in `src/screens/article.rs`.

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

use nsh_core::platform::HttpRequest;
use nsh_core::prelude::*;
use nsh_query::{QueryConfig, QueryKey, QueryOptions, use_query_by_config};
use serde::Deserialize;

#[derive(Clone, Deserialize)]
struct Article {
    title: String,
}

pub fn article_initial_data_view(id: Signal<String>, seeded_at_ms: u64) -> impl IntoElement {
    let config = QueryConfig::<Article, String>::from(
        QueryOptions::new()
            .stale_time(Duration::from_secs(60))
            .initial_data_updated_at(seeded_at_ms),
    )
    .initial_data(|| Article {
        title: "Draft title".to_owned(),
    });

    let article = use_query_by_config::<Article, String, _, _, _>(
        move || QueryKey::new(["article".to_owned(), id.get()]),
        config,
        |ctx| async move {
            let url = format!("https://api.example.com/articles/{}", ctx.key.parts()[1]);
            let response = fetch(HttpRequest::new("GET", url)).await?;
            if !(200..300).contains(&response.status()) {
                return Err(format!("HTTP {}", response.status()));
            }
            serde_json::from_slice(&response.body).map_err(|err| err.to_string())
        },
    );

    view()
        .child(text(move || {
            article.data().map_or_else(String::new, |a| a.title)
        }))
        .child(text(
            move || {
                if article.is_stale() { "Stale" } else { "Fresh" }
            },
        ))
}
```

You see `Draft title` immediately along with `Fresh` if the seed is within 60 seconds, or `Stale` if older. Stale seeds reload in the background right away. This sample omits an error branch, so failed background reloads keep showing the seed value.

:::tsx
The cache stores initial data and saves it when persistence is enabled. Pass `initialDataUpdatedAt` to set the seed timestamp.
:::

:::rust
Pass `QueryConfig::initial_data` and `QueryOptions::initial_data_updated_at`. Persistence saves initial data only when you also enable `QueryConfig::persist()`.
:::

## Keep previous data while loading a new key

Use placeholder data to keep the previous key's result on screen while the next key loads. Placeholder data is display-only and never saved to cache or disk.

Put `ArticleView` in `src/screens/article-view.tsx` or `article_view` in `src/screens/article_view.rs`.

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

use nsh_core::platform::HttpRequest;
use nsh_core::prelude::*;
use nsh_query::{QueryKey, QueryOptions, use_query_by};
use serde::Deserialize;

#[derive(Clone, Deserialize)]
struct Article {
    title: String,
}

pub fn article_view(id: Signal<String>) -> impl IntoElement {
    let article = use_query_by::<Article, String, _, _, _>(
        move || QueryKey::new(["article".to_owned(), id.get()]),
        QueryOptions::new()
            .stale_time(Duration::from_secs(60))
            .keep_previous_data(),
        |ctx| async move {
            let url = format!("https://api.example.com/articles/{}", ctx.key.parts()[1]);
            let response = fetch(HttpRequest::new("GET", url)).await?;
            if !(200..300).contains(&response.status()) {
                return Err(format!("HTTP {}", response.status()));
            }
            serde_json::from_slice(&response.body).map_err(|err| err.to_string())
        },
    );

    view()
        .child(text(move || {
            article
                .data()
                .map_or_else(|| "Loading...".to_owned(), |a| a.title)
        }))
        .child(text(move || {
            if article.is_placeholder_data() {
                "Previous page"
            } else {
                "Current"
            }
        }))
}
```

When the article ID changes, the screen keeps the previous title visible with `Previous page`. Once the new request resolves, it switches to the new title and `Current`. This sample omits an error branch, so a failed initial load stays on `Loading...`.

:::tsx
Pass `placeholderData: keepPreviousData`. While placeholder data shows, `isPlaceholderData` is `true`, `status` is `"success"`, and `isPending` is `false`.
:::

:::rust
Call `QueryOptions::new().keep_previous_data()`, or use `QueryConfig::placeholder_data(|prev: Option<&T>| ...)`. `is_placeholder_data()` is `true` while active, and `status_v5()` reports `Status::Success`.
:::

## Next steps

- Review loading, error, and key basics in [Fetching data](/query/latest/docs/guides/fetching-data/).
- Coordinate dependent and parallel queries in [Load related data](/query/latest/docs/guides/related-data/).
- Keep cached data across restarts in [Handle offline mode and persistence](/query/latest/docs/guides/persistence/).
- Fix common runtime issues in [Troubleshooting](/query/latest/docs/guides/troubleshooting/).
