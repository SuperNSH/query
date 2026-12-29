---
title: Load related data
summary: Load data that depends on other data, load several things at once, and load the next screen early.
kind: guide
---

Some requests need an answer from another request. Others can run side by side. This guide shows both, and how to load a screen before the user opens it.

## Wait for another request

The summary in this sample needs the user's ID, so it must wait until the user has loaded. The `enabled` option holds a query back until it returns `true`.

Put this sample in `src/user_summary.tsx` or `src/user_summary.rs`.

<!-- sample-pair: examples/docs-tsx/src/guide_dependent.tsx | examples/docs-rust/src/guide_dependent.rs -->
```tsx
import { Text } from "nsh";
import { createQuery } from "nsh-query";

async function getJson<T>(path: string, signal: AbortSignal): Promise<T> {
  const res = await fetch(`https://api.example.com/${path}`, { signal });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.json() as Promise<T>;
}

export function UserSummary(props: { id: string }) {
  const user = createQuery<{ id: string; name: string }>(() => ({
    queryKey: ["user", props.id],
    queryFn: ({ signal }) => getJson(`users/${props.id}`, signal),
  }));

  const summary = createQuery<{ label: string }>(() => ({
    queryKey: ["user-summary", user.data?.id],
    queryFn: ({ signal }) => getJson(`users/${user.data?.id}/summary`, signal),
    enabled: user.data !== undefined,
  }));

  return (
    <Text>
      {user.data
        ? `${user.data.name}: ${summary.data?.label ?? "loading summary..."}`
        : "Loading user..."}
    </Text>
  );
}
```

```rust
use nsh_core::prelude::*;
use nsh_query::{QueryKey, QueryOptions, use_query, use_query_by};
use serde::Deserialize;
use serde::de::DeserializeOwned;

#[derive(Clone, Deserialize)]
struct User {
    id: String,
    name: String,
}

#[derive(Clone, Deserialize)]
struct Summary {
    label: String,
}

async fn get_json<T: DeserializeOwned>(url: String) -> Result<T, String> {
    let res = fetch(url).await?;
    if !res.ok() {
        return Err(format!("HTTP {}", res.status()));
    }
    serde_json::from_slice(&res.body).map_err(|err| err.to_string())
}

pub fn user_summary(id: String) -> impl IntoElement {
    let url = format!("https://api.example.com/users/{id}");
    let user =
        use_query::<User, String, _, _>(["user", id.as_str()], move |_ctx| get_json(url.clone()));

    let summary = use_query_by::<Summary, String, _, _, _>(
        move || {
            let id = user.data().map(|user| user.id).unwrap_or_default();
            QueryKey::new(["user-summary".to_owned(), id])
        },
        QueryOptions::new().enabled(move || user.data().is_some()),
        |ctx| {
            let id = &ctx.key.parts()[1];
            get_json(format!("https://api.example.com/users/{id}/summary"))
        },
    );

    text(move || match (user.data(), summary.data()) {
        (Some(user), Some(summary)) => format!("{}: {}", user.name, summary.label),
        (Some(user), None) => format!("{}: loading summary...", user.name),
        _ => "Loading user...".to_owned(),
    })
}
```

The screen shows `Loading user...`, then `Ada: loading summary...`, then `Ada: Admin`. The second request starts when the first one ends. To keep the sample short, it does not show errors. See [Fetch data](/query/latest/docs/guides/fetching-data/) for that part.

`enabled` only stops automatic requests. A direct call to `refetch` still runs, so do not offer a reload button while the ID is missing.

:::tsx
You can also pass `skipToken` as `queryFn` while the ID is missing. It works like `enabled: false`, and TypeScript then knows that the ID exists inside your fetcher.
:::

:::rust
`use_query_by` takes a function for the key. When a signal inside that function changes, the query switches to the new key.
:::

## Load several things at once

Two queries in one component start together. You do not need to do anything special.

Put `Dashboard` in `src/dashboard.tsx` or `src/dashboard.rs`.

<!-- sample-pair: examples/docs-tsx/src/guide_parallel.tsx | examples/docs-rust/src/guide_parallel.rs -->
```tsx
import { Text, View } from "nsh";
import { createQuery } from "nsh-query";

