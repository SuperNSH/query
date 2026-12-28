---
title: Fetching data
summary: Load remote data, show every fetch state, cancel slow requests, and share cached results with keys.
kind: guide
---

Every screen that fetches remote data does three things: render each request state, pass parameters with cancellation, and key cached entries so screens share them.

## Show loading, error, and data states

Start with a query that handles every state: first load, offline pause, empty list, error, and background refresh.

Put `StatusScreen` in `src/screens/status.tsx` or `src/screens/status.rs`.

<!-- sample-pair: examples/docs-tsx/src/guide_status.tsx | examples/docs-rust/src/guide_status.rs -->
```tsx
import { Text, View } from "nsh";
import { createQuery } from "nsh-query";

export function StatusScreen() {
  const items = createQuery<string[], Error>(() => ({
    queryKey: ["items"],
    queryFn: async ({ signal }) => {
      const res = await fetch("https://api.example.com/items", { signal });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      return res.json() as Promise<string[]>;
    },
  }));

  return (
    <View class="gap-2">
      <Text>
        {items.isPending
          ? items.isPaused
            ? "Waiting for network..."
            : "Loading..."
          : items.isError
            ? `Error: ${items.error.message}`
            : items.data.length === 0
              ? "No items yet."
              : `${items.data.length} items`}
      </Text>
      <Text>{items.isRefetching ? "Refreshing..." : ""}</Text>
    </View>
  );
}
```
```rust
use nsh_core::platform::HttpRequest;
use nsh_core::prelude::*;
use nsh_query::{Status, use_query};

#[component]
pub fn StatusScreen() -> impl IntoElement {
    let items = use_query::<Vec<String>, String, _, _>("items", |_ctx| async {
        let response = fetch(HttpRequest::new("GET", "https://api.example.com/items")).await?;
        if !(200..300).contains(&response.status()) {
            return Err(format!("HTTP {}", response.status()));
        }
        serde_json::from_slice(&response.body).map_err(|err| err.to_string())
    });

    view()
        .gap_2()
        .child(text(move || match items.status_v5() {
            Status::Pending => {
                if items.is_paused() {
                    "Waiting for network...".to_owned()
                } else {
                    "Loading...".to_owned()
                }
            }
            Status::Error => match items.error() {
                Some(err) if !err.is_empty() => format!("Error: {err}"),
                _ => "Request failed".to_owned(),
            },
            Status::Success => items.with(|list| match list {
                Some(v) if v.is_empty() => "No items yet.".to_owned(),
                Some(v) => format!("{} items", v.len()),
                None => "No items yet.".to_owned(),
            }),
        }))
        .child(text(move || {
            if items.is_refetching() {
                "Refreshing..."
            } else {
                ""
            }
        }))
}
```

The screen shows `Loading...` at first, or `Waiting for network...` when paused offline. It shows an error on failure, or `No items yet.` when empty. During background reloads, existing data stays visible while `Refreshing...` appears below it.

> [!NOTE]
> Components run once on Native Shell. Branch inside the returned view instead of returning early, or the screen stays stuck on the first state.

Network status starts as online. Follow [Handle offline mode and persistence](/query/latest/docs/guides/persistence/) to wire connectivity changes so the paused state triggers offline.

:::tsx
Wrap your app root in `QueryClientProvider` before calling any hook, or it throws `ERR_NSH_QUERY_NO_CLIENT`.

Read `isPending`, `isError`, `isPaused`, and `isRefetching` on the query object inside your view. Destructuring them at the top reads them once and stops updates. Do not pass `suspense: true`; Native Shell has no Suspense boundary. See the [TSX API](/query/latest/docs/api/tsx/).
:::

:::rust
Call `status_v5()` for `Status::Pending`, `Status::Error`, or `Status::Success`. `status()` returns an older type, while `is_pending()`, `is_error()`, `is_loading()`, and `is_refetching()` all read `status_v5()`. See the [Rust API](/query/latest/docs/api/rust/).
:::

## Pass parameters and cancel requests

