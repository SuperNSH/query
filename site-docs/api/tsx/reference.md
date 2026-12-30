---
title: TSX API
summary: Every hook, component, function, and type that TSX apps use from nsh-query.
kind: api
---

Import every item on this page from `nsh-query`. For Rust, see the [Rust API](/query/latest/docs/api/rust/).

The examples leave out imports. In them, `fetchTodos`, `fetchTodo`, `fetchPage`, and `saveTodo` are your own async functions. `Todo` is your own type with the fields `id` and `title`. `TodoPage` is your own type with the fields `items` and `next`.

A hook is *mounted* while the component that called it is on screen.

The guides use the names `createQuery`, `createQueries`, `createInfiniteQuery`, and `createMutation`. They are the same functions as the `use` names here.

Every hook takes options, or a function that returns options. Use a function when an option reads a signal or a prop, so the hook follows its changes. Signatures call such a function `Accessor`. That type comes from `nsh`.

A `?` after a name means you can leave it out. In option tables, `Query` is the cached query, and `TError` and `DefaultError` are `Error` unless you change them.

## Find what you need

| Task | Start with |
|---|---|
| [Load data](#load-data) | `useQuery` |
| [Load lists page by page](#load-lists-page-by-page) | `useInfiniteQuery` |
| [Change data](#change-data) | `useMutation` |
| [Set up the client](#set-up-the-client) | `QueryClientProvider` |
| [Read and change the cache](#read-and-change-the-cache) | `QueryClient` |
| [React to every query and mutation](#querycache) | `QueryCache` |
| [Load data early](#load-data-early) | `usePrefetchQuery` |
| [Watch activity](#watch-activity) | `useIsFetching` |
| [Handle errors](#handle-errors) | `errorCodes` |
| [Keep data after a restart](#keep-data-after-a-restart) | `createStoragePersister` |
| [Follow the connection and the app state](#follow-the-connection-and-the-app-state) | `onlineManager` |

## Load data

### `useQuery`

Loads data for a key, caches it, and returns an object that updates as the data changes.

Read fields such as `data` and `isPending` inside your view. Destructuring them reads them only once.

`createQuery` is the same function under the name the guides use: `const createQuery = useQuery`.

**Signatures:**

- `function useQuery<TQueryFnData = unknown, TError = DefaultError, TData = TQueryFnData, TQueryKey extends QueryKey = QueryKey>(options: Accessor<DefinedInitialDataOptions<TQueryFnData, TError, TData, TQueryKey>> | DefinedInitialDataOptions<TQueryFnData, TError, TData, TQueryKey>, queryClient?: QueryClient | Accessor<QueryClient | undefined>): DefinedQueryObserverResult<TData, TError>`
- `function useQuery<TQueryFnData = unknown, TError = DefaultError, TData = TQueryFnData, TQueryKey extends QueryKey = QueryKey>(options: Accessor<UndefinedInitialDataOptions<TQueryFnData, TError, TData, TQueryKey>> | UndefinedInitialDataOptions<TQueryFnData, TError, TData, TQueryKey>, queryClient?: QueryClient | Accessor<QueryClient | undefined>): QueryObserverResult<TData, TError>`

**Throws:**

- `NshQueryError` with code `ERR_NSH_QUERY_NO_CLIENT` when you pass no client and there is no `QueryClientProvider` above.
- `NshQueryError` with code `ERR_NSH_QUERY_NO_SUSPENSE` when `suspense` is `true`.
- The error from `queryFn`, when `throwOnError` is `true` or returns `true`. Your nearest `ErrorBoundary` receives it.

**Example**

<!-- sample: examples/tsx-app/tests/api_examples.tsx#use-query -->
```tsx
export function Todos() {
  const todos = useQuery<Todo[]>({ queryKey: ["todos"], queryFn: fetchTodos });
  return <Text>{todos.isPending ? "Loading..." : `${todos.data?.length ?? 0} todos`}</Text>;
}
```

### `UseQueryOptions`

Options for `useQuery` and `queryOptions`.

**Signature:** `type UseQueryOptions<TQueryFnData = unknown, TError = DefaultError, TData = TQueryFnData, TQueryKey extends QueryKey = QueryKey> = QueryObserverOptions<TQueryFnData, TError, TData, TQueryFnData, TQueryKey>`

| Name | Type | Default | Summary |
|---|---|---|---|
| `queryKey` | `TQueryKey` | required | The name of the data in the cache. Put every value that the request uses in it. |
| `queryFn` | `QueryFunction<TQueryFnData, TQueryKey> \| typeof skipToken` | required, unless your default options set it | Your function that loads the data. It must return data or throw an error. Pass `skipToken` to turn the query off. |
| `enabled?` | `boolean \| ((query: Query) => boolean)` | `true` | Set it to `false` to stop the query from loading by itself. |
| `staleTime?` | `number \| "static" \| ((query: Query) => number \| "static")` | `0` | How long data stays fresh, in milliseconds. Fresh data is not loaded again by itself. `"static"` means always fresh, and `invalidateQueries` does not reload it either. |
| `gcTime?` | `number` | `300000` (5 minutes) | How long unused data stays in memory, in milliseconds. |
| `retry?` | `boolean \| number \| ((failureCount: number, error: TError) => boolean)` | `3` | How often a failed load is tried again. `true` means without end. |
| `retryDelay?` | `number \| ((failureCount: number, error: TError) => number)` | 1 second, then doubled each time, up to 30 seconds | How long to wait before each retry, in milliseconds. |
| `retryOnMount?` | `boolean \| ((query: Query) => boolean)` | `true` | Loads again when a screen opens on a query that failed. |
| `refetchInterval?` | `number \| false \| ((query: Query) => number \| false \| undefined)` | `false`, no timer | Loads again on a timer, in milliseconds. |
| `refetchIntervalInBackground?` | `boolean` | `false` | Keeps that timer running while the app is in the background. |
| `refetchOnMount?` | `boolean \| "always" \| ((query: Query) => boolean \| "always")` | `true` | Loads stale data again when a screen opens. `"always"` also loads fresh data again. |
| `refetchOnWindowFocus?` | `boolean \| "always" \| ((query: Query) => boolean \| "always")` | `true` | Loads stale data again when the app returns from the background. `"always"` also loads fresh data again. |
| `refetchOnReconnect?` | `boolean \| "always" \| ((query: Query) => boolean \| "always")` | `true`, or `false` when `networkMode` is `"always"` | Loads stale data again when the device comes back online. `"always"` also loads fresh data again. |
| `networkMode?` | `"online" \| "always" \| "offlineFirst"` | `"online"`, which waits for a connection. With `persister`, `"offlineFirst"` | What to do while the device is offline. |
| `select?` | `(data: TQueryFnData) => TData` | the full data | Picks or changes the part of the data that your component gets. The cache keeps the full data. |
| `placeholderData?` | `TQueryFnData \| ((previousData: TQueryFnData \| undefined, previousQuery: Query \| undefined) => TQueryFnData \| undefined)` | none | Data to show while the first load runs. It is not cached. Pass the full data, not the part that `select` picks. |
| `initialData?` | `TQueryFnData \| (() => TQueryFnData \| undefined)` | none | Data to put in the cache before the first load. Pass the full data, not the part that `select` picks. |
| `initialDataUpdatedAt?` | `number \| (() => number \| undefined)` | the current time | When `initialData` was loaded, in Unix milliseconds. |
| `throwOnError?` | `boolean \| ((error: TError, query: Query) => boolean)` | `false` | Throws a load error to your nearest `ErrorBoundary`. |
| `structuralSharing?` | `boolean \| ((oldData: unknown \| undefined, newData: unknown) => unknown)` | `true` | Keeps the parts of the old data that did not change, so fewer views update. |
| `meta?` | `Record<string, unknown>` | none | Your own values. `queryFn` can read them from its context. |
| `persister?` | `QueryPersister<TQueryFnData, TQueryKey>` | none | Saves and restores this one query. Most apps use `PersistQueryClientProvider` instead. |
| `queryKeyHashFn?` | `(queryKey: TQueryKey) => string` | `hashKey` | Turns the key into a string. |
| `notifyOnChangeProps?` | `NotifyOnChangeProps` | every field | Limits which result fields cause an update. You rarely need it, because a view only updates for the fields it reads. |
| `suspense?` | `boolean` | `false` | Not supported. `true` throws `ERR_NSH_QUERY_NO_SUSPENSE`. |

### `QueryObserverResult`

What `useQuery` returns.

**Signature:** `type QueryObserverResult<TData = unknown, TError = DefaultError> = DefinedQueryObserverResult<TData, TError> | QueryObserverLoadingErrorResult<TData, TError> | QueryObserverLoadingResult<TData, TError> | QueryObserverPendingResult<TData, TError> | QueryObserverPlaceholderResult<TData, TError>`

| Name | Type | Summary |
|---|---|---|
| `data` | `TData \| undefined` | The loaded data, or `undefined` before the first load. |
| `error` | `TError \| null` | The error of the last failed load, or `null`. |
| `status` | `"pending" \| "error" \| "success"` | Whether there is data: `"pending"`, `"error"`, or `"success"`. |
| `fetchStatus` | `"fetching" \| "paused" \| "idle"` | Whether a request is running: `"fetching"`, `"paused"`, or `"idle"`. |
| `isPending` | `boolean` | `true` while there is no data and no error. |
| `isSuccess` | `boolean` | `true` when there is data to show. |
| `isError` | `boolean` | `true` after a load failed and all retries are used. |
| `isFetching` | `boolean` | `true` while a request runs, also in the background. |
| `isLoading` | `boolean` | `true` while the first load runs. |
| `isRefetching` | `boolean` | `true` while a reload runs and there is already data or an error. |
| `isPaused` | `boolean` | `true` while a request waits for a connection. |
| `isStale` | `boolean` | `true` when the data is missing or out of date. It is `false` while the query is disabled. |
| `isPlaceholderData` | `boolean` | `true` while `data` is a placeholder. |
| `isLoadingError` | `boolean` | `true` when the first load failed. |
| `isRefetchError` | `boolean` | `true` when a reload failed and older data is still there. |
| `isFetched` | `boolean` | `true` after the first load ended, with data or with an error. |
| `isFetchedAfterMount` | `boolean` | `true` when a load has ended since this component opened. |
| `isEnabled` | `boolean` | `true` when the query is allowed to load by itself. |
| `isInitialLoading` | `boolean` | The old name of `isLoading`. Deprecated: use `isLoading` instead. |
| `dataUpdatedAt` | `number` | When the data last loaded, in Unix milliseconds. `0` before the first load. |
| `errorUpdatedAt` | `number` | When the last load failed, in Unix milliseconds. `0` when it never failed. |
| `errorUpdateCount` | `number` | How many loads failed. |
| `failureCount` | `number` | How many attempts of the current load failed. It goes back to `0` after a success. |
| `failureReason` | `TError \| null` | The error of the last failed attempt, also while a retry runs. |
| `refetch` | `(options?: RefetchOptions) => Promise<QueryObserverResult<TData, TError>>` | Loads the data again, even when it is fresh. |

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/reference/functions/useQuery).

### `QueryFunctionContext`

What your `queryFn` receives.

**Signature:** `type QueryFunctionContext<TQueryKey extends QueryKey = QueryKey, TPageParam = never>`

| Name | Type | Summary |
|---|---|---|
| `queryKey` | `TQueryKey` | The key being loaded. |
| `signal` | `AbortSignal` | Tells you when the request was cancelled. Pass it to `fetch`. |
| `meta` | `Record<string, unknown> \| undefined` | The `meta` value from your options. |
| `client` | `QueryClient` | The client that runs this load. |
| `pageParam` | `TPageParam` | Which page to load. Only infinite queries set it. |
| `direction` | `"forward" \| "backward"` | `"forward"` or `"backward"`. Only infinite queries set it. Deprecated: add the direction to `pageParam` instead. |

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/guides/query-functions).

### `useQueries`

Runs a list of queries at the same time and returns their results in the same order.

`createQueries` is the same function under the name the guides use: `const createQueries = useQueries`.

**Signature:** `function useQueries<T extends AnyOptions[], TCombinedResult = QueriesResults<T>>(options: Accessor<UseQueriesOptions<T, TCombinedResult>> | UseQueriesOptions<T, TCombinedResult>, queryClient?: QueryClient | Accessor<QueryClient | undefined>): TCombinedResult`

**Throws:**

- `NshQueryError` with code `ERR_NSH_QUERY_NO_CLIENT` when you pass no client and there is no `QueryClientProvider` above.
- `NshQueryError` with code `ERR_NSH_QUERY_NO_SUSPENSE` when a query has `suspense: true`.
- `NshQueryError` with code `ERR_NSH_QUERY_COMBINE_VALUE` when `combine` returns `null` or a single value, such as a number.
- The error of a failed query that has `throwOnError` set. Your nearest `ErrorBoundary` receives it.

**Example**

<!-- sample: examples/tsx-app/tests/api_examples.tsx#use-queries -->
```tsx
export function TwoTodos() {
  const todos = useQueries(() => ({
    queries: [1, 2].map((id) => ({ queryKey: ["todo", id], queryFn: () => fetchTodo(id) })),
  }));
  return <Text>{todos.some((todo) => todo.isPending) ? "Loading..." : "Ready"}</Text>;
}
```

### `UseQueriesOptions`

Options for `useQueries`.

**Signature:** `interface UseQueriesOptions<T extends readonly unknown[], TCombinedResult = QueriesResults<T>>`

| Name | Type | Summary |
|---|---|---|
| `queries` | `readonly [...T]` | The queries to run. Each one takes the same options as `useQuery`. |
| `combine?` | `(results: QueriesResults<T>) => TCombinedResult` | Turns all results into one object or array, such as a total. Without it, you get the list of results. |

### `queryOptions`

Returns the query options you pass in and keeps their types. Use it to share one key and `queryFn` between hooks and client methods.

**Signatures:**

- `function queryOptions<TQueryFnData = unknown, TError = DefaultError, TData = TQueryFnData, TQueryKey extends QueryKey = QueryKey>(options: DefinedInitialDataOptions<TQueryFnData, TError, TData, TQueryKey>): DefinedInitialDataOptions<TQueryFnData, TError, TData, TQueryKey> & QueryKeyWithDataTag<TQueryKey, TQueryFnData, TError>`
- `function queryOptions<TQueryFnData = unknown, TError = DefaultError, TData = TQueryFnData, TQueryKey extends QueryKey = QueryKey>(options: UndefinedInitialDataOptions<TQueryFnData, TError, TData, TQueryKey>): UndefinedInitialDataOptions<TQueryFnData, TError, TData, TQueryKey> & QueryKeyWithDataTag<TQueryKey, TQueryFnData, TError>`

**Example**

<!-- sample: examples/tsx-app/tests/api_examples.tsx#query-options -->
```tsx
export const todosOptions = queryOptions<Todo[]>({
  queryKey: ["todos"],
  queryFn: fetchTodos,
  staleTime: 60_000,
});
```

### `skipToken`

Pass it as `queryFn` to turn a query off while a value is missing.

**Signature:** `const skipToken: unique symbol`

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/guides/disabling-queries).

### `keepPreviousData`

Pass it as `placeholderData` to show the data of the last key while a new key loads.

**Signature:** `function keepPreviousData<T>(previousData: T | undefined): T | undefined`

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/guides/paginated-queries).

Other types in this section:

| Type | Signature | Summary |
|---|---|---|
| `QueryKey` | `type QueryKey = ReadonlyArray<unknown>` | The type of a query key: an array of values. [Read more](https://tanstack.com/query/latest/docs/framework/react/guides/query-keys). |
| `QueryFunction` | `type QueryFunction<T = unknown, TQueryKey extends QueryKey = QueryKey, TPageParam = never> = (context: QueryFunctionContext<TQueryKey, TPageParam>) => T \| Promise<T>` | The type of `queryFn`. [Read more](https://tanstack.com/query/latest/docs/framework/react/guides/query-functions). |
| `StaleTime` | `type StaleTime = number \| "static"` | The type of `staleTime`: milliseconds, or `"static"` for data that never gets old. [Read more](https://tanstack.com/query/latest/docs/framework/react/reference/functions/useQuery). |
| `NetworkMode` | `type NetworkMode = "online" \| "always" \| "offlineFirst"` | What to do offline. `"online"` waits, `"always"` ignores the connection, and `"offlineFirst"` tries once and then waits. [Read more](https://tanstack.com/query/latest/docs/framework/react/guides/network-mode). |
| `QueryStatus` | `type QueryStatus = "pending" \| "error" \| "success"` | The type of `status` on a query. [Read more](https://tanstack.com/query/latest/docs/framework/react/reference/functions/useQuery). |
| `FetchStatus` | `type FetchStatus = "fetching" \| "paused" \| "idle"` | The type of `fetchStatus` on a query. [Read more](https://tanstack.com/query/latest/docs/framework/react/reference/functions/useQuery). |
| `QueriesResults` | `type QueriesResults<T extends readonly unknown[]> = { [K in keyof T]: QueryResultFor<T[K]> }` | The list of result types for all queries in `useQueries`, in the same order. |
| `DefinedInitialDataOptions` | `type DefinedInitialDataOptions<TQueryFnData = unknown, TError = DefaultError, TData = TQueryFnData, TQueryKey extends QueryKey = QueryKey> = UseQueryOptions<TQueryFnData, TError, TData, TQueryKey> & { initialData: NonUndefinedGuard<TQueryFnData> \| (() => NonUndefinedGuard<TQueryFnData>) }` | Query options with `initialData` set, so `data` is never `undefined`. |
| `UndefinedInitialDataOptions` | `type UndefinedInitialDataOptions<TQueryFnData = unknown, TError = DefaultError, TData = TQueryFnData, TQueryKey extends QueryKey = QueryKey> = UseQueryOptions<TQueryFnData, TError, TData, TQueryKey> & { initialData?: undefined \| InitialDataFunction<NonUndefinedGuard<TQueryFnData>> \| NonUndefinedGuard<TQueryFnData> }` | Query options where `initialData` may be missing, so `data` can be `undefined`. |

## Load lists page by page

### `useInfiniteQuery`

Loads a list page by page and keeps all loaded pages under one key.

`createInfiniteQuery` is the same function under the name the guides use: `const createInfiniteQuery = useInfiniteQuery`.

**Signature:** `function useInfiniteQuery<TQueryFnData = unknown, TError = DefaultError, TData = InfiniteData<TQueryFnData>, TQueryKey extends QueryKey = QueryKey, TPageParam = unknown>(options: Accessor<UseInfiniteQueryOptions<TQueryFnData, TError, TData, TQueryKey, TPageParam>> | UseInfiniteQueryOptions<TQueryFnData, TError, TData, TQueryKey, TPageParam>, queryClient?: QueryClient | Accessor<QueryClient | undefined>): InfiniteQueryObserverResult<TData, TError>`

**Throws:**

- `NshQueryError` with code `ERR_NSH_QUERY_NO_CLIENT` when you pass no client and there is no `QueryClientProvider` above.
- `NshQueryError` with code `ERR_NSH_QUERY_NO_SUSPENSE` when `suspense` is `true`.
- The error from `queryFn`, when `throwOnError` is `true` or returns `true`. Your nearest `ErrorBoundary` receives it.

**Example**

<!-- sample: examples/tsx-app/tests/api_examples.tsx#use-infinite-query -->
```tsx
export function Feed() {
  const feed = useInfiniteQuery<TodoPage, Error, InfiniteData<TodoPage, number>, readonly string[], number>({
    queryKey: ["feed"],
    queryFn: ({ pageParam }) => fetchPage(pageParam),
    initialPageParam: 1,
    getNextPageParam: (lastPage) => lastPage.next,
  });
  return (
    <Text
      role="button"
      onPress={() => {
        if (feed.hasNextPage && !feed.isFetchingNextPage) void feed.fetchNextPage();
      }}
    >
      {feed.hasNextPage ? "Load more" : "End"}
    </Text>
  );
}
```

### `UseInfiniteQueryOptions`

Options for `useInfiniteQuery` and `infiniteQueryOptions`.

**Signature:** `type UseInfiniteQueryOptions<TQueryFnData = unknown, TError = DefaultError, TData = InfiniteData<TQueryFnData>, TQueryKey extends QueryKey = QueryKey, TPageParam = unknown> = InfiniteQueryObserverOptions<TQueryFnData, TError, TData, TQueryKey, TPageParam>`

It also takes every other option of [`UseQueryOptions`](#usequeryoptions), with the same defaults. Here `TQueryFnData` is one page, and `InfiniteData` holds all loaded pages.

| Name | Type | Default | Summary |
|---|---|---|---|
| `queryFn` | `QueryFunction<TQueryFnData, TQueryKey, TPageParam> \| typeof skipToken` | required, unless your default options set it | Your function that loads one page. Read which page from `pageParam` in its argument. |
| `initialPageParam` | `TPageParam` | required | The value that your function gets as `pageParam` for the first page. |
| `getNextPageParam` | `(lastPage: TQueryFnData, allPages: Array<TQueryFnData>, lastPageParam: TPageParam, allPageParams: Array<TPageParam>) => TPageParam \| undefined \| null` | required | Returns the `pageParam` of the next page. Return `undefined` or `null` when there are no more pages. |
| `getPreviousPageParam?` | `(firstPage: TQueryFnData, allPages: Array<TQueryFnData>, firstPageParam: TPageParam, allPageParams: Array<TPageParam>) => TPageParam \| undefined \| null` | none, so there is no previous page | Returns the `pageParam` of the page before the first one. You need it only for lists that also load backwards. |
| `maxPages?` | `number` | no limit | Keeps at most this many pages. Loading one more drops a page from the other end. |
| `select?` | `(data: InfiniteData<TQueryFnData, TPageParam>) => TData` | all loaded pages | Picks or changes the part of the data that your component gets. It receives all loaded pages. |
| `placeholderData?` | `InfiniteData<TQueryFnData, TPageParam> \| ((previousData: InfiniteData<TQueryFnData, TPageParam> \| undefined, previousQuery: Query \| undefined) => InfiniteData<TQueryFnData, TPageParam> \| undefined)` | none | Pages to show while the first load runs. They are not cached. Pass all pages, not the part that `select` picks. |
| `initialData?` | `InfiniteData<TQueryFnData, TPageParam> \| (() => InfiniteData<TQueryFnData, TPageParam> \| undefined)` | none | Pages to put in the cache before the first load. Pass all pages, not the part that `select` picks. |

### `InfiniteQueryObserverResult`

What `useInfiniteQuery` returns. It also has every field of `QueryObserverResult`.

**Signature:** `type InfiniteQueryObserverResult<TData = unknown, TError = DefaultError> = DefinedInfiniteQueryObserverResult<TData, TError> | InfiniteQueryObserverLoadingErrorResult<TData, TError> | InfiniteQueryObserverLoadingResult<TData, TError> | InfiniteQueryObserverPendingResult<TData, TError> | InfiniteQueryObserverPlaceholderResult<TData, TError>`

| Name | Type | Summary |
|---|---|---|
| `fetchNextPage` | `(options?: FetchNextPageOptions) => Promise<InfiniteQueryObserverResult<TData, TError>>` | Loads the next page. A call while a page is loading cancels that request and starts again. |
| `fetchPreviousPage` | `(options?: FetchPreviousPageOptions) => Promise<InfiniteQueryObserverResult<TData, TError>>` | Loads the previous page. A call while a page is loading cancels that request and starts again. |
| `hasNextPage` | `boolean` | `true` when there is a next page. |
| `hasPreviousPage` | `boolean` | `true` when there is a previous page. |
| `isFetchingNextPage` | `boolean` | `true` while the next page loads. |
| `isFetchingPreviousPage` | `boolean` | `true` while the previous page loads. |
| `isFetchNextPageError` | `boolean` | `true` when the next page failed to load. |
| `isFetchPreviousPageError` | `boolean` | `true` when the previous page failed to load. |

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/reference/functions/useInfiniteQuery).

### `InfiniteData`

The type of `data` in an infinite query.

**Signature:** `interface InfiniteData<TData, TPageParam = unknown>`

| Name | Type | Summary |
|---|---|---|
| `pages` | `Array<TData>` | Every loaded page, in order. |
| `pageParams` | `Array<TPageParam>` | The `pageParam` that loaded each page. |

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/reference/functions/useInfiniteQuery).

### `infiniteQueryOptions`

Returns the infinite query options you pass in and keeps their types.

**Signature:** `function infiniteQueryOptions<TQueryFnData, TError = DefaultError, TData = InfiniteData<TQueryFnData>, TQueryKey extends QueryKey = QueryKey, TPageParam = unknown>(options: UseInfiniteQueryOptions<TQueryFnData, TError, TData, TQueryKey, TPageParam> & { initialData?: undefined | NonUndefinedGuard<InfiniteData<TQueryFnData, TPageParam>> | InitialDataFunction<NonUndefinedGuard<InfiniteData<TQueryFnData, TPageParam>>> }): UseInfiniteQueryOptions<TQueryFnData, TError, TData, TQueryKey, TPageParam> & QueryKeyWithDataTag<TQueryKey, InfiniteData<TQueryFnData>, TError>`

## Change data

### `useMutation`

Sends a change to your server, such as a save or a delete, and tracks its state.

`mutate` returns nothing and never throws. `mutateAsync` returns a promise that rejects with the error from `mutationFn`.

`createMutation` is the same function under the name the guides use: `const createMutation = useMutation`.

**Signature:** `function useMutation<TData = unknown, TError = DefaultError, TVariables = void, TOnMutateResult = unknown>(options: Accessor<UseMutationOptions<TData, TError, TVariables, TOnMutateResult>> | UseMutationOptions<TData, TError, TVariables, TOnMutateResult>, queryClient?: QueryClient | Accessor<QueryClient | undefined>): UseMutationResult<TData, TError, TVariables, TOnMutateResult>`

**Throws:**

- `NshQueryError` with code `ERR_NSH_QUERY_NO_CLIENT` when you pass no client and there is no `QueryClientProvider` above.
- The error from `mutationFn`, when `throwOnError` is `true` or returns `true`. Your nearest `ErrorBoundary` receives it.

**Example**

<!-- sample: examples/tsx-app/tests/api_examples.tsx#use-mutation -->
```tsx
export function AddTodo() {
  const client = useQueryClient();
  const add = useMutation<Todo, Error, string>({
    mutationFn: (title) => saveTodo(title),
    onSuccess: () => client.invalidateQueries({ queryKey: ["todos"] }),
  });
  return (
    <Text role="button" onPress={() => add.mutate("Buy milk")}>
      {add.isPending ? "Saving..." : "Add"}
    </Text>
  );
}
```

### `UseMutationOptions`

Options for `useMutation` and `mutationOptions`.

**Signature:** `type UseMutationOptions<TData = unknown, TError = DefaultError, TVariables = void, TOnMutateResult = unknown> = MutationObserverOptions<TData, TError, TVariables, TOnMutateResult>`

| Name | Type | Default | Summary |
|---|---|---|---|
| `mutationFn` | `(variables: TVariables, context: MutationFunctionContext) => Promise<TData>` | required, unless your default options set it | Your function that sends the change. It must return data or throw an error. |
| `onMutate?` | `(variables: TVariables, context: MutationFunctionContext) => Promise<TOnMutateResult> \| TOnMutateResult` | none | Runs before `mutationFn`. What it returns goes to the callbacks below as `onMutateResult`. |
| `onSuccess?` | `(data: TData, variables: TVariables, onMutateResult: TOnMutateResult, context: MutationFunctionContext) => Promise<unknown> \| unknown` | none | Runs after a success. The mutation stays pending until its promise ends. |
| `onError?` | `(error: TError, variables: TVariables, onMutateResult: TOnMutateResult \| undefined, context: MutationFunctionContext) => Promise<unknown> \| unknown` | none | Runs after a failure, once all retries are used. |
| `onSettled?` | `(data: TData \| undefined, error: TError \| null, variables: TVariables, onMutateResult: TOnMutateResult \| undefined, context: MutationFunctionContext) => Promise<unknown> \| unknown` | none | Runs after a success or a failure. |
| `retry?` | `boolean \| number \| ((failureCount: number, error: TError) => boolean)` | `0` | How often a failed call is tried again. `true` means without end. |
| `retryDelay?` | `number \| ((failureCount: number, error: TError) => number)` | 1 second, then doubled each time, up to 30 seconds | How long to wait before each retry, in milliseconds. |
| `networkMode?` | `"online" \| "always" \| "offlineFirst"` | `"online"`, which waits for a connection | What to do while the device is offline. |
| `gcTime?` | `number` | `300000` (5 minutes) | How long a finished mutation stays in memory after its screen closes, in milliseconds. |
| `mutationKey?` | `ReadonlyArray<unknown>` | none | A name, so filters and `setMutationDefaults` can find the mutation. |
| `scope?` | `{ id: string }` | none, so they run at the same time | Mutations with the same `scope.id` run one after the other. |
| `throwOnError?` | `boolean \| ((error: TError) => boolean)` | `false` | Throws the error to your nearest `ErrorBoundary`. |
| `meta?` | `Record<string, unknown>` | none | Your own values. `mutationFn` can read them from its context. |

### `UseMutationResult`

What `useMutation` returns.

**Signature:** `type UseMutationResult<TData = unknown, TError = DefaultError, TVariables = void, TOnMutateResult = unknown> = DistributiveOmit<MutationObserverResult<TData, TError, TVariables, TOnMutateResult>, "mutate"> & { mutate: UseMutateFunction<TData, TError, TVariables, TOnMutateResult>; mutateAsync: MutateFunction<TData, TError, TVariables, TOnMutateResult> }`

| Name | Type | Summary |
|---|---|---|
| `mutate` | `UseMutateFunction<TData, TError, TVariables, TOnMutateResult>` | Starts the mutation and returns nothing. Pass callbacks for this one call as the second argument. |
| `mutateAsync` | `MutateFunction<TData, TError, TVariables, TOnMutateResult>` | Starts the mutation and returns a promise with its result. The promise rejects with your error. |
| `data` | `TData \| undefined` | The result of the last call, or `undefined`. |
| `error` | `TError \| null` | The error of the last call, or `null`. |
| `variables` | `TVariables \| undefined` | The input of the last call. |
| `status` | `"idle" \| "pending" \| "success" \| "error"` | `"idle"`, `"pending"`, `"success"`, or `"error"`. |
| `isIdle` | `boolean` | `true` before the first call and after `reset`. |
| `isPending` | `boolean` | `true` while the call runs or waits. |
| `isSuccess` | `boolean` | `true` when the last call succeeded. |
| `isError` | `boolean` | `true` when the last call failed. |
| `isPaused` | `boolean` | `true` while it waits for a connection or for another mutation in its scope. |
| `submittedAt` | `number` | When the last call started, in Unix milliseconds. |
| `failureCount` | `number` | How many attempts of the last call failed. |
| `failureReason` | `TError \| null` | The error of the last failed attempt, also while a retry runs. |
| `context` | `TOnMutateResult \| undefined` | The value that `onMutate` returned. |
| `reset` | `() => void` | Clears the result and goes back to `"idle"`. |

### `MutateOptions`

Callbacks for one call, as the second argument of `mutate`. They run only if this is still the latest call and the screen is still open.

**Signature:** `interface MutateOptions<TData = unknown, TError = DefaultError, TVariables = void, TOnMutateResult = unknown>`

| Name | Type | Default | Summary |
|---|---|---|---|
| `onSuccess?` | `(data: TData, variables: TVariables, onMutateResult: TOnMutateResult \| undefined, context: MutationFunctionContext) => void` | none | Runs after this call succeeds. |
| `onError?` | `(error: TError, variables: TVariables, onMutateResult: TOnMutateResult \| undefined, context: MutationFunctionContext) => void` | none | Runs after this call fails. |
| `onSettled?` | `(data: TData \| undefined, error: TError \| null, variables: TVariables, onMutateResult: TOnMutateResult \| undefined, context: MutationFunctionContext) => void` | none | Runs after this call succeeds or fails. |

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/reference/functions/useMutation).

### `MutationFunctionContext`

The second argument of `mutationFn`, and the last one of every mutation callback.

**Signature:** `type MutationFunctionContext`

| Name | Type | Summary |
|---|---|---|
| `client` | `QueryClient` | The client that runs the mutation. |
| `meta` | `Record<string, unknown> \| undefined` | The `meta` value from your options. |
| `mutationKey?` | `ReadonlyArray<unknown>` | The key from your options. |

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/reference/functions/useMutation).

### `mutationOptions`

Returns the mutation options you pass in and keeps their types.

**Signature:** `function mutationOptions<TData = unknown, TError = DefaultError, TVariables = void, TOnMutateResult = unknown>(options: UseMutationOptions<TData, TError, TVariables, TOnMutateResult>): UseMutationOptions<TData, TError, TVariables, TOnMutateResult>`

Other types in this section:

| Type | Signature | Summary |
|---|---|---|
| `MutationStatus` | `type MutationStatus = "idle" \| "pending" \| "success" \| "error"` | The type of `status` on a mutation. [Read more](https://tanstack.com/query/latest/docs/framework/react/reference/functions/useMutation). |
| `UseMutateFunction` | `type UseMutateFunction<TData = unknown, TError = DefaultError, TVariables = void, TOnMutateResult = unknown> = (...args: MutateFunctionRest<TData, TError, TVariables, TOnMutateResult>) => void` | The type of `mutate`. It starts the mutation and returns nothing. |

## Set up the client

### `QueryClientProvider`

Gives one `QueryClient` to every hook below it. It also refetches stale queries when the app returns from the background.

**Signature:** `function QueryClientProvider(props: QueryClientProviderProps): JSX.Element`

**Example**

<!-- sample: examples/tsx-app/tests/api_examples.tsx#query-client-provider -->
```tsx
const client = new QueryClient({ defaultOptions: { queries: { staleTime: 30_000 } } });

export function App() {
  return (
    <QueryClientProvider client={client}>
      <Todos />
    </QueryClientProvider>
  );
}
```

### `QueryClientProviderProps`

Props for `QueryClientProvider`.

**Signature:** `interface QueryClientProviderProps`

| Name | Type | Summary |
|---|---|---|
| `client` | `QueryClient` | The client that every hook below uses. |
| `children?` | `JSX.Element` | Your app. |

### `useQueryClient`

Returns the `QueryClient` you pass in, or the one from the nearest `QueryClientProvider`.

**Signature:** `function useQueryClient(queryClient?: QueryClient | Accessor<QueryClient | undefined>): QueryClient`

**Throws:** `NshQueryError` with code `ERR_NSH_QUERY_NO_CLIENT` when you pass no client and there is no `QueryClientProvider` above.

### `QueryClientConfig`

What you pass to `new QueryClient()`. Every field is optional.

**Signature:** `interface QueryClientConfig`

| Name | Type | Default | Summary |
|---|---|---|---|
| `defaultOptions?` | `DefaultOptions` | none | Default options for all queries and mutations. |
| `queryCache?` | `QueryCache` | a new `QueryCache` | Your own `QueryCache`, for app-wide callbacks. |
| `mutationCache?` | `MutationCache` | a new `MutationCache` | Your own `MutationCache`, for app-wide callbacks. |

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/reference/classes/QueryClient).

### `DefaultOptions`

The type of `defaultOptions`.

**Signature:** `interface DefaultOptions<TError = DefaultError>`

| Name | Type | Default | Summary |
|---|---|---|---|
| `queries?` | `OmitKeyof<QueryObserverOptions<unknown, TError>, "suspense" \| "queryKey">` | none | Defaults for every query. |
| `mutations?` | `MutationObserverOptions<unknown, TError, unknown, unknown>` | none | Defaults for every mutation. |
| `dehydrate?` | `DehydrateOptions` | none | Defaults for `dehydrate`. |
| `hydrate?` | `HydrateOptions["defaultOptions"]` | none | Defaults for `hydrate`. |

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/reference/classes/QueryClient).

## Read and change the cache

### `QueryClient`

Holds the cache. Create one for your app and use it to read and change cached data.

**Signatures:**

- `class QueryClient`
- `new QueryClient(config?: QueryClientConfig)`

**Example**

<!-- sample: examples/tsx-app/tests/api_examples.tsx#query-client -->
```tsx
export async function renameTodo(client: QueryClient, id: number, title: string): Promise<void> {
  client.setQueryData<Todo[]>(["todos"], (todos) =>
    todos?.map((todo) => (todo.id === id ? { ...todo, title } : todo)),
  );
  await client.invalidateQueries({ queryKey: ["todos"] });
}
```

**Read and write data**

| Method | Signature | Summary |
|---|---|---|
| `getQueryData` | `getQueryData<TQueryFnData = unknown, TTaggedQueryKey extends QueryKey = QueryKey, TInferredQueryFnData = InferDataFromTag<TQueryFnData, TTaggedQueryKey>>(queryKey: TTaggedQueryKey): TInferredQueryFnData \| undefined` | Returns the cached data of one query, or `undefined`. It never loads. |
| `setQueryData` | `setQueryData<TQueryFnData = unknown, TTaggedQueryKey extends QueryKey = QueryKey, TInferredQueryFnData = InferDataFromTag<TQueryFnData, TTaggedQueryKey>>(queryKey: TTaggedQueryKey, updater: Updater<InferDataFromTag<NoInfer<TQueryFnData>, TTaggedQueryKey> \| undefined, NoInfer<TInferredQueryFnData> \| undefined>, options?: SetDataOptions): NoInfer<TInferredQueryFnData> \| undefined` | Writes the data of one query. Pass a value, or a function that gets the old data. Return `undefined` to change nothing. |
| `getQueriesData` | `getQueriesData<TQueryFnData = unknown, TQueryFilters extends QueryFilters<any> = QueryFilters>(filters: TQueryFilters): Array<[QueryKey, TQueryFnData \| undefined]>` | Returns the key and data of every matching query. |
| `setQueriesData` | `setQueriesData<TQueryFnData, TQueryFilters extends QueryFilters<any> = QueryFilters>(filters: TQueryFilters, updater: Updater<NoInfer<TQueryFnData> \| undefined, NoInfer<TQueryFnData> \| undefined>, options?: SetDataOptions): Array<[QueryKey, TQueryFnData \| undefined]>` | Changes the data of every matching query that is already cached. |
| `getQueryState` | `getQueryState<TQueryFnData = unknown, TError = DefaultError, TTaggedQueryKey extends QueryKey = QueryKey, TInferredQueryFnData = InferDataFromTag<TQueryFnData, TTaggedQueryKey>, TInferredError = InferErrorFromTag<TError, TTaggedQueryKey>>(queryKey: TTaggedQueryKey): QueryState<TInferredQueryFnData, TInferredError> \| undefined` | Returns the state of one query, such as `dataUpdatedAt`, or `undefined`. |

**Reload and remove data**

| Method | Signature | Summary |
|---|---|---|
| `invalidateQueries` | `invalidateQueries<TTaggedQueryKey extends QueryKey = QueryKey>(filters?: InvalidateQueryFilters<TTaggedQueryKey>, options?: InvalidateOptions): Promise<void>` | Marks matching queries as out of date. Queries on screen load again. |
| `refetchQueries` | `refetchQueries<TTaggedQueryKey extends QueryKey = QueryKey>(filters?: RefetchQueryFilters<TTaggedQueryKey>, options?: RefetchOptions): Promise<void>` | Loads matching queries again, even when their data is fresh. It skips disabled queries and queries with `staleTime: "static"`. |
| `cancelQueries` | `cancelQueries<TTaggedQueryKey extends QueryKey = QueryKey>(filters?: QueryFilters<TTaggedQueryKey>, cancelOptions?: CancelOptions): Promise<void>` | Cancels running loads. Call it before you write data that a running load could replace. |
| `resetQueries` | `resetQueries<TTaggedQueryKey extends QueryKey = QueryKey>(filters?: QueryFilters<TTaggedQueryKey>, options?: ResetOptions): Promise<void>` | Puts matching queries back to their first state. Queries on screen load again. |
| `removeQueries` | `removeQueries<TTaggedQueryKey extends QueryKey = QueryKey>(filters?: QueryFilters<TTaggedQueryKey>): void` | Removes matching queries from the cache. |
| `clear` | `clear(): void` | Empties the cache: all queries and all mutations. |

**Load data outside a component**

| Method | Signature | Summary |
|---|---|---|
| `query` | `query<TQueryFnData, TError = DefaultError, TData = TQueryFnData, TQueryData = TQueryFnData, TQueryKey extends QueryKey = QueryKey, TPageParam = never>(options: QueryExecuteOptions<TQueryFnData, TError, TData, TQueryData, TQueryKey, TPageParam>): Promise<TData>` | Returns cached data, or loads it when it is missing or stale. It rejects with your error and does not retry by default. From `UseQueryOptions`, it takes `queryKey`, `queryFn`, `staleTime`, `gcTime`, `retry`, `retryDelay`, `networkMode`, `select`, `initialData`, `initialDataUpdatedAt`, `structuralSharing`, `meta`, `persister`, and `queryKeyHashFn`. |
| `infiniteQuery` | `infiniteQuery<TQueryFnData, TError = DefaultError, TData = InfiniteData<TQueryFnData>, TQueryKey extends QueryKey = QueryKey, TPageParam = unknown>(options: InfiniteQueryExecuteOptions<TQueryFnData, TError, TData, TQueryKey, TPageParam>): Promise<Array<TData> extends Array<InfiniteData<TQueryFnData>> ? InfiniteData<TQueryFnData, TPageParam>: TData>` | The same as `query`, for an infinite query. It also needs `initialPageParam`. To load several pages at once, set `pages` and `getNextPageParam`. |
| `fetchQuery` | `fetchQuery<TQueryFnData, TError = DefaultError, TData = TQueryFnData, TQueryKey extends QueryKey = QueryKey, TPageParam = never>(options: FetchQueryOptions<TQueryFnData, TError, TData, TQueryKey, TPageParam>): Promise<TData>` | The older name of `query`. TanStack marks it as deprecated. |
| `prefetchQuery` | `prefetchQuery<TQueryFnData = unknown, TError = DefaultError, TData = TQueryFnData, TQueryKey extends QueryKey = QueryKey>(options: FetchQueryOptions<TQueryFnData, TError, TData, TQueryKey>): Promise<void>` | Loads data into the cache and ignores errors. It does not retry by default. Deprecated: call `query` instead. |
| `ensureQueryData` | `ensureQueryData<TQueryFnData, TError = DefaultError, TData = TQueryFnData, TQueryKey extends QueryKey = QueryKey>(options: EnsureQueryDataOptions<TQueryFnData, TError, TData, TQueryKey>): Promise<TData>` | Returns cached data even when it is stale. It does not retry by default. Deprecated: call `query` with `staleTime: "static"` instead. |
| `fetchInfiniteQuery` | `fetchInfiniteQuery<TQueryFnData, TError = DefaultError, TData = TQueryFnData, TQueryKey extends QueryKey = QueryKey, TPageParam = unknown>(options: FetchInfiniteQueryOptions<TQueryFnData, TError, TData, TQueryKey, TPageParam>): Promise<InfiniteData<TData, TPageParam>>` | The older name of `infiniteQuery`. TanStack marks it as deprecated. |
| `prefetchInfiniteQuery` | `prefetchInfiniteQuery<TQueryFnData, TError = DefaultError, TData = TQueryFnData, TQueryKey extends QueryKey = QueryKey, TPageParam = unknown>(options: FetchInfiniteQueryOptions<TQueryFnData, TError, TData, TQueryKey, TPageParam>): Promise<void>` | Loads pages into the cache and ignores errors. It does not retry by default. Deprecated: call `infiniteQuery` instead. |
| `ensureInfiniteQueryData` | `ensureInfiniteQueryData<TQueryFnData, TError = DefaultError, TData = TQueryFnData, TQueryKey extends QueryKey = QueryKey, TPageParam = unknown>(options: EnsureInfiniteQueryDataOptions<TQueryFnData, TError, TData, TQueryKey, TPageParam>): Promise<InfiniteData<TData, TPageParam>>` | Returns cached pages even when they are stale. It does not retry by default. Deprecated: call `infiniteQuery` with `staleTime: "static"` instead. |

**Set defaults**

| Method | Signature | Summary |
|---|---|---|
| `setDefaultOptions` | `setDefaultOptions(options: DefaultOptions): void` | Sets the options that every query and mutation starts from. |
| `getDefaultOptions` | `getDefaultOptions(): DefaultOptions` | Returns those options. |
| `setQueryDefaults` | `setQueryDefaults<TQueryFnData = unknown, TError = DefaultError, TData = TQueryFnData, TQueryData = TQueryFnData>(queryKey: QueryKey, options: Partial<OmitKeyof<QueryObserverOptions<TQueryFnData, TError, TData, TQueryData>, "queryKey">>): void` | Sets default options for every query whose key starts with `queryKey`. |
| `getQueryDefaults` | `getQueryDefaults(queryKey: QueryKey): OmitKeyof<QueryObserverOptions<any, any, any, any, any>, "queryKey">` | Returns the defaults that apply to a key. |
| `setMutationDefaults` | `setMutationDefaults<TData = unknown, TError = DefaultError, TVariables = void, TOnMutateResult = unknown>(mutationKey: MutationKey, options: OmitKeyof<MutationObserverOptions<TData, TError, TVariables, TOnMutateResult>, "mutationKey">): void` | Sets default options for every mutation whose key starts with `mutationKey`. |
| `getMutationDefaults` | `getMutationDefaults(mutationKey: MutationKey): OmitKeyof<MutationObserverOptions<any, any, any, any>, "mutationKey">` | Returns the defaults that apply to a key. |

**Other**

| Method | Signature | Summary |
|---|---|---|
| `isFetching` | `isFetching(filters?: Omit<QueryFilters, "fetchStatus">): number` | Returns the number of matching queries loading right now. |
| `isMutating` | `isMutating<TMutationFilters extends MutationFilters<any, any> = MutationFilters<any, any>>(filters?: NoInfer<Omit<TMutationFilters, "status">>): number` | Returns the number of matching mutations running right now. |
| `resumePausedMutations` | `resumePausedMutations(): Promise<unknown>` | Continues mutations that were paused offline. It does nothing while the device is still offline. |
| `getQueryCache` | `getQueryCache(): QueryCache` | Returns the `QueryCache`. |
| `getMutationCache` | `getMutationCache(): MutationCache` | Returns the `MutationCache`. |
| `mount` | `mount(): void` | Starts reacting to focus and connection changes. `QueryClientProvider` calls it for you. |
| `unmount` | `unmount(): void` | Stops reacting to them. `QueryClientProvider` calls it for you. |

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/reference/classes/QueryClient).

### `QueryFilters`

Picks queries for methods such as `invalidateQueries`. A query must match every field you set.

**Signature:** `interface QueryFilters<TQueryKey extends QueryKey = QueryKey>`

| Name | Type | Default | Summary |
|---|---|---|---|
| `queryKey?` | `TQueryKey` | any key | Matches keys that start with this key. |
| `exact?` | `boolean` | `false` | Set it to `true` to match only the exact key. |
| `type?` | `"all" \| "active" \| "inactive"` | `"all"` | `"active"` matches queries that a mounted hook uses, unless `enabled` is `false` in every such hook. `"inactive"` matches the others. |
| `stale?` | `boolean` | both | Matches only stale (`true`) or only fresh (`false`) queries. A query that no mounted hook uses is stale only when it has no data, you invalidated it, or its last load failed. |
| `fetchStatus?` | `"fetching" \| "paused" \| "idle"` | any | Matches `"fetching"`, `"paused"`, or `"idle"` queries. |
| `predicate?` | `(query: Query) => boolean` | none | Your own check. Return `true` to match. |

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/guides/filters).

### `InvalidateQueryFilters`

`QueryFilters` with one more field, for `invalidateQueries`.

**Signature:** `interface InvalidateQueryFilters<TQueryKey extends QueryKey = QueryKey> extends QueryFilters<TQueryKey>`

| Name | Type | Default | Summary |
|---|---|---|---|
| `refetchType?` | `"all" \| "active" \| "inactive" \| "none"` | `"active"` | Which matching queries load again. `"none"` only marks them as out of date. |

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/guides/filters).

### `MutationFilters`

Picks mutations by key and status. A mutation must match every field you set.

**Signature:** `interface MutationFilters<TData = unknown, TError = DefaultError, TVariables = unknown, TOnMutateResult = unknown>`

| Name | Type | Default | Summary |
|---|---|---|---|
| `mutationKey?` | `ReadonlyArray<unknown>` | any key | Matches keys that start with this key. |
| `exact?` | `boolean` | `false` | Set it to `true` to match only the exact key. |
| `status?` | `"idle" \| "pending" \| "success" \| "error"` | any | Matches one status. |
| `predicate?` | `(mutation: Mutation<TData, TError, TVariables, TOnMutateResult>) => boolean` | none | Your own check. Return `true` to match. |

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/guides/filters).

### `RefetchOptions`

The options of `refetch`, `refetchQueries`, and `invalidateQueries`.

**Signature:** `interface RefetchOptions extends ResultOptions`

| Name | Type | Default | Summary |
|---|---|---|---|
| `cancelRefetch?` | `boolean` | `true` | Cancels a load that already runs and starts a new one. |
| `throwOnError?` | `boolean` | `false` | Makes the returned promise reject when a load fails. |

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/reference/classes/QueryClient).

### `CancelOptions`

The options of `cancelQueries`.

**Signature:** `interface CancelOptions`

| Name | Type | Default | Summary |
|---|---|---|---|
| `revert?` | `boolean` | `true` | Puts the query back to its state before the load. |
| `silent?` | `boolean` | `false` | Does not report the cancel as an error. |

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/guides/query-cancellation).

### `SetDataOptions`

The options of `setQueryData` and `setQueriesData`.

**Signature:** `interface SetDataOptions`

| Name | Type | Default | Summary |
|---|---|---|---|
| `updatedAt?` | `number` | the current time | When the data was loaded, in Unix milliseconds. |

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/reference/classes/QueryClient).

### `QueryState`

What `getQueryState` returns.

**Signature:** `interface QueryState<TData = unknown, TError = DefaultError>`

| Name | Type | Summary |
|---|---|---|
| `data` | `TData \| undefined` | The cached data. |
| `error` | `TError \| null` | The error of the last failed load, or `null`. |
| `status` | `"pending" \| "error" \| "success"` | Whether there is data. |
| `fetchStatus` | `"fetching" \| "paused" \| "idle"` | Whether a request is running. |
| `dataUpdatedAt` | `number` | When the data last loaded, in Unix milliseconds. |
| `dataUpdateCount` | `number` | How many times data was written. |
| `errorUpdatedAt` | `number` | When it last failed, in Unix milliseconds. |
| `errorUpdateCount` | `number` | How many loads failed. |
| `fetchFailureCount` | `number` | How many attempts of the current load failed. |
| `fetchFailureReason` | `TError \| null` | The error of the last failed attempt. |
| `isInvalidated` | `boolean` | Whether `invalidateQueries` or a failed load marked it as out of date. |

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/reference/classes/QueryClient).

### `QueryCache`

The list of cached queries. Pass callbacks to its constructor to react to every query, for example to show a message on any error.

**Signatures:**

- `class QueryCache extends Subscribable<QueryCacheListener>`
- `new QueryCache(config?: QueryCacheConfig)`

**Example**

<!-- sample: examples/tsx-app/tests/api_examples.tsx#cache-callbacks -->
```tsx
export function createClient(showMessage: (text: string) => void): QueryClient {
  return new QueryClient({
    queryCache: new QueryCache({ onError: (error) => showMessage(error.message) }),
    mutationCache: new MutationCache({ onError: (error) => showMessage(error.message) }),
  });
}
```

| Method | Signature | Summary |
|---|---|---|
| `find` | `find<TQueryFnData = unknown, TError = DefaultError, TData = TQueryFnData>(filters: WithRequired<QueryFilters, "queryKey">): Query<TQueryFnData, TError, TData> \| undefined` | Returns the query with exactly this key. |
| `findAll` | `findAll(filters?: QueryFilters<any>): Array<Query>` | Returns every matching query. |
| `getAll` | `getAll(): Array<Query>` | Returns every cached query. |
| `subscribe` | `subscribe(listener: (event: QueryCacheNotifyEvent) => void): () => void` | Runs your function on each cache change. Call the returned function to stop. |
| `clear` | `clear(): void` | Removes every query. |

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/reference/classes/QueryCache).

