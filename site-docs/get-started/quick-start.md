---
title: Quick start
summary: Install nsh-query, render a zero-server cached query, and connect it to fetch.
kind: quick-start
---

## Install

Requires NSH `>=0.11.1`.

:::tsx
Create a project with `nsh init` if you do not have one yet, then add the package from your app directory:

```bash
nsh add github:SuperNSH/query
```

From a local checkout:

```bash
nsh add --path path/to/query
```

Import from `"nsh-query"`. Do not install `@tanstack/query-core` separately. No `node_modules` directory is required.

If your `nsh.json` defines `capabilities`, list every API host under `capabilities.network.hosts` (for example, `["api.example.com"]`).

Verify the setup from your app directory:

```bash
nsh check
nsh build
```
:::

:::rust
Requires a Rust toolchain supporting let-chains (Rust `1.88` or later). Create a project with `cargo new` if you do not have one yet, then add `nsh-core` and `nsh-query`:

```bash
cargo add nsh-core nsh-query
```

Add the target-specific platform crates in `Cargo.toml`:

```toml
[dependencies]
nsh-core = "0.11.1"
nsh-query = "0.5"

[target.'cfg(target_os = "linux")'.dependencies]
nsh-platform-linux = { version = "0.11.1", default-features = false }

[target.'cfg(target_os = "macos")'.dependencies]
nsh-platform-macos = { version = "0.11.1", default-features = false }

[target.'cfg(target_os = "windows")'.dependencies]
nsh-platform-windows = { version = "0.11.1", default-features = false }
```

Optional features `persist` and `http-cache` are covered in the [Persistence](/query/latest/docs/guides/persistence/) and [HTTP caching](/query/latest/docs/guides/http-caching/) guides. Add `--features persist` when saving cached data to disk.
:::

## Run a zero-server app

Start with a cached query that returns inline data. No backend or network host is needed yet.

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

When the query resolves, the screen displays `Ship docs` and `Verify samples`. While the request runs, it shows `Loading...`. If the request fails, it renders the error message.

:::tsx
Create an app with `nsh init` and call `mount(QuickStartApp)` from the entry file listed in `nsh.json` (`entry`), importing `mount` from `"nsh"`. Wrap the root in `QueryClientProvider`; calling a query hook without one throws `ERR_NSH_QUERY_NO_CLIENT`.
:::

:::rust
On desktop targets, NSH creates no implicit window for a Rust view. Wrap `TodoList` in `window().id("main").content(TodoList)` (imported from `nsh_core::element::desktop::window`) inside your root `App` component, then launch it from `src/main.rs` with your platform crate (replacing `rust_app::App` with your root component):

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

Each NSH surface owns its own `query_client()`, so no provider wrapper is needed.
:::

## Connect real data

Replace the inline return value with a network call and convert non-OK HTTP statuses into errors.

:::tsx
<!-- sample: examples/docs-tsx/src/quick_start_fetch.tsx -->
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

Replace `https://api.example.com/todos` with your endpoint returning a JSON array of strings. Non-OK responses must throw so the cache records an error instead of storing an error payload. Forward `signal` to `fetch` so removing the last observer cancels the request.
:::

:::rust
Use your own async HTTP client (or `fetch` from `nsh_core::prelude`) inside `use_query_with`. Check `ctx.signal.is_cancelled()` between async steps, convert non-OK HTTP statuses into `Err(...)`, parse the JSON body, and return `Ok(parsed)` on success.

To honor HTTP cache headers and conditional requests (`ETag` / `If-None-Match`), enable `http-cache` and wrap your client in `HttpCache`; see [HTTP caching in Rust](/query/latest/docs/guides/http-caching/).
:::

## How it works

1. **Key:** Identifies the cache entry. Two components reading the same key share one request.
2. **Stale window:** Both snippets stay fresh for 30 seconds, so remounting within that window skips refetching.
3. **Reactive reads:** NSH components run once. Read pending, error, and data fields inside bindings so updates repaint the screen.
4. **No early returns:** Branch on pending and error states inside your view tree. Returning early before the tree renders freezes the initial state.
5. **Cancellation:** Each query function receives a cancellation signal so you can stop slow work early.

:::tsx
The `AbortSignal` aborts when `client.cancelQueries()` is called, or when the last observer of that key unmounts or changes keys (provided the query function read the signal).
:::

:::rust
`QuerySignal` cancels when you call `client.cancel(...)` / `client.cancel_queries(...)` or when `RequestPolicy::LatestWins` supersedes an active request. Unmounting calls `release()`, which only starts the GC timer; changing a reactive key does not abort the previous request.
:::

## Next steps

- [Fetching data](/query/latest/docs/guides/fetching-data/)
- [Retries and errors](/query/latest/docs/guides/errors/)
- [Todo app example](/query/latest/docs/examples/basic/)
- [Mutations](/query/latest/docs/guides/mutations/)
