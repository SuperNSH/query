---
title: Load related data
summary: Chain dependent queries, run parallel requests, prefetch upcoming screens, and subscribe to narrow values.
kind: guide
---

## Chain dependent and parallel queries

Wait for required data before starting follow-up requests. Fetch independent sections at the same time.

Place `UserProjects` in `src/screens/user-projects.tsx` or `src/screens/user_projects.rs`.

<!-- sample-pair: examples/docs-tsx/src/guide_dependent_parallel.tsx | examples/docs-rust/src/guide_dependent_parallel.rs -->
```tsx
import { Text, View } from "nsh";
import { createQueries, createQuery, skipToken } from "nsh-query";

interface User {
  id: string;
  name: string;
}

export function UserProjects(props: { userId: string | null }) {
  const user = createQuery<User>(() => ({
    queryKey: ["user", props.userId],
    queryFn: props.userId
      ? ({ signal }) =>
          fetch(`https://api.example.com/users/${props.userId}`, { signal }).then((r) => {
            if (!r.ok) throw new Error(`HTTP ${r.status}`);
            return r.json() as Promise<User>;
          })
      : skipToken,
  }));

  const details = createQueries(() => ({
    queries: ["summary", "settings"].map((section) => ({
      queryKey: ["user", user.data?.id, section],
      queryFn: ({ signal }: { signal: AbortSignal }) =>
        fetch(`https://api.example.com/users/${user.data?.id}/${section}`, { signal }).then((r) => {
          if (!r.ok) throw new Error(`HTTP ${r.status}`);
          return r.json() as Promise<{ label: string }>;
        }),
      select: (data: { label: string }) => data.label,
      enabled: Boolean(user.data?.id),
    })),
  }));

  return (
    <View>
      <Text>{user.data?.name ?? "No user"}</Text>
      <Text>{details[0]?.data ?? "..."}</Text>
      <Text>{details[1]?.data ?? "..."}</Text>
    </View>
  );
}
```
```rust
use nsh_core::platform::HttpRequest;
use nsh_core::prelude::*;
use nsh_query::{QueryKey, QueryOptions, use_query_by};
use serde::Deserialize;
use serde::de::DeserializeOwned;

#[derive(Clone, Deserialize)]
struct User {
    id: String,
    name: String,
}

#[derive(Deserialize)]
struct Section {
    label: String,
}

async fn fetch_json<T: DeserializeOwned>(url: String) -> Result<T, String> {
    let res = fetch(HttpRequest::new("GET", &url)).await?;
    if !(200..300).contains(&res.status()) {
        return Err(format!("HTTP {}", res.status()));
    }
    serde_json::from_slice(&res.body).map_err(|e| e.to_string())
}