### `QueryCacheConfig`

Callbacks for every query. Pass them to `new QueryCache()`.

**Signature:** `interface QueryCacheConfig`

| Name | Type | Default | Summary |
|---|---|---|---|
| `onSuccess?` | `(data: unknown, query: Query) => void` | none | Runs after a query loads. |
| `onError?` | `(error: DefaultError, query: Query) => void` | none | Runs after a query fails, once all retries are used. |
| `onSettled?` | `(data: unknown \| undefined, error: DefaultError \| null, query: Query) => void` | none | Runs after a query loads or fails. `error` is `null` after a success. |

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/reference/classes/QueryCache).

### `MutationCache`

The list of tracked mutations. Pass callbacks to its constructor to react to every mutation.

**Signatures:**

- `class MutationCache extends Subscribable<MutationCacheListener>`
- `new MutationCache(config?: MutationCacheConfig)`

| Method | Signature | Summary |
|---|---|---|
| `find` | `find<TData = unknown, TError = DefaultError, TVariables = any, TOnMutateResult = unknown>(filters: MutationFilters): Mutation<TData, TError, TVariables, TOnMutateResult> \| undefined` | Returns the first mutation with exactly this key. |
| `findAll` | `findAll(filters?: MutationFilters): Array<Mutation>` | Returns every matching mutation. |
| `getAll` | `getAll(): Array<Mutation>` | Returns every tracked mutation. |
| `subscribe` | `subscribe(listener: (event: MutationCacheNotifyEvent) => void): () => void` | Runs your function on each cache change. Call the returned function to stop. |
| `clear` | `clear(): void` | Removes every mutation. |

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/reference/classes/MutationCache).

