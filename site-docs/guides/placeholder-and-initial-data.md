---
title: Placeholder and Initial Data
summary: Display immediate data from memory or a previous key while real data loads.
---

Seed a query with `initialData` (stored in cache) when you already have a valid value:

<!-- sample-pair: examples/docs-tsx/src/guide_initial_data.tsx | examples/docs-rust/src/guide_initial_data.rs -->
```tsx
import { mount, Text, View } from "nsh";
import { createQuery, QueryClient, QueryClientProvider } from "nsh-query";

const client = new QueryClient();

interface Article {
  id: string;
  title: string;
}

function ArticleInitialDataView(props: { id: string; seededAt: number }) {
  const article = createQuery<Article>(() => ({
    queryKey: ["article", props.id],
    queryFn: ({ signal }) =>
      fetch(`https://api.example.com/articles/${props.id}`, { signal }).then(
        (r) => r.json() as Promise<Article>,
      ),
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

mount(() => (
  <QueryClientProvider client={client}>
    <ArticleInitialDataView id="1" seededAt={Date.now()} />
  </QueryClientProvider>
));
```
```rust
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_core::time::unix_ms;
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

#[component]
pub fn ArticleScreen() -> impl IntoElement {
    let id = signal("1".to_owned());

    article_initial_data_view(id, unix_ms() as u64)
}
```

Keep the previous key's value on screen with `placeholderData: keepPreviousData` (TSX) or `.keep_previous_data()` (Rust) while the next key loads:

<!-- sample-pair: examples/docs-tsx/src/guide_placeholder_initial.tsx | examples/docs-rust/src/guide_placeholder_initial.rs -->
```tsx
import { mount, signal, Text, View } from "nsh";
import { createQuery, keepPreviousData, QueryClient, QueryClientProvider } from "nsh-query";

const client = new QueryClient();

interface Article {
  id: string;
  title: string;
}

function ArticleView(props: { id: string }) {
  const article = createQuery<Article>(() => ({
    queryKey: ["article", props.id],
    queryFn: ({ signal }) =>
      fetch(`https://api.example.com/articles/${props.id}`, { signal }).then(
        (r) => r.json() as Promise<Article>,
      ),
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

function ArticleScreen() {
  const id = signal("1");

  return (
    <View class="gap-2 p-4">
      <ArticleView id={id()} />
      <Text role="button" onPress={() => id.set("2")}>
        Next article
      </Text>
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <ArticleScreen />
  </QueryClientProvider>
));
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
        |ctx| async move {
            timer(Duration::from_secs(1)).await;
            Ok(format!("Article {}", ctx.key.parts()[1]))
        },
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

#[component]
pub fn ArticleScreen() -> impl IntoElement {
    let id = signal("1".to_owned());

    view()
        .gap_2()
        .p_4()
        .child(article_view(id))
        .child(text("Next article").on_press(move || id.set("2".to_owned())))
}
```

## `initialData` vs `placeholderData`

| Property | `initialData` / `initial_data` | `placeholderData` / `placeholder_data` |
|---|---|---|
| Written to cache? | Yes | No (display only) |
| Persisted by `dehydrate`? | Yes (if status is `success`) | No |
| Treated as fresh? | Yes, until `staleTime` elapses from `initialDataUpdatedAt` | Always treated as not yet loaded |
| `isPlaceholderData` | `false` | `true` |
| When used | Only when the cache has no data | Whenever the entry has no real data and is still `pending` |

## Controlling initial freshness

Pass `initialDataUpdatedAt` (TSX) or `initial_data_updated_at(ms)` (Rust) to record when your seed data was created. If `now - initialDataUpdatedAt` exceeds `staleTime`, `nsh-query` shows the seed immediately and refetches in the background.

## Keeping previous key data during transitions

When switching between keys (such as page 1 to page 2 or search query A to B):

- **TSX**: pass `placeholderData: keepPreviousData`.
- **Rust**: call `QueryOptions::new().keep_previous_data()`, or use `QueryConfig::placeholder_data(|prev: Option<&T>| ...)`, which receives the previous key's data.

While the new key loads, `isPlaceholderData` / `is_placeholder_data()` is `true`. In Rust, `status_v5()` reports `Status::Success` while placeholder data is active.

## Next steps

- [Pagination and infinite queries](/query/latest/docs/guides/infinite-queries/)
- [Debounced search example](/query/latest/docs/examples/debounced-search/)
- [Stale time, GC, and refetching](/query/latest/docs/guides/stale-gc-and-refetching/)
