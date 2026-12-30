---
title: Quick start
summary: Install nsh-query, show a cached list, and load it from a server.
kind: quick-start
---

## Install

You need NSH `0.11.1` or later.

:::tsx
Create a project with `nsh init my-app --template ts` if you do not have one. Then add the package from the project directory:

```bash
nsh add github:SuperNSH/query
```

Import everything from `"nsh-query"`. You do not install `@tanstack/query-core`, and you do not need a `node_modules` directory.

If your `nsh.json` has a `capabilities` block, list your API host in `capabilities.network.hosts`, for example `["api.example.com"]`.
:::

:::rust
You need Rust `1.97` or later. Create a project with `cargo new my-app`. Then edit `Cargo.toml`. Keep the `[package]` part, and make the rest match this:

```toml
[dependencies]
nsh-core = "0.11.1"
nsh-query = "0.5"
serde = { version = "1", features = ["derive"] }
serde_json = "1"

[target.'cfg(target_os = "linux")'.dependencies]
nsh-platform-linux = { version = "0.11.1", default-features = false, features = ["net"] }

[target.'cfg(target_os = "macos")'.dependencies]
nsh-platform-macos = { version = "0.11.1", default-features = false }

[target.'cfg(target_os = "windows")'.dependencies]
nsh-platform-windows = { version = "0.11.1", default-features = false, features = ["net"] }
```

The `nsh-platform` crates open a window on each desktop system. The `net` feature lets `fetch` reach the network on Linux and Windows.
:::

## Show a list

A **query** loads data and keeps the result for your screens. Start with one that returns local data, so you do not need a server yet. Save this as `src/todos.tsx` or `src/todos.rs`:

<!-- sample-pair: examples/docs-tsx/src/todos.tsx | examples/docs-rust/src/todos.rs -->
```tsx
import { Text, View } from "nsh";
import { createQuery } from "nsh-query";

export function TodoList() {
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

The name `"todos"` is the query's **key**. Every screen that uses the same key shares one request and one saved result.

Components run once. Check the pending and error states inside the returned view, as this sample does. If you return early instead, the screen stays on `Loading...`.

## Run the app

:::tsx
Replace `App.tsx` with this file. Every query needs a `QueryClientProvider` above it. It gives your queries one `QueryClient`, which holds the saved results:

<!-- sample: examples/docs-tsx/quick_start_app.tsx -->
```tsx
import { mount } from "nsh";
import { QueryClient, QueryClientProvider } from "nsh-query";
import { TodoList } from "./src/todos";

const client = new QueryClient();

mount(() => (
  <QueryClientProvider client={client}>
    <TodoList />
  </QueryClientProvider>
));
```

Start the app on your computer:

```bash
nsh run
```
:::

:::rust
Replace `src/main.rs` with this file. The query client, which holds the saved results, is created for you, so you do not need a provider:

<!-- sample: examples/docs-rust/src/main.rs -->
```rust
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod todos;

use nsh_core::element::desktop::window;
use nsh_core::prelude::*;
#[cfg(target_os = "linux")]
use nsh_platform_linux as platform;
#[cfg(target_os = "macos")]
use nsh_platform_macos as platform;
#[cfg(target_os = "windows")]
use nsh_platform_windows as platform;
use todos::todo_list;

#[component]
fn App() -> impl IntoElement {
    window().id("main").content(todo_list)
}

fn main() -> impl std::process::Termination {
    platform::run_app(
        platform::AppSource::Rust(platform::Root::of::<App>()),
        platform::AppOptions {
            title: "Todos".to_owned(),
            size: (480, 320),
            ..Default::default()
        },
    )
}
```

`#[component]` turns `TodoList` into a function named `todo_list`. You pass that function to `content`. For each new file, add a `mod` line to `src/main.rs`, such as `mod todos;`.

Start the app on your computer:

```bash
cargo run
```
:::

A window opens. It shows `Loading...` for a moment, then `Ship docs` and `Verify samples`.

## Load the list from a server

Replace the contents of `src/todos.tsx` or `src/todos.rs` with this version:

<!-- sample-pair: examples/docs-tsx/src/todos_fetch.tsx | examples/docs-rust/src/todos_fetch.rs -->
```tsx
import { Text, View } from "nsh";
import { createQuery } from "nsh-query";

export function TodoList() {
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
        |_ctx| async {
            let response = fetch("https://api.example.com/todos").await?;
            if !response.ok() {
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

Change `https://api.example.com/todos` to an address that returns a JSON array of strings.

`fetch` does not fail on a `404` or `500` response. The sample checks the status and reports the error, so the screen can show it. A failed query tries again three times, which takes about seven seconds, before the error appears.

## Next steps

- [Fetch data](/query/latest/docs/guides/fetching-data/)
- [Keep data fresh](/query/latest/docs/guides/keep-data-fresh/)
- [Create, update, and delete data](/query/latest/docs/guides/mutations/)
- [Handle offline mode and persistence](/query/latest/docs/guides/persistence/)
- [Todo app with optimistic updates](/query/latest/docs/examples/basic/)