### `MutationCacheConfig`

Callbacks for every mutation. Pass them to `new MutationCache()`. Each one runs before the same callback of the mutation itself.

**Signature:** `interface MutationCacheConfig`

| Name | Type | Default | Summary |
|---|---|---|---|
| `onMutate?` | `(variables: unknown, mutation: Mutation<unknown, unknown, unknown>, context: MutationFunctionContext) => Promise<unknown> \| unknown` | none | Runs when a mutation starts, before `mutationFn`. |
| `onSuccess?` | `(data: unknown, variables: unknown, onMutateResult: unknown, mutation: Mutation<unknown, unknown, unknown>, context: MutationFunctionContext) => Promise<unknown> \| unknown` | none | Runs after a mutation succeeds. |
| `onError?` | `(error: DefaultError, variables: unknown, onMutateResult: unknown, mutation: Mutation<unknown, unknown, unknown>, context: MutationFunctionContext) => Promise<unknown> \| unknown` | none | Runs after a mutation fails, once all retries are used. |
| `onSettled?` | `(data: unknown \| undefined, error: DefaultError \| null, variables: unknown, onMutateResult: unknown, mutation: Mutation<unknown, unknown, unknown>, context: MutationFunctionContext) => Promise<unknown> \| unknown` | none | Runs after a mutation succeeds or fails. `error` is `null` after a success. |

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/reference/classes/MutationCache).

