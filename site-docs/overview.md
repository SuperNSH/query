---
title: Overview & Installation
summary: TanStack Query-style async state, caching, retries, and mutations for Native Shell Rust and TSX apps.
---

## Why nsh-query

`nsh-query` gives Native Shell applications predictable server-state caching across both Rust and TSX without pulling in a heavy JavaScript bundler tree.

- **Rust crate (`nsh-query`)**: ergonomic hooks (`use_query`, `use_infinite_query`, `use_mutation`) built on top of `gpui-query` with optional `persist` and `http-cache` features.
- **TSX package (`nsh-query`)**: wraps a vendored `@tanstack/query-core` runtime with fine-grained NSH signals (`createQuery` / `useQuery`, `createMutation` / `useMutation`).
- **Six targets**: macOS, iOS, Android, Windows, Linux, and web, with no native module.

## Installation

Add the crate to your Rust workspace or install the TSX binding with the NSH CLI. The NSH version it needs is listed in the repository's `nsh.json`.

```bash
# TSX
nsh add github:SuperNSH/query

# Rust only (optional features: persist, http-cache)
cargo add nsh-query --features persist
```

## Quick Start

Define a keyed query and let `nsh-query` handle deduplication, background refetching, retries, and garbage collection. TSX uses `createQuery` and Rust uses `use_query_with`, with the same key and stale time. An NSH component runs once, so read query fields inside JSX.

```tsx
import { Text, View } from "nsh";
import { QueryClient, QueryClientProvider, createQuery } from "nsh-query";

const client = new QueryClient();

function Todos() {
  const todos = createQuery<string[]>(() => ({
    queryKey: ["todos"],
    queryFn: ({ signal }) =>
      fetch("https://api.example.com/todos", { signal }).then((r) => r.json()),
    staleTime: 30_000,
  }));

  return (
    <View>
      <Text>
        {todos.isPending
          ? "Loading..."
          : todos.isError
            ? "Failed to load todos."
            : `${todos.data.length} items`}
      </Text>
    </View>
  );
}

export function App() {
  return (
    <QueryClientProvider client={client}>
      <Todos />
    </QueryClientProvider>
  );
}
```
```rust
use std::time::Duration;
use nsh_query::{QueryOptions, use_query_with};

pub fn load_todos() -> nsh_query::Query<Vec<String>, String> {
    use_query_with(
        "todos",
        QueryOptions::default().stale_time(Duration::from_secs(30)),
        |_ctx| async { Ok(vec!["Ship unified docs".to_string()]) },
    )
}
```

## Deliberate Rust vs. TanStack Web Differences

- Default `stale_time` in Rust is **60 seconds** (TanStack Web defaults to `0`).
- `Query::status()` returns the `gpui-query` status; call `status_v5()` and `fetch_status()` when you want exact TanStack v5 parity.
- Value-typed options (`retry_if`, `initial_data`, `placeholder_data`) live on `QueryConfig<T, E>` via `use_query_config`.
