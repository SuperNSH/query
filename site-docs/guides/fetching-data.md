---
title: Fetching data
summary: Name queries with keys, load and cancel requests, and show every fetch state on screen.
kind: guide
---

Loading remote data takes three steps: name the request with a key, fetch and handle cancellation, then render each state.

## Name your queries with keys

A query key identifies cached data so the library knows when to reuse, reload, or remove it.

Put `OpenTodoCount` in `src/screens/todos.tsx` or `src/screens/todos.rs`. Replace the example URL or placeholder list with your backend call.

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
      {`${todos.data?.length ?? 0} open`}
    </Text>
  );
}
```
```rust
use nsh_core::prelude::*;
use nsh_query::{QueryKey, QueryOptions, query_client, use_query_with};

pub fn todo_key(filter: &str) -> QueryKey {
    QueryKey::from(["todos", filter])
}

#[component]
pub fn OpenTodoCount() -> impl IntoElement {
    let client = query_client();
    let todos = use_query_with::<Vec<String>, String, _, _>(
        todo_key("open"),
        QueryOptions::new(),
        |_ctx| async { Ok(vec!["Write docs".to_owned()]) },
    );

    text(move || format!("{} open", todos.with(|list| list.map_or(0, Vec::len))))
        .on_press(move || client.invalidate("todos"))
}
```

The screen shows `0 open` while loading, then updates to the returned count. Pressing the count marks every key starting with `todos` out of date and reloads it.

Client actions match keys by prefix by default, so `todos` matches both `todos` and filtered `todos` keys. Enable exact matching on the filter to target one key only.

:::tsx
Wrap your app root in `QueryClientProvider` before calling any hook, or the hook throws `ERR_NSH_QUERY_NO_CLIENT`.

Keys are readonly arrays of JSON values, and object key order does not matter. Prefix matching also works inside objects. Pass `exact: true` to target one key only.

Wrap options in a function `() => ({ ... })` when a key depends on a signal or prop. Use `queryOptions` to share typed keys and fetchers across screens; here `todoListOptions` sets `staleTime: 30_000`. See the [TanStack Query v5 docs](https://tanstack.com/query/v5/docs/framework/react/guides/query-keys) for `queryKeyHashFn` and `hashKey`, or the [TSX API reference](/query/latest/docs/api/tsx/) for exported names.
:::

:::rust
`QueryKey` holds ordered string parts built from `&str`, `String`, `[&str; N]`, `Vec`, or `QueryKey::new`. Cache entries are separated by result and error type, so two queries with the same key and different types never share data.

Pass `QueryFilters { query_key: Some(key), exact: true, ..Default::default() }` to `client.invalidate_queries` to match one key only. Use `use_query_by` when a key depends on a reactive `Signal`, and call `hash_key` for logging. See the [Rust API reference](/query/latest/docs/api/rust/).
:::

## Load data and cancel requests

Pass the provided abort signal into your request so cancellation stops slow work without overwriting newer data.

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
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{QueryContext, QueryKey, QueryOptions, query_client, use_query_by};

async fn fetch_user(ctx: QueryContext) -> Result<String, String> {
    if ctx.signal.is_cancelled() {
        return Err("cancelled".to_owned());
    }
    timer(Duration::from_millis(20)).await;
    if ctx.signal.is_cancelled() {
        return Err("cancelled".to_owned());
    }
    let id = ctx.key.parts().get(1).map_or("0", |part| part.as_ref());
    Ok(format!("User {id}"))
}

pub fn user_profile(id: String) -> impl IntoElement {
    let key = QueryKey::new(["users".to_owned(), id]);
    let cancel_key = key.clone();
    let client = query_client();
    let user = use_query_by::<String, String, _, _, _>(
        move || key.clone(),
        QueryOptions::new(),
        fetch_user,
    );

    view()
        .gap_2()
        .child(text(move || match user.error() {
            Some(err) => err,
            None => user.data().unwrap_or_else(|| "Loading...".to_owned()),
        }))
        .child(text("Cancel").on_press(move || client.cancel_queries(cancel_key.clone())))
        .child(text("Retry").on_press(move || user.refetch()))
}
```

The screen shows `Loading...`, then switches to the user name or error text. Pressing `Cancel` aborts the active request, keeps any cached data, and drops late responses. If you cancel during the first load before any data arrives, `Loading...` stays on screen until you trigger a `refetch` (for example, by pressing `Retry`).

> [!WARNING]
> HTTP APIs like `fetch` do not reject on 4xx or 5xx responses. Check `res.ok` and throw or return an error so failed requests enter the error state.

Attach extra request data with the `meta` option; it arrives on the fetcher context.

:::tsx
Failed requests retry 3 times by default (about 7 seconds with exponential backoff) before showing an HTTP error. Check `isCancelledError(error)` when awaiting `client.query(options)`. See the [TanStack Query v5 docs](https://tanstack.com/query/v5/docs/framework/react/guides/query-functions) for `QueryFunctionContext`.
:::

:::rust
`QueryOptions::request` controls overlapping calls: `RequestPolicy::IgnoreWhileLoading` (default) drops duplicate refetches, while `RequestPolicy::LatestWins` cancels the older request. Changing a reactive key does not cancel the previous key automatically.

Both `client.cancel(prefix)` and `client.cancel_queries(key_or_str)` match by prefix. Pass `QueryFilters { query_key: Some(key), exact: true, ..Default::default() }` for an exact match.

Use `use_query_unsignalled` for fetchers without `QueryContext`, and `use_query_manual` to fetch only when you call `refetch()`. See the [Rust API reference](/query/latest/docs/api/rust/).
:::

## Show loading, error, and refreshing states

Check data state and fetch state separately to handle first loads, offline pauses, empty lists, errors, and background refreshes.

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
use nsh_core::prelude::*;
use nsh_query::{Status, use_query};

#[component]
pub fn StatusScreen() -> impl IntoElement {
    let items = use_query::<Vec<String>, String, _, _>("items", |_ctx| async {
        Ok(vec!["one".to_owned()])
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
> Components run once on Native Shell. Branch inside the returned view instead of returning early before reading query state, or the screen stays stuck on the first state.

Network status starts as online. Follow [Handle offline mode and persistence](/query/latest/docs/guides/persistence/) to wire `network().online` into the online manager so the paused state triggers when connectivity drops.

:::tsx
Read `isPending`, `isError`, `isPaused`, and `isRefetching` on the query object inside your view. Do not destructure them at the top of the component, because that reads them once and stops updates.

Do not pass `suspense: true`; Native Shell has no Suspense boundary. See the [TanStack Query v5 docs](https://tanstack.com/query/v5/docs/framework/react/reference/useQuery) for `QueryObserverResult` fields.
:::

:::rust
Call `status_v5()` for the three-state status (`Status::Pending`, `Status::Error`, `Status::Success`). `status()` returns an older type, while `is_pending()`, `is_error()`, `is_loading()`, and `is_refetching()` all read `status_v5()`. See the [Rust API reference](/query/latest/docs/api/rust/).
:::

## Next steps

- Handle retries, backoff, and error boundaries in [Retries and errors](/query/latest/docs/guides/errors/).
- Control freshness, retention, and polling in [Keep data fresh](/query/latest/docs/guides/keep-data-fresh/).
- Fix common runtime issues in [Troubleshooting](/query/latest/docs/guides/troubleshooting/).