## Load data early

### `usePrefetchQuery`

Loads a query into the cache before a screen needs it. It returns nothing, never throws the fetch error, and does not retry by default.

**Signature:** `function usePrefetchQuery<TQueryFnData = unknown, TError = DefaultError, TData = TQueryFnData, TQueryKey extends QueryKey = QueryKey>(options: Accessor<UseQueryOptions<TQueryFnData, TError, TData, TQueryKey>> | UseQueryOptions<TQueryFnData, TError, TData, TQueryKey>, queryClient?: QueryClient | Accessor<QueryClient | undefined>): void`

**Throws:** `NshQueryError` with code `ERR_NSH_QUERY_NO_CLIENT` when you pass no client and there is no `QueryClientProvider` above.

### `usePrefetchInfiniteQuery`

Loads the first page of an infinite query into the cache before a screen needs it. It does not retry by default.

**Signature:** `function usePrefetchInfiniteQuery<TQueryFnData = unknown, TError = DefaultError, TData = InfiniteData<TQueryFnData>, TQueryKey extends QueryKey = QueryKey, TPageParam = unknown>(options: Accessor<UseInfiniteQueryOptions<TQueryFnData, TError, TData, TQueryKey, TPageParam>> | UseInfiniteQueryOptions<TQueryFnData, TError, TData, TQueryKey, TPageParam>, queryClient?: QueryClient | Accessor<QueryClient | undefined>): void`