async function getCount(path: string, signal: AbortSignal): Promise<number> {
  const res = await fetch(`https://api.example.com/${path}`, { signal });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  const items = (await res.json()) as string[];
  return items.length;
}

export function Dashboard() {
  const messages = createQuery<number>(() => ({
    queryKey: ["messages"],
    queryFn: ({ signal }) => getCount("messages", signal),
  }));
  const alerts = createQuery<number>(() => ({
    queryKey: ["alerts"],
    queryFn: ({ signal }) => getCount("alerts", signal),
  }));

  return (
    <View>
      <Text>{messages.isSuccess ? `${messages.data} messages` : "..."}</Text>
      <Text>{alerts.isSuccess ? `${alerts.data} alerts` : "..."}</Text>
    </View>
  );
}
```

```rust
use nsh_core::prelude::*;
use nsh_query::use_query;

async fn get_count(url: &'static str) -> Result<usize, String> {
    let res = fetch(url).await?;
    if !res.ok() {
        return Err(format!("HTTP {}", res.status()));
    }
    let items: Vec<String> = serde_json::from_slice(&res.body).map_err(|err| err.to_string())?;
    Ok(items.len())
}

#[component]
pub fn Dashboard() -> impl IntoElement {
    let messages = use_query::<usize, String, _, _>("messages", |_ctx| {
        get_count("https://api.example.com/messages")
    });
    let alerts = use_query::<usize, String, _, _>("alerts", |_ctx| {
        get_count("https://api.example.com/alerts")
    });

    view()
        .child(text(move || {
            messages
                .data()
                .map_or_else(|| "...".to_owned(), |count| format!("{count} messages"))
        }))
        .child(text(move || {
            alerts
                .data()
                .map_or_else(|| "...".to_owned(), |count| format!("{count} alerts"))
        }))
}
```

Each line shows `...` until its own request ends. A slow request does not hold back the other one.

:::tsx
If the number of queries can change, such as one per selected user, pass a list to `createQueries`. See the [TSX API](/query/latest/docs/api/tsx/).
:::

:::rust
If the number of queries can change, such as one per selected user, pass a list to `use_queries`. See the [Rust API](/query/latest/docs/api/rust/).
:::

## Load the next screen early

You can start a request before the user opens a screen. This is called **prefetching**. The next screen then shows its data at once.

Put this sample in `src/article.tsx` or `src/article.rs`.

<!-- sample-pair: examples/docs-tsx/src/guide_prefetch.tsx | examples/docs-rust/src/guide_prefetch.rs -->
```tsx
import { Text } from "nsh";
import { createQuery, useQueryClient } from "nsh-query";

interface Article {
  title: string;
}

async function fetchArticle(id: string, signal: AbortSignal): Promise<Article> {
  const res = await fetch(`https://api.example.com/articles/${id}`, { signal });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.json() as Promise<Article>;
}

function articleOptions(id: string) {
  return {
    queryKey: ["article", id],
    queryFn: ({ signal }: { signal: AbortSignal }) => fetchArticle(id, signal),
    staleTime: 60_000,
  };
}

export function ArticleRow(props: { id: string }) {
  const client = useQueryClient();
  const prefetch = () => void client.query(articleOptions(props.id)).catch(() => {});
  return (
    <Text role="button" onPress={prefetch}>
      Read the article
    </Text>
  );
}

export function ArticleScreen(props: { id: string }) {
  const article = createQuery<Article>(() => articleOptions(props.id));
  return <Text>{article.data?.title ?? "Loading..."}</Text>;
}
```

```rust
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{QueryKey, QueryOptions, query_client, use_query_with};
use serde::Deserialize;

#[derive(Clone, Deserialize)]
struct Article {
    title: String,
}

async fn fetch_article(id: String) -> Result<Article, String> {
    let res = fetch(format!("https://api.example.com/articles/{id}")).await?;
    if !res.ok() {
        return Err(format!("HTTP {}", res.status()));
    }
    serde_json::from_slice(&res.body).map_err(|err| err.to_string())
}

