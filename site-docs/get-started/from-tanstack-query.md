---
title: Coming from TanStack Query
summary: What matches TanStack Query v5, what behaves differently on NSH, and what is missing.
---

After this page, you know which TanStack Query habits carry over unchanged and which ones hit NSH-specific differences.

## What is the same

In TSX, `nsh-query` runs unmodified `@tanstack/query-core` 5.107.1:

- Query keys, prefix matching, invalidation, cancellation, deduplication.
- `staleTime`, `gcTime`, `retry`, `retryDelay`, `networkMode`, `refetchOnWindowFocus`, `refetchOnMount`, `refetchOnReconnect`, `refetchInterval`, `refetchIntervalInBackground`.
- `useQuery`, `useInfiniteQuery`, `useMutation`, `useQueries`, `useIsFetching`, `useIsMutating`, `useMutationState`, `usePrefetchQuery`, `usePrefetchInfiniteQuery`.
- `queryOptions`, `infiniteQueryOptions`, `mutationOptions`.
- `QueryClient`, `QueryCache`, `MutationCache`, `dehydrate`, `hydrate`, `HydrationBoundary`, `PersistQueryClientProvider`.
- Every query-core helper (`hashKey`, `matchQuery`, `matchMutation`, `keepPreviousData`, `skipToken`, `replaceEqualDeep`, `experimental_streamedQuery`).

`createQuery`, `createInfiniteQuery`, `createMutation`, and `createQueries` are aliases of the `use*` names for teams that prefer Solid-style naming.

## What differs in TSX

- **Options are accessors for reactivity**: pass `() => ({ queryKey: ["user", id()], ... })` so changing signals move the query to a new key. A plain object is read once.
- **Result fields are getters over memos**: reading `query.data` inside a binding wakes only when `data` changes. Avoid destructuring the result at the top of the component.
- **`environmentManager.setIsServer(() => false)`**: NSH has no `window`, so `tsx/nsh.ts` forces client behavior (retries default to 3, `gcTime` defaults to 5 minutes, timers run). The exported `isServer` constant still reads `true` because it checks `typeof window === "undefined" || "Deno" in globalThis` (note that upstream 5.107.1 exports a boolean at runtime while its `.d.ts` types it as `() => boolean`).
- **Notifications use NSH `batch`**: `notifyManager.setBatchNotifyFunction(batch)` runs updates in one NSH batch.
- **Focus follows NSH lifecycle**: `QueryClientProvider` listens to `lifecycle()`. Both `active` and `inactive` count as focused; only `background` counts as unfocused. The listener lives on the global `focusManager`, so the last mounted `QueryClientProvider` owns it, and unmounting any provider calls `releaseLifecycle()` and stops focus tracking for any other mounted provider.
- **Online is manual**: `onlineManager.isOnline()` starts `true` and stays `true` until your app calls `onlineManager.setOnline(false)`. `nsh-query` does not automatically subscribe to NSH's network status API.
- **Client is read once per component**: changing the `client` prop or accessor later does not rebind an existing hook.
- **`useQueries` `combine` presence is read once**: switching between combined and uncombined shapes requires a new component.
- **`mutate` never rejects**: the adapter attaches `.catch(noop)`. Use `mutateAsync` when you need a promise.
- **Adapter errors carry codes**: `NshQueryError` has a `code` property (`ERR_NSH_QUERY_NO_CLIENT`, `ERR_NSH_QUERY_NO_SUSPENSE`).
- **`StoragePersisterOptions` shadows core's type**: the exported `StoragePersisterOptions` is `createStoragePersister`'s options (without `storage`), shadowing the type of the same name from `@tanstack/query-persist-client-core`.

## What is missing or unsupported

- **Suspense hooks**: `useSuspenseQuery`, `useSuspenseInfiniteQuery`, and `useSuspenseQueries` exist only to throw `NshQueryError` with code `ERR_NSH_QUERY_NO_SUSPENSE`. Passing `suspense: true` on mount to `useQuery` or `useInfiniteQuery` throws the same error (`useBaseQuery` checks `suspense` once at mount). NSH has no Suspense boundary; check `isPending` instead.
- **Built-in DevTools UI**: there is no floating DevTools panel. Use `useQueryDiagnostics()` (TSX) or `use_diagnostics()` (Rust) to build your own.
- **Automatic network detection**: call `onlineManager.setOnline(...)` / `online_manager().set_online(...)` from your app's connectivity listener.
- **SSR / streaming hydration**: NSH apps run on the client; `environmentManager.isServer()` is forced to `false`.

## Coming to Rust from TanStack Query

The Rust crate ports the behavior in `snake_case`, with differences documented on [Rust and TSX differences](/query/latest/docs/get-started/rust-and-tsx-differences/).

## Next steps

- [Rust and TSX differences](/query/latest/docs/get-started/rust-and-tsx-differences/)
- [Important defaults](/query/latest/docs/guides/important-defaults/)
- [TSX API: `@tanstack/query-core` re-exports](/query/latest/docs/api/tsx/tanstack-core/)
