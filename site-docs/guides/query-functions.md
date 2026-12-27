---
title: Query Functions, Errors, and Cancellation
summary: Write fetchers that report errors properly and abort work when cancelled.
---

<!-- sample-pair: examples/docs-tsx/src/guide_query_fn.tsx | examples/docs-rust/src/guide_query_fn.rs -->
```tsx
import { mount, Text, View } from "nsh";
import { createQuery, QueryClient, QueryClientProvider, useQueryClient } from "nsh-query";

const client = new QueryClient();

interface User {
  id: string;
  name: string;
}

async function fetchUser(id: string, signal: AbortSignal): Promise<User> {
  const res = await fetch(`https://api.example.com/users/${id}`, { signal });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.json() as Promise<User>;
}

function UserProfile(props: { id: string }) {
  const client = useQueryClient();
  const user = createQuery<User, Error>(() => ({
    queryKey: ["users", props.id],
    queryFn: ({ signal }) => fetchUser(props.id, signal),
  }));

  return (
    <View>
      <Text>{user.isError ? user.error.message : (user.data?.name ?? "Loading...")}</Text>
      <Text role="button" onPress={() => client.cancelQueries({ queryKey: ["users", props.id] })}>
        Cancel
      </Text>
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <UserProfile id="1" />
  </QueryClientProvider>
));
```
```rust
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{QueryContext, QueryKey, QueryOptions, query_client, use_query_by};

async fn fetch_user(ctx: QueryContext) -> Result<String, String> {
    timer(Duration::from_secs(1)).await;
    if ctx.signal.is_cancelled() {
        return Err("cancelled".to_owned());
    }
    let id = ctx.key.parts().get(1).map_or("0", |part| part.as_ref());
    Ok(format!("User {id}"))
}

pub fn user_profile(id: String) -> impl IntoElement {
    let key = QueryKey::new(["users".to_owned(), id]);
    let cancel_key = key.clone();
    let client = query_client();
    let user = use_query_by::<String, String, _, _, _>(
        move || key.clone(),
        QueryOptions::new(),
        fetch_user,
    );

    view()
        .child(text(move || match user.error() {
            Some(err) => err,
            None => user.data().unwrap_or_else(|| "Loading...".to_owned()),
        }))
        .child(text("Cancel").on_press(move || client.cancel_queries(cancel_key.clone())))
}

#[component]
pub fn UserScreen() -> impl IntoElement {
    user_profile("1".to_owned())
}
```

## Return errors explicitly

`fetch` does not reject on HTTP 4xx or 5xx responses. Check `res.ok` and throw (TSX) or return `Err(error)` (Rust) so `nsh-query` enters its retry and error flow.

## What the fetcher receives

- **TSX (`QueryFunctionContext`)**: `{ queryKey, signal, meta, client, pageParam, direction }`.
- **Rust (`QueryContext`)**: `{ key, signal, meta, client, direction }`. For infinite queries, `page_param` is the first argument of the fetcher and `direction` is `Some(PageDirection::Next)` or `Some(PageDirection::Previous)`. For normal queries, `direction` is `None`.

## Request policy (Rust)

Rust exposes `QueryOptions::request(RequestPolicy)`:

- `RequestPolicy::IgnoreWhileLoading` (default): calling `refetch()` while a request is already running drops the new request.
- `RequestPolicy::LatestWins`: cancels the in-flight request and starts the new one.

`QueryClient::invalidate_queries` temporarily uses `LatestWins` when reloading an observed query so the invalidated request always replaces a stale in-flight load.

## Cancellation

- **TSX**: pass `signal` directly to `fetch(..., { signal })`. Calling `client.cancelQueries({ queryKey })` aborts the signal and rejects the underlying retryer with `CancelledError`. Check `error instanceof CancelledError` or `isCancelledError(error)` if awaiting `fetchQuery`.
- **Rust**: `ctx.signal` is a `QuerySignal` from `gpui-query`. Cancelling via `client.cancel_queries(filters)` cancels the running task, cancels `ctx.signal`, clears `fetch_status`, keeps existing cached data, and drops late responses. Calling `client.fetch_query(...)` on a cancelled load with no data returns `Err(FetchQueryError::Cancelled)`. Note that changing a reactive query key in Rust does **not** automatically abort the previous key's request — call `client.cancel_queries(old_key)` if needed.

## Passing `meta`

Attach arbitrary metadata via `meta` on `QueryOptions` (TSX or Rust) or `InfiniteQueryOptions::meta` (Rust). It arrives on `ctx.meta` inside the fetcher (`Option<nsh_core::JsonValue>` in Rust).

## Fetchers without context (Rust)

Use `use_query_unsignalled` or `use_query_unsignalled_opts` when your fetcher takes `|| async { ... }` with no `QueryContext`.

## Manual queries (Rust)

Use `use_query_manual` or `use_query_manual_opts` when you want to observe a key without fetching on mount or key changes. The fetcher runs only when you call `query.refetch()`.

## Next steps

- [Status and fetch status](/query/latest/docs/guides/status-and-fetch-status/)
- [Retries and backoff](/query/latest/docs/guides/retries-and-backoff/)
- [Debounced search example](/query/latest/docs/examples/debounced-search/)