**Throws:** `NshQueryError` with code `ERR_NSH_QUERY_NO_CLIENT` when you pass no client and there is no `QueryClientProvider` above.

## Watch activity

### `useIsFetching`

Returns a function that gives the number of queries loading right now. Use it for an app-wide loading sign.

**Signature:** `function useIsFetching(filters?: QueryFilters | Accessor<QueryFilters>, queryClient?: QueryClient | Accessor<QueryClient | undefined>): Accessor<number>`

**Throws:** `NshQueryError` with code `ERR_NSH_QUERY_NO_CLIENT` when you pass no client and there is no `QueryClientProvider` above.

### `useIsMutating`

Returns a function that gives the number of mutations running right now.

**Signature:** `function useIsMutating(filters?: MutationFilters | Accessor<MutationFilters>, queryClient?: QueryClient | Accessor<QueryClient | undefined>): Accessor<number>`

**Throws:** `NshQueryError` with code `ERR_NSH_QUERY_NO_CLIENT` when you pass no client and there is no `QueryClientProvider` above.

### `useMutationState`

Returns a function that gives the state of every matching mutation. Use it to show a pending change on another screen.

**Signature:** `function useMutationState<TResult = MutationState>(options?: Accessor<MutationStateOptions<TResult>> | MutationStateOptions<TResult>, queryClient?: QueryClient | Accessor<QueryClient | undefined>): Accessor<Array<TResult>>`

