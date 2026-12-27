---
title: Quick Start
summary: Build a working cached query screen from scratch in TSX and Rust.
---

Start with a cached query that returns inline data. Each file is a whole app: it runs as it is, with no server.

<!-- sample-pair: examples/docs-tsx/src/quick_start.tsx | examples/docs-rust/src/quick_start.rs -->
```tsx
import { mount, Text, View } from "nsh";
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

mount(() => (
  <QueryClientProvider client={client}>
    <TodoList />
  </QueryClientProvider>
));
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

To run the TSX file, save it as the app's entry and run `nsh run`. For Rust, put the component in `src/quick_start.rs` of a crate named `docs-rust` (or change the path to yours), add the platform crates, and start it from `src/main.rs`:

<!-- sample: examples/docs-rust/src/main.rs -->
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
        platform::AppSource::Rust(platform::Root::of::<docs_rust::quick_start::TodoList>()),
        platform::AppOptions {
            title: "nsh-query".to_owned(),
            size: (480, 320),
            ..Default::default()
        },
    )
}
```

```toml
[dependencies]
nsh-core = "0.11.1"
nsh-query = { git = "https://github.com/SuperNSH/query" }

[target.'cfg(target_os = "linux")'.dependencies]
nsh-platform-linux = { version = "0.11.1", default-features = false }

[target.'cfg(target_os = "macos")'.dependencies]
nsh-platform-macos = { version = "0.11.1", default-features = false }

[target.'cfg(target_os = "windows")'.dependencies]
nsh-platform-windows = { version = "0.11.1", default-features = false }
```

## Step 2: Fetch from an API (TSX)

Replace the inline value with `fetch`. Replace `https://api.example.com/todos` with your URL. It must answer a JSON array of strings, for example `["Ship docs", "Verify samples"]`. Pass `signal` on so a cancelled or unmounted query stops the request:

<!-- sample: examples/docs-tsx/src/quick_start_fetch.tsx -->
```tsx
import { mount, Text, View } from "nsh";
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

mount(() => (
  <QueryClientProvider client={client}>
    <TodoList />
  </QueryClientProvider>
));
```

## How it works

1. **Key**: `["todos"]` in TSX and `"todos"` in Rust identify the cache entry. Two components reading the same key share one request.
2. **Stale time**: both examples set `staleTime` / `stale_time` to 30 seconds so remounting within 30 seconds skips refetching.
3. **Provider**: TSX requires a `QueryClientProvider` above components that call hooks (or an explicit `client` second argument). Note that passing an explicit `client` argument does **not** mount it — call `client.mount()` on startup and `client.unmount()` on teardown if you need focus or reconnect refetches without a provider. Rust uses a per-surface `query_client()` (one per NSH surface, not per OS process) with no provider wrapper.
4. **Fine-grained reads**: NSH components run once. Reading `todos.isPending`, `todos.isError`, or `todos.data` inside JSX (or inside `text(move || ...)` in Rust) subscribes only that binding to that field.
5. **Cancellation**: TSX passes an `AbortSignal` into `queryFn`. Rust passes a `QueryContext` containing `signal`, `key`, `meta`, `client`, and `direction`.

## Next steps

- [Important defaults](/query/latest/docs/guides/important-defaults/)
- [Query keys](/query/latest/docs/guides/query-keys/)
- [Mutations](/query/latest/docs/guides/mutations/)
- [Todo app example](/query/latest/docs/examples/basic/)
