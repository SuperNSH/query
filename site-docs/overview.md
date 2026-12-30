---
title: Overview
summary: Load, cache, retry, and persist server data in Native Shell apps.
kind: overview
---

`nsh-query` loads data from your server and keeps a copy in your Native Shell (NSH) app. Two screens asking for the same data send one request. It also retries failures, updates data, loads lists in pages, and saves cached results offline.

<!-- sample-pair: examples/docs-tsx/src/hero.tsx | examples/docs-rust/src/hero.rs -->
```tsx
import { Text, View } from "nsh";
import { QueryClient, QueryClientProvider, createQuery } from "nsh-query";

const client = new QueryClient();

function Todos() {
  const todos = createQuery<string[]>(() => ({
    queryKey: ["todos"],
    queryFn: async () => ["Buy milk"],
    staleTime: 30_000,
  }));

  return (
    <View>
      <Text>{`${todos.data?.length ?? 0} todos`}</Text>
    </View>
  );
}

export function TodosScreen() {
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

pub fn todos_query() -> nsh_query::Query<Vec<String>, String> {
    use_query_with(
        "todos",
        QueryOptions::new().stale_time(Duration::from_secs(30)),
        |_ctx| async { Ok(vec!["Buy milk".to_owned()]) },
    )
}
```

## Platforms and install

`nsh-query` ships no native module. It runs on macOS, iOS, Android, Windows, Linux, and Web.

:::tsx
It is [TanStack Query](https://tanstack.com/query), a popular data-fetching library for the web, made to work in NSH. It uses NSH signals, app focus events, and device storage (`Storage`). Add it from your app directory:

```bash
nsh add github:SuperNSH/query
```
:::

:::rust
It follows the caching model of [TanStack Query](https://tanstack.com/query), a popular data-fetching library for the web. Names use `snake_case`, and it runs on NSH signals, tasks, and timers. Add the crate:

```bash
cargo add nsh-query
```
:::

## When to use it

- Your data comes from a server, database, or async API and can go out of date.
- More than one screen reads the same data and should share a single request.
- You need retries, background refresh, pagination, instant UI updates before the server replies (optimistic updates), or offline mode.

## When not to use it

- Local UI state like a selected tab, open modal, or draft text. Use NSH `signal()`.
- Values derived from local state. Use NSH `computed()`.
- Static config loaded once at startup.

## Limits

`nsh-query` does not support server rendering or Suspense, which is React's way to show a loading screen. It has no built-in DevTools, the debug panel that TanStack Query offers. You can build a small one, as shown in [Troubleshooting](/query/latest/docs/guides/troubleshooting/). It does not watch the network by itself. You connect it once, as shown in [Handle offline mode and persistence](/query/latest/docs/guides/persistence/).

## Next steps

- [Quick start](/query/latest/docs/get-started/quick-start/)
- [Keep data fresh](/query/latest/docs/guides/keep-data-fresh/)
- [Create, update, and delete data](/query/latest/docs/guides/mutations/)
- [Handle offline mode and persistence](/query/latest/docs/guides/persistence/)
- [Cache HTTP responses in Rust](/query/latest/docs/guides/http-caching/)
- [Todo app with optimistic updates](/query/latest/docs/examples/basic/)
- [TSX API](/query/latest/docs/api/tsx/)
- [Rust API](/query/latest/docs/api/rust/)
