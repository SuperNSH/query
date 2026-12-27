---
title: Troubleshooting
summary: Real symptoms, their exact causes in the codebase, and how to fix them.
---

## `NshQueryError: ERR_NSH_QUERY_NO_CLIENT`

- **Symptom**: `"No QueryClient set, use QueryClientProvider to set one"` thrown on mount in TSX.
- **Cause**: a hook ran without an ancestor `<QueryClientProvider>` and without an explicit `client` second argument.
- **Fix**: wrap your app root in `<QueryClientProvider client={client}>`, or pass `client` as the second argument to the hook. Note that an explicit `client` argument does **not** mount the client — call `client.mount()` on startup and `client.unmount()` on teardown if you need focus or reconnect refetches without a provider.

## `NshQueryError: ERR_NSH_QUERY_NO_SUSPENSE`

- **Symptom**: calling `useSuspenseQuery`, `useSuspenseInfiniteQuery`, `useSuspenseQueries`, or passing `suspense: true` throws `ERR_NSH_QUERY_NO_SUSPENSE`.
- **Cause**: NSH has no Suspense boundary.
- **Fix**: use `createQuery` / `useQuery` and check `query.isPending` (or `query.status`).

## Rust query does not refetch on remount or focus

- **Symptom**: data stays cached for a minute after remounting, unlike TSX.
- **Cause**: Rust's default `stale_time` is **60 seconds** (`CachePolicy::default()`), whereas TSX defaults to `0`.
- **Fix**: pass `.stale_time(Duration::ZERO)` on `QueryOptions` (or via `query_client().set_default_options(...)`) for TanStack's default behavior.

## Rust query is not persisted by `persist_to_storage`

- **Symptom**: `dehydrate(&client)` returns empty or omits a query that already succeeded.
- **Cause**: either the query was not built with `QueryConfig::persist()` (only opted-in queries serialize), its status is not `Status::Success`, or it is an infinite query (infinite queries are never persisted).
- **Fix**: build the query with `use_query_config` and `QueryConfig::from(...).persist()`.

## Rust `use_is_restoring()` is always `false`

- **Symptom**: loading fallback guarded by `use_is_restoring()` never shows in Rust.
- **Cause**: `restore_from_storage` is synchronous; nothing in `src/` ever sets the `restoring` signal to `true`.
- **Fix**: call `restore_from_storage` before mounting your root screen.

## Queries never pause when the device loses connectivity

- **Symptom**: `networkMode: "online"` still attempts fetches while offline.
- **Cause**: `onlineManager` starts `true` and `nsh-query` does not automatically subscribe to NSH's network status API.
- **Fix**: call `onlineManager.setOnline(false)` (TSX) or `online_manager().set_online(false)` (Rust) from your app's connectivity handler.

## TSX `isServer` constant reads `true`

- **Symptom**: importing `isServer` from `"nsh-query"` returns `true` even though retries and timers behave like a client.
- **Cause**: `isServer` checks `typeof window`, and NSH has no `window`. `tsx/nsh.ts` calls `environmentManager.setIsServer(() => false)` so `query-core` itself uses client mode.
- **Fix**: check `environmentManager.isServer()` instead of the `isServer` constant.

## Next steps

- [Rust and TSX differences](/query/latest/docs/get-started/rust-and-tsx-differences/)
- [Diagnostics and debugging](/query/latest/docs/guides/diagnostics/)
