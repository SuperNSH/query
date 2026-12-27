---
title: Diagnostics and Debugging
summary: Inspect live query and mutation cache state and build an in-app debug panel.
---

<!-- sample-pair: examples/docs-tsx/src/guide_diagnostics.tsx | examples/docs-rust/src/guide_diagnostics.rs -->
```tsx
import { mount, Text, View } from "nsh";
import {
  createQuery,
  QueryClient,
  QueryClientProvider,
  useIsFetching,
  useIsMutating,
  useQueryDiagnostics,
} from "nsh-query";

const client = new QueryClient();

function QueryDebugPanel() {
  const diagnostics = useQueryDiagnostics();
  const fetching = useIsFetching();
  const mutating = useIsMutating();

  return (
    <View class="gap-1">
      <Text>{`Fetching: ${fetching()}, Mutating: ${mutating()}`}</Text>
      <Text>{`${diagnostics().queries.length} queries, ${diagnostics().mutations.length} mutations`}</Text>
      {diagnostics().queries.map((entry) => (
        <Text>{`${entry.queryHash}: ${entry.status}/${entry.fetchStatus} (obs=${entry.observers})`}</Text>
      ))}
    </View>
  );
}

function DiagnosticsScreen() {
  const greeting = createQuery(() => ({ queryKey: ["greeting"], queryFn: async () => "Hello" }));

  return (
    <View class="gap-2 p-4">
      <Text>{greeting.data ?? "..."}</Text>
      <QueryDebugPanel />
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <DiagnosticsScreen />
  </QueryClientProvider>
));
```
```rust
use nsh_core::prelude::*;
use nsh_query::{QueryFilters, use_diagnostics, use_is_fetching, use_is_mutating, use_query};

#[component]
pub fn QueryDebugPanel() -> impl IntoElement {
    let diagnostics = use_diagnostics();
    let fetching = use_is_fetching(QueryFilters::default());
    let mutating = use_is_mutating(nsh_query::MutationFilters::default());

    view()
        .gap_1()
        .child(text(move || {
            format!("Fetching: {}, Mutating: {}", fetching.get(), mutating.get())
        }))
        .child(text(move || {
            let snapshot = diagnostics.get();
            format!(
                "{} queries, {} mutations",
                snapshot.query_count, snapshot.mutation_count
            )
        }))
}

#[component]
pub fn DiagnosticsScreen() -> impl IntoElement {
    let greeting =
        use_query::<String, String, _, _>("greeting", |_ctx| async { Ok("Hello".to_owned()) });

    view()
        .gap_2()
        .p_4()
        .child(text(move || greeting.data().unwrap_or_default()))
        .child(query_debug_panel())
}
```

## Snapshot shape differences

| Field | TSX (`useQueryDiagnostics`) | Rust (`use_diagnostics` / `client.diagnostics()`) |
|---|---|---|
| Top-level | `{ queries, mutations }` (use `.length`) | `ClientDiagnostic { query_count, mutation_count, queries, mutations }` |
| Query key | `queryHash: string`, `queryKey: readonly unknown[]` | `key: String` (`QueryKey::to_path()`) |
| Query status | `status: string`, `fetchStatus: string` | `status: QueryStatus` (`gpui-query`) |
| Cache info | `observers: number`, `stale: boolean`, `dataUpdatedAt: number` | `cache_policy: String`, `cache_age_ms: Option<u64>`, `cache_hits: u64` |
| Retry count | `failureCount: number` | `retry_count: u32` |
| Mutation entry | `mutationId`, `mutationKey`, `status`, `failureCount` | `key: Option<String>`, `status: MutationStatus`, `retry_count: u32` |

In TSX, `useQueryDiagnostics` uses `replaceEqualDeep` so identical snapshots do not wake bindings. In Rust, `use_diagnostics()` returns a `Memo<ClientDiagnostic>` driven by `client.activity()`, so `cache_age_ms` reflects the timestamp of the last cache activity rather than ticking every millisecond.

## Cache event subscriptions

For logging or custom tooling:

- **TSX**: `client.getQueryCache().subscribe(listener)` and `client.getMutationCache().subscribe(listener)` return an unsubscribe function.
- **Rust**: `client.get_query_cache().subscribe(listener)` and `client.get_mutation_cache().subscribe(listener)` return a `CacheSubscription`. Call `.stop()` to unsubscribe.

You can also register global callbacks in Rust via `client.set_config(QueryClientConfig::new().query_cache(...).mutation_cache(...))`.

## Next steps

- [Performance](/query/latest/docs/guides/performance/)
- [Troubleshooting](/query/latest/docs/guides/troubleshooting/)