pub fn user_projects(user_id: Signal<Option<String>>) -> impl IntoElement {
    let user = use_query_by::<User, String, _, _, _>(
        move || QueryKey::new(["user".to_owned(), user_id.get().unwrap_or_default()]),
        QueryOptions::new().enabled(move || user_id.get().is_some()),
        |ctx| async move {
            let id = ctx.key.parts().get(1).map_or("", |p| p.as_ref());
            if id.is_empty() {
                return Err("missing user id".to_owned());
            }
            fetch_json(format!("https://api.example.com/users/{id}")).await
        },
    );

    let summary = use_query_by::<String, String, _, _, _>(
        move || {
            let id = user.data().map_or_else(String::new, |u| u.id);
            QueryKey::new(["user".to_owned(), id, "summary".to_owned()])
        },
        QueryOptions::new().enabled(move || user.data().is_some()),
        |ctx| async move {
            let id = ctx.key.parts().get(1).map_or("", |p| p.as_ref());
            if id.is_empty() {
                return Err("missing user id".to_owned());
            }
            let section: Section =
                fetch_json(format!("https://api.example.com/users/{id}/summary")).await?;
            Ok(section.label)
        },
    );

    let settings = use_query_by::<String, String, _, _, _>(
        move || {
            let id = user.data().map_or_else(String::new, |u| u.id);
            QueryKey::new(["user".to_owned(), id, "settings".to_owned()])
        },
        QueryOptions::new().enabled(move || user.data().is_some()),
        |ctx| async move {
            let id = ctx.key.parts().get(1).map_or("", |p| p.as_ref());
            if id.is_empty() {
                return Err("missing user id".to_owned());
            }
            let section: Section =
                fetch_json(format!("https://api.example.com/users/{id}/settings")).await?;
            Ok(section.label)
        },
    );

    view()
        .child(text(move || {
            user.data().map_or_else(|| "No user".to_owned(), |u| u.name)
        }))
        .child(text(move || {
            summary.data().unwrap_or_else(|| "...".to_owned())
        }))
        .child(text(move || {
            settings.data().unwrap_or_else(|| "...".to_owned())
        }))
}
```

You see `No user` and `...` while the user ID is missing. Once the user loads, `summary` and `settings` fetch in parallel and update each line independently.

:::tsx
Wrap your app root in `QueryClientProvider` before calling query hooks.

- Gate dependent requests with `enabled: Boolean(id)` or `queryFn: id ? (...) => ... : skipToken`.
- `createQueries` and `useQueries` take separate options per entry.
- Without `combine`, each index and field updates independently.
- With `combine`, return an object or array; returning a primitive throws `ERR_NSH_QUERY_COMBINE_VALUE`.

See the [TSX API](/query/latest/docs/api/tsx/) for full signatures.
:::

:::rust
- Pass `.enabled(move || user_id.get().is_some())` to start the query when the signal turns `true`.
- Guard your fetcher against missing IDs in case `refetch()` is called manually.
- Use `use_query_manual` to fetch only on demand, or `subscribed(false)` to read cached data without watching updates.
- `use_queries` takes `Vec<(K, QueryOptions)>` with one shared fetcher.
- `use_queries_combined` derives a single reactive value from multiple queries.

See the [Rust API](/query/latest/docs/api/rust/) for full signatures.
:::

## Prefetch before navigation

Start loading data when a list row renders or is pressed so the next screen opens with cached data ready.

Place `ArticleListItem` in `src/screens/article-list-item.tsx` or `src/screens/article_list_item.rs`.

<!-- sample-pair: examples/docs-tsx/src/guide_prefetch.tsx | examples/docs-rust/src/guide_prefetch.rs -->
```tsx
import { Text } from "nsh";
import { createQuery, usePrefetchQuery, useQueryClient } from "nsh-query";

interface Article {
  id: string;
  title: string;
}

export function ArticleListItem(props: { id: string }) {
  const client = useQueryClient();

  const article = createQuery<Article>(() => ({
    queryKey: ["article", props.id],
    queryFn: async ({ signal }) => {
      const res = await fetch(`https://api.example.com/articles/${props.id}`, { signal });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      return res.json() as Promise<Article>;
    },
    staleTime: 60_000,
  }));

  usePrefetchQuery(() => ({
    queryKey: ["article-detail", props.id],
    queryFn: async ({ signal }) => {
      const res = await fetch(`https://api.example.com/articles/${props.id}/detail`, { signal });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      return res.json() as Promise<Article>;
    },
    staleTime: 60_000,
  }));

  return (
    <Text
      role="button"
      onPress={() =>
        void client
          .query({
            queryKey: ["article-comments", props.id],
            queryFn: async ({ signal }) => {
              const res = await fetch(`https://api.example.com/articles/${props.id}/comments`, {
                signal,
              });
              if (!res.ok) throw new Error(`HTTP ${res.status}`);
              return res.json();
            },
          })
          .catch(() => {})
      }
    >
      {article.data?.title ?? "Loading..."}
    </Text>
  );
}
```
```rust
use std::time::Duration;

use nsh_core::platform::HttpRequest;
use nsh_core::prelude::*;
use nsh_query::{QueryKey, QueryOptions, query_client, use_prefetch_query, use_query_with};
use serde::Deserialize;
use serde::de::DeserializeOwned;

#[derive(Clone, Deserialize)]
struct Article {
    #[allow(dead_code)]
    id: String,
    title: String,
}

async fn fetch_json<T: DeserializeOwned>(url: String) -> Result<T, String> {
    let res = fetch(HttpRequest::new("GET", &url)).await?;
    if !(200..300).contains(&res.status()) {
        return Err(format!("HTTP {}", res.status()));
    }
    serde_json::from_slice(&res.body).map_err(|e| e.to_string())
}

