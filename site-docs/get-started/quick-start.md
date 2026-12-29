---
title: Quick start
summary: Install nsh-query, render a cached query with local data, and connect it to fetch.
kind: quick-start
---

## Install

Requires NSH `>=0.11.1`.

:::tsx
Create a project with `nsh init` if you do not have one yet, then add the package:

```bash
nsh add github:SuperNSH/query
```

Import from `"nsh-query"`. Do not install `@tanstack/query-core` separately. You do not need a `node_modules` directory.

If your `nsh.json` defines `capabilities`, list each API host under `capabilities.network.hosts` (for example, `["api.example.com"]`).

Verify from your app directory:

```bash
nsh check
nsh build
```
:::

:::rust
Requires Rust `1.88` or later. Create a project with `cargo new`, then add `nsh-core` and `nsh-query`:

```bash
cargo add nsh-core nsh-query serde_json
```

Add the desktop platform crates in `Cargo.toml`:

```toml
[dependencies]
nsh-core = "0.11.1"
nsh-query = "0.5"
serde_json = "1"

[target.'cfg(target_os = "linux")'.dependencies]
nsh-platform-linux = { version = "0.11.1", default-features = false }

[target.'cfg(target_os = "macos")'.dependencies]
nsh-platform-macos = { version = "0.11.1", default-features = false }

[target.'cfg(target_os = "windows")'.dependencies]
nsh-platform-windows = { version = "0.11.1", default-features = false }
```

Verify from your project directory:

```bash
cargo check
```

To save cached data to disk, run `cargo add nsh-query --features persist`. To cache HTTP response headers, run `cargo add nsh-query --features http-cache`. See [Handle offline mode and persistence](/query/latest/docs/guides/persistence/) and [Cache HTTP responses in Rust](/query/latest/docs/guides/http-caching/).
:::

## Run a local app

Start with a query that returns inline data. You do not need a backend yet.

<!-- sample-pair: examples/docs-tsx/src/quick_start.tsx | examples/docs-rust/src/quick_start.rs -->
```tsx
import { Text, View } from "nsh";
import { createQuery, QueryClient, QueryClientProvider } from "nsh-query";

const client = new QueryClient();

function TodoList() {
  const todos = createQuery<string[]>(() => ({
    queryKey: ["todos"],
    queryFn: async () => ["Ship docs", "Verify samples"],
    staleTime: 30_000,
  }));

  return (
    <View class="gap-2 p-4">
      <Text>{todos.isPending ? "Loading..." : todos.isError ? todos.error.message : ""}</Text>
      {todos.data?.map((title) => (
        <Text>{title}</Text>
      ))}
    </View>
  );
}

export function QuickStartApp() {
  return (
    <QueryClientProvider client={client}>
      <TodoList />
    </QueryClientProvider>
  );
}
```
```rust
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{QueryOptions, use_query_with};

#[component]
pub fn TodoList() -> impl IntoElement {
    let todos = use_query_with::<Vec<String>, String, _, _>(
        "todos",
        QueryOptions::new().stale_time(Duration::from_secs(30)),
        |_ctx| async { Ok(vec!["Ship docs".to_owned(), "Verify samples".to_owned()]) },
    );

    view().gap_2().p_4().child(text(move || {
        if todos.is_pending() {
            "Loading...".to_owned()
        } else if let Some(err) = todos.error() {
            err
        } else {
            todos.with(|list| list.map_or(String::new(), |items| items.join(", ")))
        }
    }))
}
```

The screen shows `Loading...` while the query runs, the error message on failure, or `Ship docs` and `Verify samples` when done.

:::tsx
Import `mount` from `"nsh"` and call `mount(QuickStartApp)` from your entry file in `nsh.json`. Wrap the root in `QueryClientProvider`; without it, query hooks throw `ERR_NSH_QUERY_NO_CLIENT`.
:::

:::rust
Items render comma-separated in this sample.

Define a root `App` component in your crate root with `#[component] pub fn App() -> impl IntoElement { window().id("main").content(TodoList) }` (importing `window` from `nsh_core::element::desktop::window` and `nsh_core::prelude::*`).

Then launch it from `src/main.rs`, replacing `rust_app` with your crate name (or drop the prefix if `App` lives in `src/main.rs`):

