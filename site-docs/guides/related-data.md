---
title: Load related data
summary: Chain dependent queries, run parallel requests, prefetch upcoming screens, and subscribe to narrow values.
kind: guide
---

## Chain dependent and parallel queries

Wait for prerequisite data before starting follow-up requests, then fetch independent sections at the same time.

Place the `UserProjects` component in `src/screens/user-projects.tsx` or `src/screens/user_projects.rs`.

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
use nsh_core::prelude::*;
use nsh_query::{QueryKey, QueryOptions, use_query_by};

pub fn user_projects(user_id: Signal<Option<String>>) -> impl IntoElement {
    let user = use_query_by::<String, String, _, _, _>(
        move || QueryKey::new(["user".to_owned(), user_id.get().unwrap_or_default()]),
        QueryOptions::new().enabled(move || user_id.get().is_some()),
        |ctx| async move {
            let id = ctx.key.parts().get(1).map_or("", |part| part.as_ref());
            if id.is_empty() {
                return Err("missing user id".to_owned());
            }
            Ok(format!("Ada ({id})"))
        },
    );

    let summary = use_query_by::<String, String, _, _, _>(
        move || {
            QueryKey::new([
                "user".to_owned(),
                user_id.get().unwrap_or_default(),
                "summary".to_owned(),
            ])
        },
        QueryOptions::new().enabled(move || user_id.get().is_some() && user.data().is_some()),
        |ctx| async move { Ok(ctx.key.parts()[2].to_string()) },
    );

    let settings = use_query_by::<String, String, _, _, _>(
        move || {
            QueryKey::new([
                "user".to_owned(),
                user_id.get().unwrap_or_default(),
                "settings".to_owned(),
            ])
        },
        QueryOptions::new().enabled(move || user_id.get().is_some() && user.data().is_some()),
        |ctx| async move { Ok(ctx.key.parts()[2].to_string()) },
    );

    view()
        .child(text(move || {
            user.data().unwrap_or_else(|| "No user".to_owned())
        }))
        .child(text(move || {
            summary.data().unwrap_or_else(|| "...".to_owned())
        }))
        .child(text(move || {
            settings.data().unwrap_or_else(|| "...".to_owned())
        }))
}
```

You see `No user` and `...` while the user ID is missing. Once the user loads, `summary` and `settings` fetch in parallel and populate each row independently.

:::tsx
Wrap your app root in `QueryClientProvider` before calling query hooks.

Pass `enabled: Boolean(id)` or `queryFn: id ? (...) => ... : skipToken` for type-safe gating. `createQueries` and `useQueries` take independent options per entry; without `combine`, each index and field tracks separately. If you pass `combine`, return an object or array—returning a primitive throws `NshQueryError` (`ERR_NSH_QUERY_COMBINE_VALUE`). The presence of `combine` is read once at mount. See the [TanStack Query v5 docs](https://tanstack.com/query/v5/docs/framework/react/reference/useQueries) for option details, or the [TSX API reference](/query/latest/docs/api/tsx/) for exported names.
:::

:::rust
Call `QueryOptions::new().enabled(move || user_id.get().is_some())`. Reading a signal inside the closure starts the query as soon as it returns `true`. Because `enabled(false)` gates automatic triggers, keep the fetcher safe when prerequisite IDs are missing during manual `refetch()`. Use `use_query_manual` to fetch only on demand, or `subscribed(false)` to read cached data without observing. `use_queries` takes `Vec<(K, QueryOptions)>` with one shared fetcher; use `use_queries_combined` to derive a `Memo<R>`. See the [Rust API reference](/query/latest/docs/api/rust/).
:::

## Prefetch before navigation

Start loading data while a list item is rendered or pressed so the next screen opens with cached content ready.

Place the `ArticleListItem` component in `src/screens/article-list-item.tsx` or `src/screens/article_list_item.rs`.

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

use nsh_core::prelude::*;
use nsh_query::{QueryKey, QueryOptions, query_client, use_prefetch_query, use_query_with};

pub fn article_list_item(id: String) -> impl IntoElement {
    let key = QueryKey::new(["article".to_owned(), id.clone()]);
    let detail_key = QueryKey::new(["article-detail".to_owned(), id.clone()]);
    let comments_key = QueryKey::new(["article-comments".to_owned(), id]);

    let article = use_query_with::<String, String, _, _>(
        key,
        QueryOptions::new().stale_time(Duration::from_secs(60)),
        |_ctx| async { Ok("Loaded article".to_owned()) },
    );

    use_prefetch_query(
        detail_key,
        QueryOptions::new().stale_time(Duration::from_secs(60)),
        |_ctx| async { Ok::<String, String>("Loaded article detail".to_owned()) },
    );

    text(move || article.data().unwrap_or_else(|| "Loading...".to_owned())).on_press(move || {
        query_client().prefetch(comments_key.clone(), QueryOptions::new(), |_ctx| async {
            Ok::<Vec<String>, String>(vec!["First comment".to_owned()])
        });
    })
}
```