pub fn article_list_item(id: String) -> impl IntoElement {
    let key = QueryKey::new(["article".to_owned(), id.clone()]);
    let detail_key = QueryKey::new(["article-detail".to_owned(), id.clone()]);
    let comments_key = QueryKey::new(["article-comments".to_owned(), id.clone()]);
    let article_id = id.clone();
    let detail_id = id.clone();

    let article = use_query_with::<Article, String, _, _>(
        key,
        QueryOptions::new().stale_time(Duration::from_secs(60)),
        move |_ctx| {
            let id = article_id.clone();
            async move { fetch_json(format!("https://api.example.com/articles/{id}")).await }
        },
    );

    use_prefetch_query(
        detail_key,
        QueryOptions::new().stale_time(Duration::from_secs(60)),
        move |_ctx| {
            let id = detail_id.clone();
            async move {
                fetch_json::<Article>(format!("https://api.example.com/articles/{id}/detail")).await
            }
        },
    );

    text(move || {
        article
            .data()
            .map_or_else(|| "Loading...".to_owned(), |a| a.title)
    })
    .on_press(move || {
        let id = id.clone();
        query_client().prefetch(comments_key.clone(), QueryOptions::new(), move |_ctx| {
            let id = id.clone();
            async move {
                fetch_json::<Vec<String>>(format!("https://api.example.com/articles/{id}/comments"))
                    .await
            }
        });
    })
}
```

You see `Loading...` until the article resolves, then its title. Pressing the row loads comments in the background.

Prefetching pays off when you preload a *different* screen or detail key before the user opens it. Prefetched entries start their cleanup timer immediately (5 minutes by default) because no mounted screen reads them yet. Opening the target screen before that timer expires reuses the cached data and cancels removal.

:::tsx
- `usePrefetchQuery` and `usePrefetchInfiniteQuery` re-run when the options accessor changes.
- In press handlers, use `client.query(options)` with `.catch(() => {})` instead of deprecated `client.prefetchQuery` and `ensureQueryData`.
- Pass `staleTime: "static"` to `client.query` to reuse any cached value without refetching.
:::

:::rust
- `use_prefetch_query` and `use_prefetch_infinite_query` run once when the component builds.
- `client.prefetch` ignores errors in press handlers.
- `client.ensure_query_data` returns cached data regardless of staleness, or fetches and returns `Result<T, FetchQueryError<E>>`.
:::

## Select narrow values for fine-grained updates

Transform cached responses into smaller values so text updates only when the displayed field changes.

Place `ProfileNameOnly` in `src/screens/profile-name.tsx` or `src/screens/profile_name.rs`.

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
use nsh_core::platform::HttpRequest;
use nsh_core::prelude::*;
use nsh_query::{QueryOptions, use_query_select, use_query_with};
use serde::Deserialize;

#[derive(Clone, PartialEq, Deserialize)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub bio: String,
}

async fn fetch_profile(id: String) -> Result<Profile, String> {
    let url = format!("https://api.example.com/users/{id}");
    let res = fetch(HttpRequest::new("GET", &url)).await?;
    if !(200..300).contains(&res.status()) {
        return Err(format!("HTTP {}", res.status()));
    }
    serde_json::from_slice(&res.body).map_err(|e| e.to_string())
}

pub fn profile_name_only(id: String) -> impl IntoElement {
    let select_id = id.clone();
    let status_id = id.clone();

    let name = use_query_select::<Profile, String, String, _, _>(
        ["profile", id.as_str()],
        QueryOptions::new(),
        move |_ctx| fetch_profile(select_id.clone()),
        |profile| profile.name.clone(),
    );

    let status = use_query_with::<Profile, String, _, _>(
        ["profile", id.as_str()],
        QueryOptions::new(),
        move |_ctx| fetch_profile(status_id.clone()),
    );

    view()
        .child(text(move || {
            name.get().unwrap_or_else(|| "Loading...".to_owned())
        }))
        .child(text(move || {
            if status.is_fetching() {
                "Syncing..."
            } else {
                "Idle"
            }
        }))
}
```

You see `Ada` (or `Loading...`) and `Syncing...` or `Idle`. A background refetch updates the status text without re-rendering the name when the name stays the same.

The full response stays in the cache while each binding tracks only the value it reads.

:::tsx
Each result field is a reactive getter. Do not destructure `const { data } = createQuery(...)` or return early on `query.isPending` at the top of a component. Components run once, so both read a snapshot and stop updating. Branch inside JSX instead, and call `useIsFetching()`-style accessors with `()`.
:::

:::rust
- `query.select` and `use_query_select` return a derived reactive value (`Memo<Option<U>>`) requiring `U: PartialEq`.
- `client.query_selected` selects a value imperatively.
- `query.with` and `client.with_query_data` borrow cached data without cloning `T`.
- Enable `QueryConfig::structural_sharing` when `T: PartialEq` so equal refetches skip data updates.
:::

## Next steps

- [Keep data fresh](/query/latest/docs/guides/keep-data-fresh/) to tune stale windows and placeholder data.
- [Load paginated lists](/query/latest/docs/guides/lists/) to fetch feeds page by page.
