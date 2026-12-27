---
title: Overview
summary: What nsh-query is, when to use it, and how the Rust and TSX packages fit together.
---

`nsh-query` manages async server state for Native Shell (NSH) apps in both Rust and TypeScript. It caches responses by key, deduplicates concurrent fetches, retries failures, runs mutations, paginates infinite lists, and optionally persists cached data to NSH `Storage`.

<!-- sample-pair: examples/docs-tsx/src/hero.tsx | examples/docs-rust/src/hero.rs -->
```tsx
import { mount, Text, View } from "nsh";
import { QueryClient, QueryClientProvider, createQuery } from "nsh-query";

const client = new QueryClient();

function Todos() {
  const todos = createQuery<string[]>(() => ({
    queryKey: ["todos"],
    queryFn: async () => ["Ship multi-repo docs"],
    staleTime: 30_000,
  }));

  return (
    <View>
      <Text>{`${todos.data?.length ?? 0} todos`}</Text>
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <Todos />
  </QueryClientProvider>
));
```
```rust
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{QueryOptions, use_query_with};

#[component]
pub fn Todos() -> impl IntoElement {
    let todos = use_query_with::<Vec<String>, String, _, _>(
        "todos",
        QueryOptions::default().stale_time(Duration::from_secs(30)),
        |_ctx| async { Ok(vec!["Ship multi-repo docs".to_owned()]) },
    );

    text(move || format!("{} todos", todos.with(|list| list.map_or(0, Vec::len))))
}
```

## Two implementations, one mental model

- **TSX (`tsx/`)**: runs unmodified `@tanstack/query-core` 5.107.1, `@tanstack/query-persist-client-core` 5.107.1, and `@tanstack/query-async-storage-persister` 5.107.1 vendored in `tsx/vendor/`, with a thin NSH adapter for signals, lifecycle focus, batching, and `Storage`.
- **Rust (`src/`)**: a hand-written snake_case port of TanStack Query behavior built on `gpui-query` 0.3.1's `core` state machines and NSH signals, tasks, and timers.

The repository root has no `#[native_module]`, so TSX apps that run `nsh add github:SuperNSH/query` never compile the Rust crate.

## When to use it

- Data comes from a server, database, or async API and can go stale.
- Multiple components read the same resource and should share one request.
- You need retries, background refresh, pagination, optimistic updates, or offline pausing.

## When not to use it

- Local UI state (selected tab, open modal, draft text). Use NSH `signal()`.
- Derived synchronous values. Use NSH `computed()`.
- One-off static config read once at startup.
- Apps that require React Suspense boundaries. NSH has no Suspense boundary, so the `useSuspense*` hooks and `suspense: true` throw `ERR_NSH_QUERY_NO_SUSPENSE`.

## Supported targets

Because `nsh-query` is pure Rust and TypeScript with no native module, it runs on macOS, iOS, Android, Windows, Linux, and Web.

- CI tests Rust on macOS, Linux, and Windows, and tests TSX on Linux (`ubuntu-latest`).
- CI cross-checks Rust for `aarch64-apple-ios`, `aarch64-apple-ios-sim`, `aarch64-linux-android`, and `wasm32-unknown-unknown`.
- CI packages the TSX demo for macOS, Linux, Windows, iOS simulator, Android, and Web on `master`.

## Next steps

- [Installation](/query/latest/docs/get-started/installation/)
- [Quick start](/query/latest/docs/get-started/quick-start/)
- [Coming from TanStack Query](/query/latest/docs/get-started/from-tanstack-query/)
- [Rust and TSX differences](/query/latest/docs/get-started/rust-and-tsx-differences/)
