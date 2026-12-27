---
title: Important Defaults
summary: Every default value for queries, mutations, infinite queries, and persistence in TSX and Rust.
---

After this page, you can predict when `nsh-query` fetches, retries, pauses, and garbage-collects without guessing.

## Query defaults

| Option | TSX (`@tanstack/query-core`) | Rust (`src/options.rs`) |
|---|---|---|
| `staleTime` / `stale_time` | `0` (always stale immediately) | `CachePolicy::default()` (**60 seconds**) |
| `gcTime` / `gc_time` | `300_000` ms (5 minutes) | `Duration::from_secs(300)` (5 minutes) |
| `retry` (queries) | `3` (4 attempts total) | `RetryPolicy::default()` (from `gpui-query`) |
| `retry` (`client.query`) | `false` (0 retries) | `RetryPolicy::no_retries()` when `retry` equals default |
| `retryDelay` / `retry_delay` | `Math.min(1000 * 2 ** failureCount, 30_000)` | From `RetryPolicy::default()` unless overridden |
| `retryOnMount` / `retry_on_mount` | `true` | `true` |
| `refetchOnMount` / `refetch_on_mount` | `true` (if stale) | `RefetchTrigger::IfStale` |
| `refetchOnWindowFocus` / `refetch_on_foreground` | `true` (if stale) | `RefetchTrigger::IfStale` |
| `refetchOnReconnect` / `refetch_on_reconnect` | `true` (if stale) | `RefetchTrigger::IfStale` |
| `refetchInterval` / `refetch_interval` | `false` (disabled) | `None` (disabled) |
| `refetchIntervalInBackground` / `refetch_interval_in_background` | `false` | `false` |
| `networkMode` / `network_mode` | `"online"` (`"offlineFirst"` when a per-query `persister` is set) | `NetworkMode::Online` |
| `subscribed` | `true` | `true` |
| `request` (Rust only) | Not applicable | `RequestPolicy::IgnoreWhileLoading` |
| `keep_previous_data` (Rust only) | Use `placeholderData: keepPreviousData` | `false` |
| `structuralSharing` | Enabled (`replaceEqualDeep`) | Off until `QueryConfig::structural_sharing` is set |

## Mutation defaults

| Option | TSX | Rust |
|---|---|---|
| `retry` | `0` (no retries) | `RetryPolicy::no_retries()` |
| `gcTime` / `gc_time` | `300_000` ms (5 minutes) | `Duration::from_secs(300)` (5 minutes) |
| `networkMode` / `network_mode` | `"online"` | `NetworkMode::Online` |

## Infinite query defaults

| Option | TSX | Rust (`src/infinite.rs`) |
|---|---|---|
| `maxPages` / `max_pages` | `undefined` (unbounded) | `None` (unbounded; overrides `gpui-query` core's 50-page default) |
| `gcTime` / `gc` | `300_000` ms (configurable) | Fixed `Duration::from_secs(300)` (not configurable) |
| `retry` | `3` | `RetryPolicy::default()` |
| Cache policy | Configurable (`staleTime`) | Fixed `CachePolicy::NoCache` |

## Persistence defaults

| Option | TSX | Rust (`persist` feature) |
|---|---|---|
| Storage key | `"nsh-query-client"` (`createStoragePersister`) | Caller-supplied `&str` |
| `throttleTime` | `1000` ms | Not applicable (synchronous manual save) |
| `maxAge` / `max_age` | `86_400_000` ms (24 hours) | `Duration::from_secs(24 * 60 * 60)` (24 hours) |
| `buster` | `""` | `""` |
| Default query filter | `state.status === "success"` | `state.status == Status::Success` (and query opted in with `.persist()`) |
| Default mutation filter | `defaultShouldDehydrateMutation` (`isPaused`) | `state.is_paused` (listed only; not restored) |

## Manager defaults

- **Focus**: `active` and `inactive` count as focused; only `background` counts as unfocused.
- **Online**: starts `true` in both TSX and Rust until your app calls `onlineManager.setOnline(false)` or `online_manager().set_online(false)`.
- **Server detection (TSX)**: `tsx/nsh.ts` calls `environmentManager.setIsServer(() => false)` so client defaults apply even though NSH has no `window`.

## Next steps

- [Stale time, GC, and refetching](/query/latest/docs/guides/stale-gc-and-refetching/)
- [Retries and backoff](/query/latest/docs/guides/retries-and-backoff/)
- [Rust and TSX differences](/query/latest/docs/get-started/rust-and-tsx-differences/)
