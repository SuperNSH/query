---
title: Overview
summary: Cache, deduplicate, retry, and persist async server state in Native Shell apps.
kind: overview
---

`nsh-query` manages async server state for Native Shell (NSH) apps. It caches responses by key, deduplicates concurrent requests, retries failures, runs mutations, paginates lists, and optionally saves cached data to NSH `Storage`.

<!-- sample-pair: examples/docs-tsx/src/hero.tsx | examples/docs-rust/src/hero.rs -->
```tsx
import { Text, View } from "nsh";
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
        QueryOptions::default().stale_time(Duration::from_secs(30)),
        |_ctx| async { Ok(vec!["Ship multi-repo docs".to_string()]) },
    )
}
```

## Platforms and install

`nsh-query` has no native module, so it runs on macOS, iOS, Android, Windows, Linux, and Web. These docs track `master`; install commands fetch `v0.5.0`, so newer fixes may be unreleased.

:::tsx
Runs unmodified `@tanstack/query-core` with an NSH adapter for signals, lifecycle focus, batching, and `Storage`. Add it from your app directory:

```bash
nsh add github:SuperNSH/query
```
:::

:::rust
Ports TanStack Query behavior to `snake_case` using NSH signals, tasks, and timers. Add the crate:

```bash
cargo add nsh-query
```
:::

## When to use it

- Your data comes from a server, database, or async API and can go stale.
- Multiple components read the same key and should share one request.
- You need retries, background refresh, pagination, optimistic updates, or offline pausing.

## When not to use it

- Local UI state such as the selected tab, open modal, or draft text. Use NSH `signal()`.
- Derived synchronous values. Use NSH `computed()`.
- One-off static config loaded once at startup.

## Intentionally unsupported

- **No Suspense boundaries.** Check pending state inside your view instead of throwing promises.
- **Manual online state.** Connectivity starts online and stays online until your app reports a change.
- **No DevTools overlay.** Read diagnostics directly if you want to build your own inspector.
- **No server rendering.** NSH apps run on the client, so client defaults apply everywhere.

:::tsx
Suspense hooks and `suspense: true` throw `ERR_NSH_QUERY_NO_SUSPENSE`. Call `onlineManager.setOnline(false)` from your connectivity listener, and read cache state with `useQueryDiagnostics()`.
:::

:::rust
Call `online_manager().set_online(false)` from your connectivity listener, and read cache state with `use_diagnostics()`.
:::

## Key defaults

:::tsx
Default `staleTime` is `0` ms and `gcTime` is 5 minutes. Keys accept JSON values, and `PersistQueryClientProvider` restores saved state automatically.
:::

:::rust
Default `stale_time` is 60 seconds (`Duration::ZERO` for immediate staleness) and `gc_time` is 5 minutes. Keys use string parts; `persist` restores manually via `restore_from_storage`.
:::

## Next steps

- [Quick start](/query/latest/docs/get-started/quick-start/)
- [Keep data fresh](/query/latest/docs/guides/keep-data-fresh/)
- [Todo app example](/query/latest/docs/examples/basic/)
- [Troubleshooting](/query/latest/docs/guides/troubleshooting/)