Include request parameters in the key so each item caches separately. Check the abort signal so cancelled work never overwrites newer data.

Put `UserProfile` or `user_profile` in `src/screens/user_profile.tsx` or `src/screens/user_profile.rs`.

<!-- sample-pair: examples/docs-tsx/src/guide_query_fn.tsx | examples/docs-rust/src/guide_query_fn.rs -->
```tsx
import { Text, View } from "nsh";
import { createQuery, useQueryClient } from "nsh-query";

interface User {
  id: string;
  name: string;
}

async function fetchUser(id: string, signal: AbortSignal): Promise<User> {
  const res = await fetch(`https://api.example.com/users/${id}`, { signal });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.json() as Promise<User>;
}

export function UserProfile(props: { id: string }) {
  const client = useQueryClient();
  const user = createQuery<User, Error>(() => ({
    queryKey: ["users", props.id],
    queryFn: ({ signal }) => fetchUser(props.id, signal),
  }));

  return (
    <View class="gap-2">
      <Text>{user.isError ? user.error.message : (user.data?.name ?? "Loading...")}</Text>
      <Text role="button" onPress={() => client.cancelQueries({ queryKey: ["users", props.id] })}>
        Cancel
      </Text>
      <Text role="button" onPress={() => void user.refetch()}>
        Retry
      </Text>
    </View>
  );
}
```
```rust
use nsh_core::platform::HttpRequest;
use nsh_core::prelude::*;
use nsh_query::{QueryContext, QueryKey, QueryOptions, query_client, use_query_by};
use serde::Deserialize;

#[derive(Clone, Deserialize)]
struct User {
    name: String,
}

async fn fetch_user(ctx: QueryContext) -> Result<User, String> {
    if ctx.signal.is_cancelled() {
        return Err("cancelled".to_owned());
    }
    let id = ctx.key.parts().get(1).map_or("0", |part| part.as_ref());
    let url = format!("https://api.example.com/users/{id}");
    let response = fetch(HttpRequest::new("GET", url)).await?;
    if ctx.signal.is_cancelled() {
        return Err("cancelled".to_owned());
    }
    if !(200..300).contains(&response.status()) {
        return Err(format!("HTTP {}", response.status()));
    }
    serde_json::from_slice(&response.body).map_err(|err| err.to_string())
}

pub fn user_profile(id: String) -> impl IntoElement {
    let key = QueryKey::new(["users".to_owned(), id]);
    let cancel_key = key.clone();
    let client = query_client();
    let user = use_query_by::<User, String, _, _, _>(
        move || key.clone(),
        QueryOptions::new(),
        fetch_user,
    );

    view()
        .gap_2()
        .child(text(move || match user.error() {
            Some(err) => err,
            None => user
                .data()
                .map_or_else(|| "Loading...".to_owned(), |u| u.name),
        }))
        .child(text("Cancel").on_press(move || client.cancel_queries(cancel_key.clone())))
        .child(text("Retry").on_press(move || user.refetch()))
}
```

The screen shows `Loading...`, then switches to the user name or error text. Pressing `Cancel` stops the active request, keeps any cached data, and drops late responses. If you cancel the first load before data arrives, `Loading...` stays on screen until you press `Retry`.

> [!WARNING]
> `fetch` does not fail on 4xx or 5xx responses. Check the status code and throw or return an error so failed requests enter the error state.

Attach extra request data with the `meta` option; it arrives on the fetcher context.

:::tsx
Failed requests retry 3 times by default (about 7 seconds total) before showing an error. Check `isCancelledError(error)` when awaiting `client.query(options)`. See the [TanStack Query v5 docs](https://tanstack.com/query/v5/docs/framework/react/guides/query-functions) for `QueryFunctionContext`.
:::

:::rust
`QueryOptions::request` controls overlapping calls. `RequestPolicy::IgnoreWhileLoading` (default) drops duplicate refetches, while `RequestPolicy::LatestWins` cancels the older request. Changing a reactive key does not cancel the previous key automatically.

Use `use_query_unsignalled` when you do not need `QueryContext`, and `use_query_manual` to fetch only on `refetch()`. See the [Rust API](/query/latest/docs/api/rust/).
:::

## Share cached data with keys

A query key identifies cached data so screens can reuse, reload, or remove the same entry.

Put `OpenTodoCount` in `src/screens/todos.tsx` or `src/screens/todos.rs`.

<!-- sample-pair: examples/docs-tsx/src/guide_query_keys.tsx | examples/docs-rust/src/guide_query_keys.rs -->
```tsx
import { Text } from "nsh";
import { createQuery, queryOptions, useQueryClient } from "nsh-query";

