---
title: Keep data fresh
summary: Choose when saved data loads again, how long it stays in memory, and what shows while you wait.
kind: guide
---

Show saved data at once, and load it again when it gets old.

## Choose how long data stays fresh

Two settings control a saved result:

- **Stale time** says how long data counts as new, or **fresh**. Fresh data is reused without a request. Older data, called **stale**, is still shown, and a new copy loads in the background.
- **Retention time** says how long data stays in memory after the last screen that uses it closes. The default is 5 minutes.

Put `LiveMetrics` in `src/live_metrics.tsx` or `src/live_metrics.rs`.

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
    refetchInterval: 15_000,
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

use nsh_core::prelude::*;
use nsh_query::{QueryOptions, Status, use_query_with};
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
            .refetch_interval(Duration::from_secs(15)),
        |_ctx| async {
            let response = fetch("https://api.example.com/metrics").await?;
            if !response.ok() {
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

The screen shows `Loading...`, then a count such as `42 active`. The count updates every 15 seconds. The old number stays on screen while the new one loads.

:::tsx
`staleTime` is `0` by default. Data is old as soon as it arrives, so it loads again each time you open a screen. Set a longer time for data that changes rarely.

`gcTime` sets the retention time, in milliseconds. The sample uses the default.

To change the default for every query, use `new QueryClient({ defaultOptions: { queries: { staleTime: 30_000 } } })`.
:::

:::rust
`stale_time` is 60 seconds by default. Use `Duration::ZERO` to load again each time you open a screen. `gc_time` sets the retention time. The sample uses the default.

To change the defaults for every query, pass your options to `query_client().set_default_options(...)`. Call it at the top of your root component, before the first query. They do not apply to infinite queries, which [load a list page by page](/query/latest/docs/guides/lists/). An option that you set on a query itself wins over these defaults.

Your server can also decide, as shown in [Cache HTTP responses in Rust](/query/latest/docs/guides/http-caching/).
:::

## Choose when data loads again

Old data loads again at three moments: when a screen opens, when the app returns from the background, and when the network comes back. You can also set an **interval**. It repeats the request on a schedule, even while the data is still new. The `LiveMetrics` sample above uses 15 seconds. The interval stops while the app is in the background.

The library does not watch the network by itself. Connect it once, as shown in [Handle offline mode and persistence](/query/latest/docs/guides/persistence/). Until you do, nothing loads when the network comes back.

:::tsx
Set these in the query's options, next to `staleTime`:

- `refetchOnWindowFocus`, `refetchOnReconnect`, and `refetchOnMount` accept `true` (only old data), `false` (off), or `"always"`.
- `refetchInterval` accepts milliseconds, or a function that returns `false` to stop.
- `refetchIntervalInBackground: true` keeps the interval running in the background.
:::

:::rust
Call these on `QueryOptions`, next to `stale_time`:

- `refetch_on_window_focus`, `refetch_on_reconnect`, and `refetch_on_mount` accept `RefetchTrigger::IfStale` (only old data), `Never`, or `Always`.
- `refetch_interval_fn` accepts a function. Return `None` to stop for good.
- `refetch_interval_in_background(true)` keeps the interval running in the background.
:::

A query that failed with no data tries again when you open its screen. You can keep showing the error instead:

:::tsx
Set `retryOnMount: false`.
:::

:::rust
Call `.retry_on_mount(false)` on the options.

If a reload fails while older data is there, the stale time starts again. Until it passes, opening the screen does not try again, unless you invalidated the key. Call `refetch()` to try at once.
:::

## Start with data you already have

Sometimes you already have part of the answer, such as a title from a list. Give it to the query as **initial data**, and the screen has something to show at once.

Put this sample in `src/article_draft.tsx` or `src/article_draft.rs`.

<!-- sample-pair: examples/docs-tsx/src/guide_initial_data.tsx | examples/docs-rust/src/guide_initial_data.rs -->
```tsx
import { Text, View } from "nsh";
import { createQuery } from "nsh-query";

interface Article {
  id: string;
  title: string;
}

export function ArticleInitialDataView(props: { id: string; title: string; seededAt: number }) {
  const article = createQuery<Article>(() => ({
    queryKey: ["article", props.id],
    queryFn: ({ signal }) =>
      fetch(`https://api.example.com/articles/${props.id}`, { signal }).then((r) => {
        if (!r.ok) throw new Error(`HTTP ${r.status}`);
        return r.json() as Promise<Article>;
      }),
    initialData: { id: props.id, title: props.title },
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
use nsh_query::{QueryConfig, QueryOptions, use_query_config};
use serde::Deserialize;

#[derive(Clone, Deserialize)]
struct Article {
    title: String,
}

async fn fetch_article(url: String) -> Result<Article, String> {
    let response = fetch(url).await?;
    if !response.ok() {
        return Err(format!("HTTP {}", response.status()));
    }
    serde_json::from_slice(&response.body).map_err(|err| err.to_string())
}

pub fn article_initial_data_view(id: String, title: String, seeded_at_ms: u64) -> impl IntoElement {
    let config = QueryConfig::<Article, String>::from(
        QueryOptions::new()
            .stale_time(Duration::from_secs(60))
            .initial_data_updated_at(seeded_at_ms),
    )
    .initial_data(move || Article {
        title: title.clone(),
    });

    let url = format!("https://api.example.com/articles/{id}");
    let article = use_query_config(["article", id.as_str()], config, move |_ctx| {
        fetch_article(url.clone())
    });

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

The screen shows the title you pass in right away. If that data is less than 60 seconds old, it also shows `Fresh`, and no request starts. If it is older, the screen shows `Stale` and a new copy loads.

Initial data goes into the cache like any other result. Use it only for real data, such as a title that your server sent with a list. Never pass a made-up value. If you do not pass the time you got the data, it counts as brand new.

:::tsx
`seededAt` is the time you got the data, in milliseconds, such as `Date.now()`. Pass it as `initialDataUpdatedAt`.
:::

:::rust
`seeded_at_ms` is the time you got the data, in milliseconds since 1970. Pass it to `initial_data_updated_at`.

`is_stale()` is worked out when data changes or is invalidated. It does not change by itself when the stale time passes, so do not use it as a timer.
:::

## Keep the old page while the next one loads

When a key changes, the new key has no data yet, and the screen would go back to `Loading...`. **Placeholder data** keeps the last result on screen until the new one arrives.

Put this sample in `src/article_view.tsx` or `src/article_view.rs`.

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
            let response = fetch(url).await?;
            if !response.ok() {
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

When the ID changes, the old title stays with the label `Previous page`. When the new article arrives, its title appears with the label `Current`. To keep the sample short, it does not show errors.

Placeholder data is only for display. It is never saved, and it does not count as the new key's data. The query reports success while it shows, so check the placeholder flag if you need to tell them apart.

See the [TSX API](/query/latest/docs/api/tsx/) and [Rust API](/query/latest/docs/api/rust/) for the default of every option.

## Next steps

- [Load related data](/query/latest/docs/guides/related-data/)
- [Load paginated lists](/query/latest/docs/guides/lists/)
- [Create, update, and delete data](/query/latest/docs/guides/mutations/)
- [Handle offline mode and persistence](/query/latest/docs/guides/persistence/)