You see `Loading...` until the article resolves, then the article title. Pressing the item starts loading comments in the background.

Prefetching helps when you preload a *different* screen or detail key (such as `article-comments` when hovering or pressing a list row) before the user opens that view. Calling prefetch for a key already mounted on the same screen starts the request once, though the screen's own query hook would load it anyway.

Prefetched entries have no observer, so their retention timer starts immediately (5 minutes by default). Opening the target screen before that timer expires reuses the cached data and cancels eviction.

:::tsx
`usePrefetchQuery` and `usePrefetchInfiniteQuery` re-run whenever the options accessor changes. For press handlers, prefer `client.query(options)` (chained with `.catch(() => undefined)` if you want to ignore errors) over the deprecated `client.prefetchQuery` and `ensureQueryData`. Pass `staleTime: "static"` to `client.query` when you want to return any existing cached value without refetching.
:::

:::rust
`use_prefetch_query` and `use_prefetch_infinite_query` run once when the component builds. For press handlers, `client.prefetch` ignores errors; `client.ensure_query_data` returns cached data regardless of staleness, or fetches and returns `Result<T, FetchQueryError<E>>`.
:::

## Select narrow values for fine-grained updates

Transform cached responses into smaller values so text bindings update only when the displayed value changes.

Place the `ProfileNameOnly` component in `src/screens/profile-name.tsx` or `src/screens/profile_name.rs`.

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
use nsh_query::{QueryOptions, use_query_select, use_query_with};

#[derive(Clone, PartialEq)]
pub struct Profile {
    pub id: String,
    pub name: String,
}

pub fn profile_name_only(id: String) -> impl IntoElement {
    let name = use_query_select::<Profile, String, String, _, _>(
        ["profile", id.as_str()],
        QueryOptions::new(),
        |_ctx| async {
            Ok(Profile {
                id: "1".to_owned(),
                name: "Ada".to_owned(),
            })
        },
        |profile| profile.name.clone(),
    );

    let status = use_query_with::<Profile, String, _, _>(
        ["profile", id.as_str()],
        QueryOptions::new(),
        |_ctx| async {
            Ok(Profile {
                id: "1".to_owned(),
                name: "Ada".to_owned(),
            })
        },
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

You see `Ada` (or `Loading...`) and `Syncing...` or `Idle`. Starting a background refetch updates the status line without waking the name binding when the name stays the same.

The full response remains cached while each binding subscribes only to the value it reads.

:::tsx
Each result field is a getter backed by its own memo. Do not destructure `const { data } = createQuery(...)` or return early on `query.isPending` at the top of a component. Components run once, so both read a single snapshot and stop updating. Branch inside JSX instead, and call `useIsFetching()`-style accessors with `()`.
:::

:::rust
Each result field reads its own memo. `query.select` and `use_query_select` return a `Memo<Option<U>>` requiring `U: PartialEq`; `client.query_selected` selects imperatively. Use `query.with` or `client.with_query_data` to borrow cached data without cloning `T`. Opt in to `QueryConfig::structural_sharing` when `T: PartialEq` so equal refetches keep data bindings asleep.
:::

## Next steps

- [Keep data fresh](/query/latest/docs/guides/keep-data-fresh/) to tune stale windows and placeholder data.
- [Load paginated lists](/query/latest/docs/guides/lists/) to fetch feeds page by page.