**Throws:** `NshQueryError` with code `ERR_NSH_QUERY_NO_CLIENT` when you pass no client and there is no `QueryClientProvider` above.

### `MutationStateOptions`

Options for `useMutationState`.

**Signature:** `interface MutationStateOptions<TResult = MutationState>`

| Name | Type | Summary |
|---|---|---|
| `filters?` | `MutationFilters` | Picks which mutations to read. Without it, you get all of them. |
| `select?` | `(mutation: Mutation<any, any, any, any>) => TResult` | Picks a value from each mutation. Without it, you get the full `MutationState`. |

### `MutationState`

What `useMutationState` returns for each mutation when you pass no `select`.

**Signature:** `interface MutationState<TData = unknown, TError = DefaultError, TVariables = unknown, TOnMutateResult = unknown>`

| Name | Type | Summary |
|---|---|---|
| `data` | `TData \| undefined` | The result of the last call, or `undefined`. |
| `error` | `TError \| null` | The error of the last call, or `null`. |
| `variables` | `TVariables \| undefined` | The input of the last call. |
| `status` | `"idle" \| "pending" \| "success" \| "error"` | `"idle"`, `"pending"`, `"success"`, or `"error"`. |
| `isPaused` | `boolean` | `true` while it waits for a connection or for another mutation in its scope. |
| `submittedAt` | `number` | When the last call started, in Unix milliseconds. |
| `failureCount` | `number` | How many attempts of the last call failed. |
| `failureReason` | `TError \| null` | The error of the last failed attempt, also while a retry runs. |
| `context` | `TOnMutateResult \| undefined` | The value that `onMutate` returned. |

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/reference/functions/useMutation).

