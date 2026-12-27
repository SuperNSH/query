---
title: Status and Fetch Status
summary: Render loading, paused, error, empty, and background refresh states accurately in the UI.
---

<!-- sample-pair: examples/docs-tsx/src/guide_status.tsx | examples/docs-rust/src/guide_status.rs -->
```tsx
import { effect, mount, network, Text, View } from "nsh";
import { createQuery, onlineManager, QueryClient, QueryClientProvider } from "nsh-query";

const client = new QueryClient();

function StatusScreen() {
  effect(() => onlineManager.setOnline(network().online));
  const items = createQuery<string[], Error>(() => ({
    queryKey: ["items"],
    queryFn: async ({ signal }) => {
      const res = await fetch("https://api.example.com/items", { signal });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      return res.json() as Promise<string[]>;
    },
    retry: 1,
  }));

  return (
    <View class="gap-2 p-4">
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
      <Text role="button" onPress={() => void items.refetch()}>
        Refresh
      </Text>
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <StatusScreen />
  </QueryClientProvider>
));
```
```rust
use nsh_core::prelude::*;
use nsh_query::{Status, use_query};

#[component]
pub fn StatusScreen() -> impl IntoElement {
    let items = use_query::<Vec<String>, String, _, _>("items", |_ctx| async {
        Ok(vec!["one".to_owned()])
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

## Two independent axes

A query has two separate state values:

1. **Data status** (`status` in TSX, `status_v5()` in Rust):
   - `pending`: no data yet.
   - `success`: data is present (stays `success` during background refetches).
   - `error`: the last fetch failed (existing data remains if it was a refetch error).
2. **Fetch status** (`fetchStatus` in TSX, `fetch_status()` in Rust):
   - `fetching`: a request is running now.
   - `paused`: a request wants to run, but is waiting for connectivity (`onlineManager`).
   - `idle`: nothing is running.

## Mapping states to UI

| Condition | UI to render |
|---|---|
| `isPending && isPaused` | Offline message ("Waiting for network...") |
| `isLoading` (`isPending && isFetching`) | Full-screen or inline loading spinner |
| `isLoadingError` (`isError && !hasData`) | Blocking error with retry button |
| `isSuccess` and empty array | Empty state ("No items yet.") |
| `isRefetching` (`isFetching && !isPending`) | Keep cached data visible; show subtle refresh indicator |
| `isRefetchError` (`isError && hasData`) | Keep cached data visible; show non-blocking warning banner |

## Rust caveat: `status()` vs `status_v5()`

In Rust, `Query::status()` still returns `gpui-query`'s `QueryStatus` for backward compatibility. Use `query.status_v5()` when you want exact TanStack v5 semantics (`Status::Pending`, `Status::Success`, `Status::Error`).

`Query::is_pending()`, `Query::is_success()`, `Query::is_error()`, `Query::is_failure()`, `Query::is_loading()`, `Query::is_loading_error()`, `Query::is_refetch_error()`, and `Query::is_refetching()` all read `status_v5()`.

## Next steps

- [Important defaults](/query/latest/docs/guides/important-defaults/)
- [Offline and network mode](/query/latest/docs/guides/offline-and-network-mode/)
- [Error boundaries and resetting errors](/query/latest/docs/guides/error-boundaries/)
