---
title: Coming from TanStack Query
summary: What matches TanStack Query v5, what behaves differently on NSH, and what is missing.
---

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
- **`environmentManager.setIsServer(() => false)`**: NSH has no `window`, so `nsh-query` forces client behavior (retries default to 3, `gcTime` defaults to 5 minutes, timers run). The deprecated `isServer` boolean constant still reads `true` because it checks `typeof window === "undefined" || "Deno" in globalThis`. Check `environmentManager.isServer()` instead.
- **Notifications use NSH `batch`**: `notifyManager.setBatchNotifyFunction(batch)` runs updates in one NSH batch.
- **Focus follows NSH lifecycle**: `QueryClientProvider` listens to `lifecycle()`. Both `active` and `inactive` count as focused; only `background` counts as unfocused. Focus tracking is reference-counted across mounted providers, so unmounting one provider leaves tracking active while another remains mounted.
- **Online is manual**: `onlineManager.isOnline()` starts `true` and stays `true` until your app calls `onlineManager.setOnline(false)`. `nsh-query` does not automatically subscribe to NSH's network status API.
- **Client is read once per component**: changing the `client` prop or accessor later does not rebind an existing hook.
- **`useQueries` `combine` presence is read once**: switching between combined and uncombined shapes requires a new component.
- **`mutate` never rejects**: the adapter attaches `.catch(noop)`. Use `mutateAsync` when you need a promise.
- **Adapter errors carry codes**: `NshQueryError` has a `code` property (`ERR_NSH_QUERY_NO_CLIENT`, `ERR_NSH_QUERY_NO_SUSPENSE`, `ERR_NSH_QUERY_COMBINE_VALUE`).
- **`StoragePersisterOptions` shadows core's type**: the exported `StoragePersisterOptions` is `createStoragePersister`'s options (without `storage`), shadowing the type of the same name from `@tanstack/query-persist-client-core`.

## Two classic React-to-NSH traps

### 1. Early returns never update

NSH components run once. Returning early based on `query.isPending` reads the value once at mount and never switches to the loaded UI:

```text
// Before (broken on NSH — runs once, stuck on "Loading...")
function User() {
  const query = useQuery(() => ({ queryKey: ["user"], queryFn: loadUser }));
  if (query.isPending) return <Text>Loading...</Text>;
  return <Text>{query.data?.name}</Text>;
}

// After (reactive — branch inside JSX)
function User() {
  const query = useQuery(() => ({ queryKey: ["user"], queryFn: loadUser }));
  return (
    <View>
      {query.isPending ? <Text>Loading...</Text> : <Text>{query.data?.name}</Text>}
    </View>
  );
}
```

### 2. Status hooks return functions

`useIsFetching`, `useIsMutating`, `useMutationState`, and `useIsRestoring` return reactive accessor functions, not raw values. A function is always truthy, so omitting `()` silently takes the wrong branch:

```text
// Before (broken — `isRestoring` is a function, always truthy)
const isRestoring = useIsRestoring();
return <Text>{isRestoring ? "Restoring..." : "Ready"}</Text>;

// After (call the accessor inside JSX)
const isRestoring = useIsRestoring();
return <Text>{isRestoring() ? "Restoring..." : "Ready"}</Text>;
```

### The complete screen

Both fixes in one app. It shows "Loading..." and "Fetching", then the name and "Idle".

<!-- sample: examples/docs-tsx/src/from_tanstack.tsx -->
```tsx
import { mount, Text, View } from "nsh";
import { QueryClient, QueryClientProvider, useIsFetching, useIsRestoring, useQuery } from "nsh-query";

const client = new QueryClient();

function User() {
  const query = useQuery<{ name: string }>(() => ({
    queryKey: ["user"],
    queryFn: () => new Promise((resolve) => setTimeout(() => resolve({ name: "Ada" }), 500)),
  }));

  return (
    <View class="gap-2">
      {query.isPending ? <Text>Loading...</Text> : <Text>{query.data?.name ?? "No user"}</Text>}
    </View>
  );
}

function Banner() {
  const fetching = useIsFetching();
  const restoring = useIsRestoring();

  return (
    <View class="gap-2">
      <Text>{fetching() > 0 ? "Fetching" : "Idle"}</Text>
      <Text>{restoring() ? "Restoring..." : "Ready"}</Text>
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <View class="gap-2 p-4">
      <User />
      <Banner />
    </View>
  </QueryClientProvider>
));
```

## What is missing or unsupported

- **Suspense hooks**: `useSuspenseQuery`, `useSuspenseInfiniteQuery`, and `useSuspenseQueries` exist only to throw `NshQueryError` with code `ERR_NSH_QUERY_NO_SUSPENSE`. Passing `suspense: true` to `useQuery`, `useInfiniteQuery`, or `useQueries` (including via a reactive options update) throws the same error. NSH has no Suspense boundary; check `isPending` instead.
- **Built-in DevTools UI**: there is no floating DevTools panel. Use `useQueryDiagnostics()` (TSX) or `use_diagnostics()` (Rust) to build your own.
- **Automatic network detection**: call `onlineManager.setOnline(...)` / `online_manager().set_online(...)` from your app's connectivity listener.
- **SSR / streaming hydration**: NSH apps run on the client; `environmentManager.isServer()` is forced to `false`.

## Coming to Rust from TanStack Query

The Rust crate ports the behavior in `snake_case`, with differences documented on [Rust and TSX differences](/query/latest/docs/get-started/rust-and-tsx-differences/).

## Next steps

- [Rust and TSX differences](/query/latest/docs/get-started/rust-and-tsx-differences/)
- [Important defaults](/query/latest/docs/guides/important-defaults/)
- [TSX API: `@tanstack/query-core` re-exports](/query/latest/docs/api/tsx/tanstack-core/)