### `useQueryDiagnostics`

Returns a function that gives a live list of all queries and mutations. Use it to build a debug screen.

**Signature:** `function useQueryDiagnostics(queryClient?: QueryClient | Accessor<QueryClient | undefined>): Accessor<QueryDiagnostics>`

**Throws:** `NshQueryError` with code `ERR_NSH_QUERY_NO_CLIENT` when you pass no client and there is no `QueryClientProvider` above.

### `QueryDiagnostics`

A list of everything in the cache, for a debug screen.

**Signature:** `interface QueryDiagnostics`

| Name | Type | Summary |
|---|---|---|
| `queries` | `QueryDiagnosticEntry[]` | Every cached query. |
| `mutations` | `MutationDiagnosticEntry[]` | Every tracked mutation. |

### `QueryDiagnosticEntry`

One query in the debug report.

**Signature:** `interface QueryDiagnosticEntry`

| Name | Type | Summary |
|---|---|---|
| `queryHash` | `string` | The key as one string. |
| `queryKey` | `readonly unknown[]` | The key you set. |
| `status` | `string` | `"pending"`, `"error"`, or `"success"`. |
| `fetchStatus` | `string` | `"fetching"`, `"paused"`, or `"idle"`. |
| `observers` | `number` | How many mounted hooks use this query. |
| `stale` | `boolean` | `true` when the data is missing or out of date. Without a mounted hook, only `invalidateQueries` or a failed load makes data out of date. |
| `dataUpdatedAt` | `number` | When the data last changed, in Unix milliseconds. It is `0` before the first load. |
| `failureCount` | `number` | How many attempts of the latest load failed. |

### `MutationDiagnosticEntry`

One mutation in the debug report.

**Signature:** `interface MutationDiagnosticEntry`

| Name | Type | Summary |
|---|---|---|
| `mutationId` | `number` | A number that is different for every mutation. |
| `mutationKey` | `readonly unknown[] \| undefined` | The key you set, or `undefined`. |
| `status` | `string` | `"idle"`, `"pending"`, `"success"`, or `"error"`. |
| `failureCount` | `number` | How many attempts failed. |

## Handle errors

### `errorCodes`

Every value that `code` on a `NshQueryError` can have.

**Signature:** `const errorCodes = { noClient: "ERR_NSH_QUERY_NO_CLIENT", noSuspense: "ERR_NSH_QUERY_NO_SUSPENSE", combineValue: "ERR_NSH_QUERY_COMBINE_VALUE" } as const`

**Example**

<!-- sample: examples/tsx-app/tests/api_examples.tsx#error-codes -->
```tsx
export function explain(error: unknown): string {
  if (error instanceof NshQueryError && error.code === errorCodes.noClient) {
    return "Wrap your app in QueryClientProvider.";
  }
  return String(error);
}
```

| Key | Value | When it happens |
|---|---|---|
| `noClient` | `"ERR_NSH_QUERY_NO_CLIENT"` | A hook found no `QueryClient`. Wrap your app in `QueryClientProvider`. |
| `noSuspense` | `"ERR_NSH_QUERY_NO_SUSPENSE"` | You set `suspense: true` or called a suspense hook. Native Shell has no Suspense, so read `isPending` instead. |
| `combineValue` | `"ERR_NSH_QUERY_COMBINE_VALUE"` | The `combine` function of `useQueries` returned a single value or `null`. Return an object or an array. |

### `NshQueryError`

The error that nsh-query throws when you use it the wrong way. Read `code` to find out which mistake it was.

**Signatures:**

- `class NshQueryError extends Error`
- `new NshQueryError(code: string, message: string)`

| Name | Type | Summary |
|---|---|---|
| `code` | `string` | One of the `errorCodes` values. |

### `QueryErrorResetBoundary`

Lets a "Try again" button restart queries that failed with `throwOnError`. Put it around your `ErrorBoundary`.

**Signature:** `function QueryErrorResetBoundary(props: QueryErrorResetBoundaryProps): JSX.Element`

### `QueryErrorResetBoundaryProps`

Props for `QueryErrorResetBoundary`.

**Signature:** `interface QueryErrorResetBoundaryProps`

| Name | Type | Summary |
|---|---|---|
| `children?` | `JSX.Element` | The error boundary and the queries inside it. |

### `useQueryErrorResetBoundary`

Returns the controls of the nearest `QueryErrorResetBoundary`. Without a boundary above, the controls do nothing.

**Signature:** `function useQueryErrorResetBoundary(): QueryErrorResetValue`

### `QueryErrorResetValue`

The controls that `useQueryErrorResetBoundary` returns.

**Signature:** `interface QueryErrorResetValue`

| Name | Type | Summary |
|---|---|---|
| `isReset` | `(): boolean` | Returns `true` after `reset`, until a query hook below mounts again. |
| `reset` | `(): void` | Lets failed queries below fetch again when they mount. Call it before you reset your error boundary. |
| `clearReset` | `(): void` | Undoes `reset`. The hooks call it for you. |

### `isCancelledError`

Returns `true` when an error is a `CancelledError`. Deprecated: use `instanceof CancelledError` instead.

**Signature:** `function isCancelledError(value: any): value is CancelledError`

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/guides/query-cancellation).

### `CancelledError`

The error of a load that was cancelled.

**Signatures:**

- `class CancelledError extends Error`
- `new CancelledError(options?: CancelOptions)`

| Name | Type | Summary |
|---|---|---|
| `revert?` | `boolean` | Whether the query went back to its earlier state. |
| `silent?` | `boolean` | Whether the cancel was silent. |

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/guides/query-cancellation).

### `useSuspenseQuery`

Not available, because Native Shell has no Suspense. Use `useQuery` and read `isPending`.

**Signature:** `function useSuspenseQuery(): never`

**Throws:** Always `NshQueryError` with code `ERR_NSH_QUERY_NO_SUSPENSE`.

### `useSuspenseInfiniteQuery`

Not available, because Native Shell has no Suspense. Use `useInfiniteQuery` and read `isPending`.

**Signature:** `function useSuspenseInfiniteQuery(): never`

**Throws:** Always `NshQueryError` with code `ERR_NSH_QUERY_NO_SUSPENSE`.

### `useSuspenseQueries`

Not available, because Native Shell has no Suspense. Use `useQueries` and read `isPending`.

**Signature:** `function useSuspenseQueries(): never`

**Throws:** Always `NshQueryError` with code `ERR_NSH_QUERY_NO_SUSPENSE`.

## Keep data after a restart

### `createStoragePersister`

Creates a persister that saves the cache in Native Shell `Storage`. Pass it to `PersistQueryClientProvider`.

**Signature:** `function createStoragePersister(options: StoragePersisterOptions = {}): Persister`

**Example**

<!-- sample: examples/tsx-app/tests/api_examples.tsx#persist -->
```tsx
const persister = createStoragePersister({ key: "app-cache" });

export function PersistedApp(props: { children?: JSX.Element }) {
  return (
    <PersistQueryClientProvider client={client} persistOptions={{ persister, buster: "v1" }}>
      <View>{props.children}</View>
    </PersistQueryClientProvider>
  );
}
```

### `StoragePersisterOptions`

Options for `createStoragePersister`. All of them are optional.

**Signature:** `type StoragePersisterOptions = Omit<Parameters<typeof createAsyncStoragePersister>[0], "storage">`

| Name | Type | Default | Summary |
|---|---|---|---|
| `key?` | `string` | `"nsh-query-client"` | The name of the saved entry in `Storage`. |
| `throttleTime?` | `number` | `1000` | Saves at most once in this many milliseconds. |
| `serialize?` | `(client: PersistedClient) => string \| Promise<string>` | `JSON.stringify` | Turns the cache into text. |
| `deserialize?` | `(cachedString: string) => PersistedClient \| Promise<PersistedClient>` | `JSON.parse` | Turns the text back into a cache. |
| `retry?` | `AsyncPersistRetryer` | none, so a failed save is dropped | Runs when a save fails. Return a smaller client to save again, for example with `removeOldestQuery`. |

### `PersistQueryClientProvider`

Use it instead of `QueryClientProvider` to keep the cache after an app restart. Queries wait until the saved data is back, then every cache change is saved.

**Signature:** `function PersistQueryClientProvider(props: PersistQueryClientProviderProps): JSX.Element`

### `PersistQueryClientProviderProps`

Props for `PersistQueryClientProvider`.

**Signature:** `interface PersistQueryClientProviderProps`

| Name | Type | Summary |
|---|---|---|
| `client` | `QueryClient` | The client to save and restore. |
| `persistOptions` | `Omit<PersistQueryClientOptions, "queryClient">` | Where to save, how long saved data stays valid, and what to save. |
| `onSuccess?` | `() => unknown` | Runs after the restore ends without an error, also when there was nothing to restore. |
| `onError?` | `(error: unknown) => unknown` | Runs with the error when the restore fails. The app continues without the saved data. |
| `children?` | `JSX.Element` | Your app. |

### `PersistQueryClientOptions`