<!-- sample: examples/rust-app/src/main.rs -->
```rust
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

#[cfg(target_os = "linux")]
use nsh_platform_linux as platform;
#[cfg(target_os = "macos")]
use nsh_platform_macos as platform;
#[cfg(target_os = "windows")]
use nsh_platform_windows as platform;

fn main() -> impl std::process::Termination {
    platform::run_app(
        platform::AppSource::Rust(platform::Root::of::<rust_app::App>()),
        platform::AppOptions {
            title: "nsh-query".to_owned(),
            size: (480, 320),
            ..Default::default()
        },
    )
}
```

NSH creates a default `query_client()` per app, so you do not need a provider.
:::

## Connect real data

Replace inline data with a network call. Return an error for non-OK HTTP statuses so the cache records the failure instead of storing an error body.

<!-- sample-pair: examples/docs-tsx/src/quick_start_fetch.tsx | examples/docs-rust/src/quick_start_fetch.rs -->
```tsx
import { Text, View } from "nsh";
import { createQuery, QueryClient, QueryClientProvider } from "nsh-query";

const client = new QueryClient();

function TodoList() {
  const todos = createQuery<string[]>(() => ({
    queryKey: ["todos"],
    queryFn: ({ signal }) =>
      fetch("https://api.example.com/todos", { signal }).then((r) => {
        if (!r.ok) throw new Error(`HTTP ${r.status}`);
        return r.json();
      }),
    staleTime: 30_000,
  }));

  return (
    <View class="gap-2 p-4">
      <Text>{todos.isPending ? "Loading..." : todos.isError ? todos.error.message : ""}</Text>
      {todos.data?.map((title) => (
        <Text>{title}</Text>
      ))}
    </View>
  );
}

export function QuickStartFetchApp() {
  return (
    <QueryClientProvider client={client}>
      <TodoList />
    </QueryClientProvider>
  );
}
```
```rust
use std::time::Duration;

use nsh_core::platform::HttpRequest;
use nsh_core::prelude::*;
use nsh_query::{QueryOptions, use_query_with};

#[component]
pub fn TodoList() -> impl IntoElement {
    let todos = use_query_with::<Vec<String>, String, _, _>(
        "todos",
        QueryOptions::new().stale_time(Duration::from_secs(30)),
        |ctx| async move {
            if ctx.signal.is_cancelled() {
                return Err("cancelled".to_owned());
            }
            let response = fetch(HttpRequest::new("GET", "https://api.example.com/todos")).await?;
            if !(200..300).contains(&response.status()) {
                return Err(format!("HTTP {}", response.status()));
            }
            serde_json::from_slice(&response.body).map_err(|err| err.to_string())
        },
    );

    view().gap_2().p_4().child(text(move || {
        if todos.is_pending() {
            "Loading...".to_owned()
        } else if let Some(err) = todos.error() {
            err
        } else {
            todos.with(|list| list.map_or(String::new(), |items| items.join(", ")))
        }
    }))
}
```

Replace `https://api.example.com/todos` with an endpoint that returns a JSON array of strings.

:::rust
To honor HTTP cache headers such as `ETag` and `If-None-Match`, enable `--features http-cache`. See [Cache HTTP responses in Rust](/query/latest/docs/guides/http-caching/).
:::

## How it works

1. **Key:** Names the cache entry. Two screens reading the same key share one request.
2. **Stale window:** Data stays fresh for 30 seconds, so reopening the screen skips refetching.
3. **Reactive reads:** Components run once. Read pending, error, and data inside view bindings so updates repaint.
4. **No early returns:** Check pending and error inside the returned tree. Returning early freezes the first render.
5. **Cancellation:** Each query receives a signal to stop slow work early.

:::tsx
Passing `signal` to `fetch` cancels the request when the last screen using that key closes, or when you call `client.cancelQueries()`.
:::

:::rust
This sample checks `ctx.signal.is_cancelled()` before starting `fetch`, so it does not abort an already in-flight request. `ctx.signal` (`QuerySignal`) cancels when you call `query_client().cancel(...)` or `query_client().cancel_queries(...)`. Leaving a screen starts the 5-minute cleanup timer instead of aborting the request.
:::

## Next steps

- [Fetching data](/query/latest/docs/guides/fetching-data/)
- [Retry failed requests](/query/latest/docs/guides/errors/)
- [Create, update, and delete data](/query/latest/docs/guides/mutations/)
- [Todo app with optimistic updates](/query/latest/docs/examples/basic/)
- [TSX API](/query/latest/docs/api/tsx/)
- [Rust API](/query/latest/docs/api/rust/)
