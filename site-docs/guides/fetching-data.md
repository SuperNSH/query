---
title: Fetch data
summary: Load data from a server, show each state, cancel a request, and share results between screens.
kind: guide
---

Load data from a server, show each state, and share the result between screens.

## Show loading, error, and data states

A query is always in one of a few states: loading, failed, or holding data. Show each one so the screen is never blank.

Put `StatusScreen` in `src/status_screen.tsx` or `src/status_screen.rs`.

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
        let response = fetch("https://api.example.com/items").await?;
        if !response.ok() {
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

The screen shows `Loading...` first, then the number of items, `No items yet.`, or the error. If the device is offline, it shows `Waiting for network...`. When the query loads again later, the old data stays visible and `Refreshing...` appears below it.

> [!NOTE]
> Components run once in Native Shell. Check the state inside the returned view. If you return early, the screen stays on the first state.

The offline state needs one extra step: [Handle offline mode and persistence](/query/latest/docs/guides/persistence/) shows how to connect the network status.

:::tsx
Put a `QueryClientProvider` above every component that uses a query. Without one, the component throws `ERR_NSH_QUERY_NO_CLIENT`.

Read fields from the query object, such as `items.isPending`. Do not write `const { isPending } = createQuery(...)`. That reads the value once, and the screen stops updating.
:::

:::rust
Use `status_v5()`, which returns `Status::Pending`, `Status::Error`, or `Status::Success`. The older `status()` method returns a different enum with more states.
:::

## Load one item and cancel the request

Put the item's ID in the query **key**. The key is the name of a saved result, so each ID gets its own.

Put this sample in `src/user_profile.tsx` or `src/user_profile.rs`.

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
use nsh_core::prelude::*;
use nsh_query::{QueryContext, QueryKey, QueryOptions, query_client, use_query_by};
use serde::Deserialize;

#[derive(Clone, Deserialize)]
struct User {
    name: String,
}

async fn fetch_user(ctx: QueryContext) -> Result<User, String> {
    let id = ctx.key.parts().get(1).map_or("0", |part| part.as_ref());
    let url = format!("https://api.example.com/users/{id}");
    let response = fetch(url).await?;
    if ctx.signal.is_cancelled() {
        return Err("cancelled".to_owned());
    }
    if !response.ok() {
        return Err(format!("HTTP {}", response.status()));
    }
    serde_json::from_slice(&response.body).map_err(|err| err.to_string())
}

pub fn user_profile(id: String) -> impl IntoElement {
    let key = QueryKey::new(["users".to_owned(), id]);
    let cancel_key = key.clone();
    let client = query_client();
    let user =
        use_query_by::<User, String, _, _, _>(move || key.clone(), QueryOptions::new(), fetch_user);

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

The screen shows `Loading...`, then the user's name or the error. **Cancel** stops the request and keeps any data you already have. If you cancel the first load, the screen stays on `Loading...` until you press **Retry**.

A cancelled request never changes the saved result, even if the server answers later. Your function also receives a **cancel signal**. Use it to stop work that nobody needs.

> [!WARNING]
> `fetch` does not fail on a `404` or `500` response. Check the status and report an error, or the error text is saved as if it were data.

A failed query tries again three times, about seven seconds in total, before it shows the error.

:::tsx
Pass `signal` to `fetch`, and the request itself stops. This also happens when the last screen that uses the key closes.
:::

:::rust
If the function that loads your data has several steps, check `ctx.signal.is_cancelled()` between them and return early. Closing a screen does not cancel its request, so the result is ready if the user comes back.

If you call `refetch()` while a request is running, the second call is ignored. Use `QueryOptions::new().request(RequestPolicy::LatestWins)` to cancel the first request instead.

To load a different user when an ID changes, pass a `Signal<String>` and read it inside the key closure of `use_query_by`.
:::

## Share saved results with keys

Two screens that use the same key share one request and one result. You also use keys to say which data to load again.

Put `OpenTodoCount` in `src/open_todo_count.tsx` or `src/open_todo_count.rs`.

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
            let response = fetch(url).await?;
            if !response.ok() {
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

The screen shows the number of open todos. Pressing it marks every key that starts with `todos` as out of date and loads the visible ones again. This is called **invalidating** a key.

Keys match from the start. So `["todos"]` matches the list of all todos and also the list of open todos.

:::tsx
A key is an array of plain values, such as strings, numbers, and objects. Pass `exact: true` with `queryKey` to match one key only.

Keep the options inside `() => ({ ... })`. The query then follows any prop or signal you read there.
:::

:::rust
A key is a list of strings. Build it from `"todos"`, from `["todos", "open"]`, or with `QueryKey::new`.

Two queries with the same key but different data or error types do not share a result. Use the same types everywhere for one key.

To match one key only, pass `QueryFilters { query_key: Some(key), exact: true, ..Default::default() }` to `invalidate_queries`.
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

The screen shows the name and `Syncing...` or `Idle`. When the profile loads again with the same name, only the second line changes. The full profile stays in the cache for other screens. To keep the sample short, it does not show errors.

:::rust
`select` returns a signal, so call `name.get()` to read it. The picked value must implement `PartialEq`. That is how the library knows if it changed.
:::

See the [TSX API](/query/latest/docs/api/tsx/) and [Rust API](/query/latest/docs/api/rust/) for every query option.

## Next steps

- [Retry failed requests](/query/latest/docs/guides/errors/)
- [Keep data fresh](/query/latest/docs/guides/keep-data-fresh/)
- [Load related data](/query/latest/docs/guides/related-data/)
- [Troubleshooting](/query/latest/docs/guides/troubleshooting/)