The type of `persistOptions`. `PersistQueryClientProvider` sets `queryClient` for you.

**Signature:** `interface PersistQueryClientOptions extends PersistedQueryClientRestoreOptions, PersistedQueryClientSaveOptions, PersistQueryClientRootOptions`

| Name | Type | Default | Summary |
|---|---|---|---|
| `persister` | `Persister` | required | Where to save the cache. Use `createStoragePersister`. |
| `maxAge?` | `number` | `86400000` (24 hours) | How old saved data can be, in milliseconds. Older data is dropped. Set `gcTime` to at least this value. |
| `buster?` | `string` | `""` | A version text. Change it to drop all data saved before. |
| `dehydrateOptions?` | `DehydrateOptions` | loaded queries and paused mutations | What to save. See `DehydrateOptions`. |
| `hydrateOptions?` | `HydrateOptions` | none | Settings for the restored data. See `HydrateOptions`. |

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/plugins/persistQueryClient).

### `useIsRestoring`

Returns a function that is `true` while saved data is being restored. Without a provider above, it always returns `false`.

**Signature:** `function useIsRestoring(): Accessor<boolean>`

### `IsRestoringProvider`

Tells the hooks below it whether saved data is still loading.

`PersistQueryClientProvider` includes it, so you need it only for your own restore code. Pass a function as `value` that returns `true` while your restore runs.

**Signature:** `const IsRestoringProvider = IsRestoringContext.Provider`

### `HydrationBoundary`

Loads a snapshot made by `dehydrate` into the cache before its children read it. It loads again when `state` changes.

**Signature:** `function HydrationBoundary(props: HydrationBoundaryProps): JSX.Element`

**Throws:** `NshQueryError` with code `ERR_NSH_QUERY_NO_CLIENT` when there is no `QueryClientProvider` above.

### `HydrationBoundaryProps`

Props for `HydrationBoundary`.

**Signature:** `interface HydrationBoundaryProps`

| Name | Type | Summary |
|---|---|---|
| `state?` | `DehydratedState \| null` | The snapshot from `dehydrate`. Nothing is loaded while it is `null` or missing. |
| `options?` | `HydrateOptions` | Default options for the queries and mutations it loads. |
| `children?` | `JSX.Element` | The part of your app that reads the loaded data. |

### `dehydrate`

Copies the cache into a plain object that you can save.

**Signature:** `function dehydrate(client: QueryClient, options?: DehydrateOptions): DehydratedState`

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/guides/ssr).

### `hydrate`

Puts a copy made by `dehydrate` into a client. It keeps newer data that is already cached.

**Signature:** `function hydrate(client: QueryClient, dehydratedState: Partial<DehydratedState>, options?: HydrateOptions): void`

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/guides/ssr).

### `DehydrateOptions`

What `dehydrate` copies.

**Signature:** `interface DehydrateOptions`

| Name | Type | Default | Summary |
|---|---|---|---|
| `shouldDehydrateQuery?` | `(query: Query) => boolean` | queries with `status: "success"` | Return `true` for each query to copy. |
| `shouldDehydrateMutation?` | `(mutation: Mutation) => boolean` | paused mutations | Return `true` for each mutation to copy. |
| `serializeData?` | `(data: any) => any` | no change | Changes the data before it is copied. |
| `shouldRedactErrors?` | `(error: unknown) => boolean` | `true` | Return `true` to hide the error of a pending query that is copied. |

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/guides/ssr).

### `HydrateOptions`

Settings for the data that `hydrate` loads.

**Signature:** `interface HydrateOptions`

| Name | Type | Default | Summary |
|---|---|---|---|
| `defaultOptions?` | `{ deserializeData?: ((data: any) => any); queries?: QueryOptions; mutations?: MutationOptions<unknown, DefaultError, unknown, unknown> }` | none | Options for loaded queries and mutations, and a `deserializeData` function that changes the data back. |

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/guides/ssr).

### `DehydratedState`

What `dehydrate` returns.

**Signature:** `interface DehydratedState`

| Name | Type | Summary |
|---|---|---|
| `queries` | `Array<DehydratedQuery>` | The copied queries. |
| `mutations` | `Array<DehydratedMutation>` | The copied mutations. |

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/guides/ssr).

### `Persister`

Three functions that save, load, and delete the cache. Write your own to save somewhere else.

**Signature:** `interface Persister`

| Name | Type | Summary |
|---|---|---|
| `persistClient` | `(persistClient: PersistedClient) => void \| PromiseLike<void>` | Saves the cache. |
| `restoreClient` | `() => PersistedClient \| undefined \| PromiseLike<PersistedClient \| undefined>` | Returns the saved cache, or `undefined`. |
| `removeClient` | `() => void \| PromiseLike<void>` | Deletes the saved cache. |

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/plugins/persistQueryClient).

### `PersistedClient`

What a persister saves.

**Signature:** `interface PersistedClient`

| Name | Type | Summary |
|---|---|---|
| `timestamp` | `number` | When it was saved, in Unix milliseconds. |
| `buster` | `string` | The `buster` it was saved with. |
| `clientState` | `DehydratedState` | The copied cache. |

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/plugins/persistQueryClient).

### `removeOldestQuery`

Pass it as `retry` to `createStoragePersister`. When a save fails, it drops the oldest query and tries again.

**Signature:** `const removeOldestQuery: PersistRetryer`

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/plugins/createAsyncStoragePersister).

### `createAsyncStoragePersister`

Creates a persister for any storage. `createStoragePersister` calls it with Native Shell `Storage`.

**Signature:** `const createAsyncStoragePersister: ({ storage, key, throttleTime, serialize, deserialize, retry }: CreateAsyncStoragePersisterOptions) => Persister`

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/plugins/createAsyncStoragePersister).

Other types in this section:

| Type | Signature | Summary |
|---|---|---|
| `AsyncPersistRetryer` | `type AsyncPersistRetryer = (props: { persistedClient: PersistedClient; error: Error; errorCount: number }) => Promisable<PersistedClient \| undefined>` | The type of `retry` in `StoragePersisterOptions`. [Read more](https://tanstack.com/query/latest/docs/framework/react/plugins/createAsyncStoragePersister). |

## Follow the connection and the app state

### `onlineManager`

Holds whether the device is online. Queries pause while it says offline. nsh-query does not watch the network by itself, so pass each change to `setOnline`. On Linux, NSH 0.11.1 does not report the network status, so `network().online` is always `true` there.

**Signature:** `const onlineManager: OnlineManager`

| Method | Signature | Summary |
|---|---|---|
| `setOnline` | `setOnline(online: boolean): void` | Tells nsh-query about a connection change. |
| `isOnline` | `isOnline(): boolean` | Returns the last value. It starts as `true`. |
| `setEventListener` | `setEventListener(setup: (setOnline: (online: boolean) => void) => (() => void) \| undefined): void` | Connects your own source of connection changes. |
| `subscribe` | `subscribe(listener: (online: boolean) => void): () => void` | Runs your function on each change. Call the returned function to stop. |

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/reference/interfaces/OnlineManager).

### `focusManager`

Holds whether the app is in the foreground. `QueryClientProvider` connects it to the app state for you.

**Signature:** `const focusManager: FocusManager`

| Method | Signature | Summary |
|---|---|---|
| `setFocused` | `setFocused(focused?: boolean): void` | Sets the state yourself. Pass `undefined` to go back to automatic. |
| `isFocused` | `isFocused(): boolean` | Returns `true` while the app is in the foreground. |
| `onFocus` | `onFocus(): void` | Tells every listener the current state. |
| `setEventListener` | `setEventListener(setup: (setFocused: (focused?: boolean) => void) => (() => void) \| undefined): void` | Connects your own source of focus changes. |
| `subscribe` | `subscribe(listener: (focused: boolean) => void): () => void` | Runs your function on each change. Call the returned function to stop. |

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/reference/interfaces/FocusManager).

### `environmentManager`

Says whether the code runs on a server. nsh-query makes `isServer()` return `false` for you.

**Signature:** `const environmentManager: { isServer: () => boolean; setIsServer(isServerValue: IsServerValue): void }`

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/reference/variables/environmentManager).

### `isServer`

Do not use it: it is `true` in a Native Shell app, because there is no `window`. Deprecated: call `environmentManager.isServer()` instead.

**Signature:** `const isServer: boolean`

Full details: [TanStack docs](https://tanstack.com/query/latest/docs/framework/react/reference/variables/environmentManager).

## More from TanStack

nsh-query includes TanStack Query 5.107.1 and exports everything from it. This page covers the parts that most apps use. For the rest, read the TanStack pages.

| Topic | TanStack page |
|---|---|
| Observers, which watch a query outside a component | [QueryObserver](https://tanstack.com/query/latest/docs/framework/react/reference/classes/QueryObserver) |
| Watching an infinite query outside a component | [InfiniteQueryObserver](https://tanstack.com/query/latest/docs/framework/react/reference/classes/InfiniteQueryObserver) |
| Watching several queries outside a component | [QueriesObserver](https://tanstack.com/query/latest/docs/framework/react/reference/classes/QueriesObserver) |
| Streaming a response into a query | [experimental_streamedQuery](https://tanstack.com/query/latest/docs/framework/react/reference/functions/experimental_streamedQuery) |
| Grouping updates with `notifyManager` | [notifyManager](https://tanstack.com/query/latest/docs/framework/react/reference/variables/notifyManager) |
| Your own timers with `timeoutManager` | [TimeoutManager](https://tanstack.com/query/latest/docs/framework/react/reference/interfaces/TimeoutManager) |
| Saving a client by hand with `persistQueryClient` | [persistQueryClient](https://tanstack.com/query/latest/docs/framework/react/plugins/persistQueryClient) |
| Saving each query on its own with `experimental_createQueryPersister` | [createPersister](https://tanstack.com/query/latest/docs/framework/react/plugins/createPersister) |
| Helper types for keys, options, and results | [typescript](https://tanstack.com/query/latest/docs/framework/react/typescript) |
