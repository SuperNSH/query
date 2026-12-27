---
title: Troubleshooting
summary: Real symptoms, their exact causes in the codebase, and how to fix them.
---

After this page, you can quickly diagnose the most common `nsh-query` errors and surprising behaviors.

## `NshQueryError: ERR_NSH_QUERY_NO_CLIENT`

- **Symptom**: `"No QueryClient set, use QueryClientProvider to set one"` thrown on mount in TSX.
- **Cause**: a hook ran without an ancestor `<QueryClientProvider>` and without an explicit `client` second argument.
- **Fix**: wrap your app root in `<QueryClientProvider client={client}>`, or pass `client` as the second argument to the hook.

## `NshQueryError: ERR_NSH_QUERY_NO_SUSPENSE`

- **Symptom**: calling `useSuspenseQuery`, `useSuspenseInfiniteQuery`, `useSuspenseQueries`, or passing `suspense: true` throws `ERR_NSH_QUERY_NO_SUSPENSE`.
- **Cause**: NSH has no Suspense boundary.
- **Fix**: use `createQuery` / `useQuery` and check `query.isPending` (or `query.status`).

## Rust query does not refetch on remount or focus

- **Symptom**: data stays cached for a minute after remounting, unlike TSX.
- **Cause**: Rust's default `stale_time` is **60 seconds** (`CachePolicy::default()`), whereas TSX defaults to `0`.
- **Fix**: pass `.stale_time(Duration::ZERO)` on `QueryOptions` (or via `query_client().set_default_options(...)`) for TanStack's default behavior.

## Rust `QueryOptions` override ignored when set to a built-in default

- **Symptom**: you set a client or prefix default (for example `gc_time(10s)` or `stale_time(5s)` or `keep_previous_data()`), then try to override a single query back to `gc_time(300s)` or `stale_time(60s)`, and the client default wins instead.
- **Cause**: `QueryOptions::over` in `src/options.rs` treats any field equal to `QueryOptions::default()` as "unset" and replaces it with the client/prefix default. Boolean flags `keep_previous_data` and `refetch_interval_in_background` can only be turned `true`, never back to `false`.
- **Fix**: do not set a client default to a value you need to override back to the built-in default; use prefix defaults (`set_query_defaults`) for the subset that needs non-default behavior.

## Rust `Query::is_pending()` disagrees with `status_v5()`

- **Symptom**: during certain transitions, `query.is_pending()` differs from `query.status_v5() == Status::Pending`.
- **Cause**: `Query::is_pending()` reads `gpui-query`'s `core_pending` memo (`resource.is_pending()`), not `status_v5()`.
- **Fix**: check `query.status_v5() == Status::Pending` when you need exact TanStack v5 status semantics.

## Rust `Query::error()` does not trigger `catch_error`

- **Symptom**: `throw_on_error()` is set on `QueryConfig`, the query fails, and `catch_error` does not catch anything.
- **Cause**: `Query::error()` never panics; only `Query::with()`, `Query::data()`, and `Query::select()` panic when `status_v5() == Error && !fetching`.
- **Fix**: read `query.data()` or `query.with(...)` inside the `catch_error` subtree. (For mutations, `Mutation::error()` does panic.)

## Rust query is not persisted by `persist_to_storage`

- **Symptom**: `dehydrate(&client)` returns empty or omits a query that already succeeded.
- **Cause**: either the query was not built with `QueryConfig::persist()` (only opted-in queries serialize), its status is not `Status::Success`, or it is an infinite query (`InfEntry::dehydrate` always returns `None`).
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

## TSX `QueryClientProvider` focus stops after unmount

- **Symptom**: unmounting a secondary `QueryClientProvider` stops focus refetching in another mounted provider.
- **Cause**: `focusManager` in `query-core` is a single module-level object; the provider's cleanup calls `releaseLifecycle()`.
- **Fix**: mount one `QueryClientProvider` at the app root.

## Next steps

- [Rust and TSX differences](/query/latest/docs/get-started/rust-and-tsx-differences/)
- [Diagnostics and debugging](/query/latest/docs/guides/diagnostics/)
