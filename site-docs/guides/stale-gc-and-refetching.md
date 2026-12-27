---
title: Stale Time, Garbage Collection, and Refetching
summary: Control freshness windows, cache retention, focus refetches, reconnect refetches, and polling.
---

<!-- sample-pair: examples/docs-tsx/src/guide_stale_refetch.tsx | examples/docs-rust/src/guide_stale_refetch.rs -->
```tsx
import { mount, Text } from "nsh";
import { createQuery, QueryClient, QueryClientProvider } from "nsh-query";

const client = new QueryClient();

function LiveMetrics() {
  const metrics = createQuery<{ activeUsers: number }>(() => ({
    queryKey: ["metrics"],
    queryFn: ({ signal }) =>
      fetch("https://api.example.com/metrics", { signal }).then(
        (r) => r.json() as Promise<{ activeUsers: number }>,
      ),
    staleTime: 30_000,
    gcTime: 5 * 60_000,
    refetchOnWindowFocus: true,
    refetchOnReconnect: true,
    refetchInterval: 15_000,
    refetchIntervalInBackground: false,
  }));

  return <Text>{`${metrics.data?.activeUsers ?? 0} active`}</Text>;
}

mount(() => (
  <QueryClientProvider client={client}>
    <LiveMetrics />
  </QueryClientProvider>
));
```
```rust
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{QueryOptions, RefetchTrigger, use_query_with};

#[component]
pub fn LiveMetrics() -> impl IntoElement {
    let samples = Rc::new(Cell::new(0_u32));
    let metrics = use_query_with::<u32, String, _, _>(
        "metrics",
        QueryOptions::new()
            .stale_time(Duration::from_secs(30))
            .gc_time(Duration::from_secs(300))
            .refetch_on_window_focus(RefetchTrigger::IfStale)
            .refetch_on_reconnect(RefetchTrigger::IfStale)
            .refetch_interval(Duration::from_secs(15))
            .refetch_interval_in_background(false),
        move |_ctx| {
            samples.set(samples.get() + 1);
            let active = samples.get();
            async move { Ok(active) }
        },
    );

    text(move || format!("{} active", metrics.data().unwrap_or(0)))
}
```

## Stale time vs GC time

- **`staleTime` / `stale_time`** controls **freshness**: while data is fresh, mounting a new observer or refocusing the app reuses the cached value without fetching. Once stale, the cached value is still shown immediately while a background refetch runs. In Rust, the first user of a key fixes its `stale_time`; later calls passing `.stale_time(...)` do not replace it (only `Fetched::with_policy` on a successful fetch changes the policy).
- **`gcTime` / `gc_time`** controls **retention**: while at least one observer is mounted, the entry stays in memory forever. When the last observer unmounts (or for unobserved `set_data`, `prefetch`, `fetch_query`, or infinite entries immediately upon creation), a timer removes it after `gcTime` (default 5 minutes).

## Focus refetching

Both TSX (`QueryClientProvider`) and Rust (`focus_manager()`) follow NSH's `lifecycle()`:

- `Active` and `Inactive` (visible without input focus) both count as **focused**.
- Only `Background` counts as **unfocused**.

When the app returns from `Background`, queries refetch according to `refetchOnWindowFocus` (TSX) or `refetch_on_foreground` / alias `refetch_on_window_focus` (Rust: `RefetchTrigger::IfStale`, `Always`, or `Never`).

In TSX, focus tracking on the global `focusManager` is reference-counted across mounted `QueryClientProvider` instances, so unmounting one provider leaves focus tracking active while another remains mounted.

## Mount and reconnect refetching

- **`refetchOnMount` / `refetch_on_mount`**: defaults to `true` / `IfStale` when data exists. When there is no data yet, mount loads unless `retryOnMount` / `retry_on_mount` is `false` and the previous attempt ended in error.
- **`refetchOnReconnect` / `refetch_on_reconnect`**: defaults to `true` / `IfStale`. Runs when `onlineManager` transitions from offline (`false`) to online (`true`).

## Polling with `refetchInterval`

- Pass a fixed duration (`15_000` ms in TSX, `Duration::from_secs(15)` in Rust) or a function (`refetchInterval: (query) => ...` in TSX, `refetch_interval_fn(|| Some(Duration))` in Rust).
- In Rust, `refetch_interval_fn` is called again after each fetch settles and stops permanently when it returns `None`.
- By default, polling pauses while the app is in `Background` and continues while `Inactive` or `Active`. Set `refetchIntervalInBackground: true` / `refetch_interval_in_background(true)` to keep polling in the background.

## Server-driven freshness (Rust)

In Rust, `use_query_with_policy` and `QueryClient::fetch_query_with_policy` let the fetcher return `Fetched::with_policy(data, CachePolicy)`, replacing the entry's cache policy on success. `CachePolicy::StaleWhileRevalidate { ttl_ms, stale_ms }` is also supported via `QueryOptions::stale_while_revalidate(ttl, stale)`.

## Next steps

- [Important defaults](/query/latest/docs/guides/important-defaults/)
- [Offline and network mode](/query/latest/docs/guides/offline-and-network-mode/)
- [HTTP caching (Rust)](/query/latest/docs/guides/http-caching/)