fn article_options() -> QueryOptions {
    QueryOptions::new().stale_time(Duration::from_secs(60))
}

pub fn article_row(id: String) -> impl IntoElement {
    text("Read the article").on_press(move || {
        let key = QueryKey::from(["article", id.as_str()]);
        let id = id.clone();
        query_client().prefetch(key, article_options(), move |_ctx| {
            fetch_article(id.clone())
        });
    })
}

pub fn article_screen(id: String) -> impl IntoElement {
    let key = QueryKey::from(["article", id.as_str()]);
    let article = use_query_with(key, article_options(), move |_ctx| {
        fetch_article(id.clone())
    });

    text(move || {
        article
            .data()
            .map_or_else(|| "Loading...".to_owned(), |article| article.title)
    })
}
```

Pressing the row starts the request. The article screen shows `Loading...` only if that request has not finished yet.

The two parts must use the same key. If the keys differ, the screen does not find the early result and sends its own request. Sharing one options function keeps them the same.

Set a stale time too. Without one, or with a very short one, the screen can load the same data twice. An early result that no screen uses is removed after 5 minutes.

:::tsx
`client.query` returns a promise that fails if the request fails. The empty `catch` ignores that, because the article screen will try again.

To prefetch when a component appears, instead of on a press, call `usePrefetchQuery` with the same options.
:::

:::rust
`prefetch` ignores errors, because the article screen will try again.

To prefetch when a component is built, instead of on a press, call `use_prefetch_query` with the same arguments.
:::

## Read only the part you need

A text that shows one field should not change when another field does. Pick the field with `select`.

Put this sample in `src/profile_name.tsx` or `src/profile_name.rs`.

<!-- sample-pair: examples/docs-tsx/src/guide_select_fine.tsx | examples/docs-rust/src/guide_select_fine.rs -->
```tsx
import { Text, View } from "nsh";
import { createQuery } from "nsh-query";

interface Profile {
  id: string;
  name: string;
  bio: string;
}

export function ProfileNameOnly(props: { id: string }) {
  const name = createQuery<Profile, Error, string>(() => ({
    queryKey: ["profile", props.id],
    queryFn: ({ signal }) =>
      fetch(`https://api.example.com/users/${props.id}`, { signal }).then((r) => {
        if (!r.ok) throw new Error(`HTTP ${r.status}`);
        return r.json() as Promise<Profile>;
      }),
    select: (profile) => profile.name,
  }));

  return (
    <View>
      <Text>{name.data ?? "Loading..."}</Text>
      <Text>{name.isFetching ? "Syncing..." : "Idle"}</Text>
    </View>
  );
}
```

```rust
use nsh_core::prelude::*;
use nsh_query::use_query;
use serde::Deserialize;

#[derive(Clone, Deserialize)]
pub struct Profile {
    pub name: String,
    pub bio: String,
}

async fn fetch_profile(url: String) -> Result<Profile, String> {
    let res = fetch(url).await?;
    if !res.ok() {
        return Err(format!("HTTP {}", res.status()));
    }
    serde_json::from_slice(&res.body).map_err(|err| err.to_string())
}

pub fn profile_name(id: String) -> impl IntoElement {
    let url = format!("https://api.example.com/users/{id}");
    let profile = use_query(["profile", id.as_str()], move |_ctx| {
        fetch_profile(url.clone())
    });
    let name = profile.select(|profile| profile.name.clone());

    view()
        .child(text(move || {
            name.get().unwrap_or_else(|| "Loading...".to_owned())
        }))
        .child(text(move || {
            if profile.is_fetching() {
                "Syncing..."
            } else {
                "Idle"
            }
        }))
}
```

The screen shows the name and `Syncing...` or `Idle`. When the profile loads again with the same name, only the second line changes. The full profile stays in the cache for other screens.

:::rust
`select` returns a signal, so call `name.get()` to read it. The picked value must implement `PartialEq`. That is how the library knows if it changed.
:::

## Next steps

- [Load paginated lists](/query/latest/docs/guides/lists/)
- [Keep data fresh](/query/latest/docs/guides/keep-data-fresh/)
- [Create, update, and delete data](/query/latest/docs/guides/mutations/)