export const todoListOptions = (filter: "all" | "open") =>
  queryOptions({
    queryKey: ["todos", { filter }] as const,
    queryFn: async ({ signal }) => {
      const res = await fetch(`https://api.example.com/todos?filter=${filter}`, { signal });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      return res.json() as Promise<string[]>;
    },
    staleTime: 30_000,
  });

export function OpenTodoCount() {
  const client = useQueryClient();
  const todos = createQuery(() => todoListOptions("open"));

  return (
    <Text role="button" onPress={() => client.invalidateQueries({ queryKey: ["todos"] })}>
      {todos.isPending
        ? "Loading..."
        : todos.isError
          ? `Error: ${todos.error.message}`
          : `${todos.data.length} open`}
    </Text>
  );
}
```
```rust
use nsh_core::platform::HttpRequest;
use nsh_core::prelude::*;
use nsh_query::{QueryKey, QueryOptions, Status, query_client, use_query_with};

pub fn todo_key(filter: &str) -> QueryKey {
    QueryKey::from(["todos", filter])
}

#[component]
pub fn OpenTodoCount() -> impl IntoElement {
    let client = query_client();
    let todos = use_query_with::<Vec<String>, String, _, _>(
        todo_key("open"),
        QueryOptions::new(),
        |_ctx| async {
            let url = "https://api.example.com/todos?filter=open";
            let response = fetch(HttpRequest::new("GET", url)).await?;
            if !(200..300).contains(&response.status()) {
                return Err(format!("HTTP {}", response.status()));
            }
            serde_json::from_slice(&response.body).map_err(|err| err.to_string())
        },
    );

    text(move || match todos.status_v5() {
        Status::Pending => "Loading...".to_owned(),
        Status::Error => match todos.error() {
            Some(err) if !err.is_empty() => format!("Error: {err}"),
            _ => "Request failed".to_owned(),
        },
        Status::Success => format!("{} open", todos.with(|list| list.map_or(0, Vec::len))),
    })
    .on_press(move || client.invalidate("todos"))
}
```

The screen shows `Loading...`, switches to the error message on failure, or renders the open count when data arrives. Pressing the count marks every key starting with `todos` out of date and reloads it.

Client actions match keys by prefix by default, so `todos` matches both `todos` and filtered `todos` keys. Turn on exact matching to target one key only.

:::tsx
Keys are readonly arrays of JSON values, and object key order does not matter. Pass `exact: true` to match one key only.

Wrap options in `() => ({ ... })` when a key depends on a signal or prop. Use `queryOptions` to share typed keys and fetchers across screens. See the [TSX API](/query/latest/docs/api/tsx/).
:::

:::rust
`QueryKey` stores ordered string parts built from `&str`, `String`, `[&str; N]`, `Vec`, or `QueryKey::new`. Entries are separated by result and error type, so two queries with the same key and different types never share data.

Pass `QueryFilters { query_key: Some(key), exact: true, ..Default::default() }` to `client.invalidate_queries` for an exact match. Use `use_query_by` for reactive keys and `hash_key` for logging. See the [Rust API](/query/latest/docs/api/rust/).
:::

## Next steps

- Handle retries, backoff, and error boundaries in [Retries and errors](/query/latest/docs/guides/errors/).
- Control freshness, retention, and polling in [Keep data fresh](/query/latest/docs/guides/keep-data-fresh/).
- Fix common runtime issues in [Troubleshooting](/query/latest/docs/guides/troubleshooting/).
