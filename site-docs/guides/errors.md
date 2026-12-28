---
title: Retries and errors
summary: Control retry counts and backoff delays, track failures, and catch thrown errors with boundaries.
kind: guide
---

Failed queries retry with backoff before showing an error. Mutations do not retry by default.

## Retry failed requests with backoff

Use retry predicates and delays to stop early on permanent errors like `404`. Slow down between transient failures.

Put `ResilientProfile` or `resilient_profile` in `src/screens/profile.tsx` or `src/screens/profile.rs`.

<!-- sample-pair: examples/docs-tsx/src/guide_retries.tsx | examples/docs-rust/src/guide_retries.rs -->
```tsx
import { Text } from "nsh";
import { createQuery } from "nsh-query";

class HttpError extends Error {
  constructor(readonly status: number) {
    super(`HTTP ${status}`);
  }
}

export function ResilientProfile(props: { id: string }) {
  const profile = createQuery<{ name: string }, HttpError>(() => ({
    queryKey: ["profile", props.id],
    queryFn: async ({ signal }) => {
      const res = await fetch(`https://api.example.com/users/${props.id}`, { signal });
      if (!res.ok) throw new HttpError(res.status);
      return res.json() as Promise<{ name: string }>;
    },
    retry: (failureCount, error) => error.status !== 404 && failureCount < 3,
    retryDelay: (attempt) => Math.min(1000 * 2 ** attempt, 10_000),
  }));

  return (
    <Text>
      {profile.isError
        ? profile.error.message
        : profile.data?.name ?? `Attempt ${profile.failureCount + 1}`}
    </Text>
  );
}
```
```rust
use std::time::Duration;

use nsh_core::platform::HttpRequest;
use nsh_core::prelude::*;
use nsh_query::{QueryConfig, QueryOptions, RetryPolicy, use_query_config};
use serde::Deserialize;

#[derive(Clone, PartialEq, Deserialize)]
struct Profile {
    name: String,
}

pub fn resilient_profile(id: String) -> impl IntoElement {
    let config =
        QueryConfig::<Profile, String>::from(QueryOptions::new().retry(RetryPolicy::new(3)))
            .retry_if(|failure_count, error: &String| error != "HTTP 404" && failure_count < 3)
            .retry_delay(|attempt, _error: &String| {
                let ms = (1_000_u64.saturating_mul(1_u64 << attempt.min(4))).min(10_000);
                Duration::from_millis(ms)
            });

    let url = format!("https://api.example.com/users/{id}");
    let profile = use_query_config::<Profile, String, _, _>(
        ["profile", id.as_str()],
        config,
        move |_ctx| {
            let url = url.clone();
            async move {
                let res = fetch(HttpRequest::new("GET", url.as_str())).await?;
                if !(200..300).contains(&res.status()) {
                    return Err(format!("HTTP {}", res.status()));
                }
                serde_json::from_slice::<Profile>(&res.body).map_err(|err| err.to_string())
            }
        },
    );

    text(move || match profile.error() {
        Some(err) => err,
        None => profile
            .data()
            .map_or_else(|| format!("Attempt {}", profile.failure_count() + 1), |p| p.name),
    })
}
```

On a transient failure, the screen shows `Attempt 1`, `Attempt 2`, and so on. Delays grow from 1 to 2 to 4 seconds, capped at 10 seconds. After three retries or a `404`, the screen shows the error message.

While retries run on a first load, the query stays pending. The failure count rises after each failed attempt and resets on success or when a new load starts. Both callbacks receive the count of earlier failures (`0` on the first failure) and the error value.

:::tsx
Wrap your app root in `QueryClientProvider` before calling query hooks.

- Queries retry 3 times (4 total attempts) by default with delay `Math.min(1000 * 2 ** failureCount, 30_000)`.
- Mutations and `client.query` do not retry by default.
- Pass `retry: false`, a number, or `(failureCount, error) => boolean`.
- Pass a millisecond number or `(attemptIndex, error) => number` to `retryDelay`.

See the [TSX API](/query/latest/docs/api/tsx/) for exported names, or the [TanStack Query v5 docs](https://tanstack.com/query/v5/docs/framework/react/guides/query-retries) for retry options.
:::

:::rust
- Queries default to `RetryPolicy::default()`: 3 retries with backoff from `1000` ms up to `30_000` ms.
- `RetryPolicy::new(n)` uses a fixed `1000` ms delay unless you chain `.with_exponential_backoff()`.
- Mutations and `client.query` do not retry by default.
- Set `retry_if` and `retry_delay` on `QueryConfig<T, E>` when you need to inspect `&E`, then pass it to `use_query_config` or `use_query_by_config`.
- Use `QueryOptions::retry(RetryPolicy::no_retries())` or `RetryPolicy::new(n).with_delay(ms)` when you do not need error inspection.

See the [Rust API](/query/latest/docs/api/rust/) for full signatures.

> [!WARNING]
> In Rust, `retry_if` replaces the retry count limit. `RetryPolicy::new(3)` is ignored once `retry_if` is set, so always check `failure_count < max` inside the predicate.
:::

## Catch errors with an error boundary

Route query failures to a surrounding error boundary when you want a shared fallback screen with a reset button. In Rust, calling the query reset boundary refetches every query currently in `Status::Error`, not only queries inside that subtree.

Put `ProfileWithBoundary` in `src/screens/profile_boundary.tsx` or `src/screens/profile_boundary.rs`.

<!-- sample-pair: examples/docs-tsx/src/guide_error_boundary.tsx | examples/docs-rust/src/guide_error_boundary.rs -->
```tsx
import { ErrorBoundary, Text, View } from "nsh";
import {
  createQuery,
  QueryErrorResetBoundary,
  useQueryErrorResetBoundary,
} from "nsh-query";

function UserPanel() {
  const user = createQuery<{ name: string }, Error>(() => ({
    queryKey: ["profile"],
    queryFn: async ({ signal }) => {
      const res = await fetch("https://api.example.com/profile", { signal });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      return res.json() as Promise<{ name: string }>;
    },
    retry: false,
    throwOnError: true,
  }));

  return <Text>{user.data?.name ?? "Loading..."}</Text>;
}

function RetryButton(props: { reset: () => void }) {
  const boundary = useQueryErrorResetBoundary();
  return (
    <Text
      role="button"
      onPress={() => {
        boundary.reset();
        props.reset();
      }}
    >
      Try again
    </Text>
  );
}

export function ProfileWithBoundary() {
  return (
    <QueryErrorResetBoundary>
      <ErrorBoundary
        fallback={(error, reset) => (
          <View class="gap-2">
            <Text>{`Failed: ${(error as Error).message}`}</Text>
            <RetryButton reset={reset} />
          </View>
        )}
      >
        <UserPanel />
      </ErrorBoundary>
    </QueryErrorResetBoundary>
  );
}
```
```rust
use nsh_core::platform::HttpRequest;
use nsh_core::prelude::*;
use nsh_query::{
    QueryConfig, QueryOptions, RetryPolicy, use_query_config, use_query_error_reset_boundary,
};
use serde::Deserialize;

#[derive(Clone, PartialEq, Deserialize)]
struct Profile {
    name: String,
}

#[component]
pub fn ProfileWithBoundary() -> impl IntoElement {
    let profile = use_query_config::<Profile, String, _, _>(
        "profile",
        QueryConfig::<Profile, String>::from(QueryOptions::new().retry(RetryPolicy::no_retries()))
            .throw_on_error(),
        |_ctx| async {
            let res = fetch(HttpRequest::new("GET", "https://api.example.com/profile")).await?;
            if !(200..300).contains(&res.status()) {
                return Err(format!("HTTP {}", res.status()));
            }
            serde_json::from_slice::<Profile>(&res.body).map_err(|err| err.to_string())
        },
    );
    let boundary = use_query_error_reset_boundary();

    catch_error(
        move || {
            text(move || {
                profile
                    .data()
                    .map_or_else(|| "Loading...".to_owned(), |p| p.name)
            })
        },
        move |error, reset| {
            view()
                .gap_2()
                .child(text(move || format!("Failed: {}", error.message)))
                .child(text("Try again").on_press(move || {
                    boundary.reset();
                    reset.reset();
                }))
        },
    )
}
```

When the request fails, the fallback displays `Failed: <message>` and a `Try again` button. Pressing **Try again** resets the query error state and the view boundary so the screen retries.

Call `boundary.reset()` before resetting the view boundary. With default retry-on-mount, remounting refetches and shows pending.

:::tsx
- Wrap `<ErrorBoundary>` inside `<QueryErrorResetBoundary>`.
- Set `throwOnError: true` on `createQuery`, `createInfiniteQuery`, or `createMutation`.
- Predicate functions receive `(error, query)` on queries and `(error)` on mutations.
- `createMutation` does not read `useQueryErrorResetBoundary()`.
:::

:::rust
> [!WARNING]
> Rust `throw_on_error` relies on panics and unwinding. Under `panic = "abort"` (including web builds), throwing ends the app instead of reaching `catch_error`. Read `error()` directly on web.

- Call `.throw_on_error()` on `QueryConfig<T, E>` or `MutationOptions<V, T, E, C>` (both require `E: Debug`).
- Wrap the view in `catch_error`.
- `Query::with()`, `data()`, `select()`, and `error()` panic when the query is in error and not fetching.
- `Mutation::error()` panics when an error is stored.
- `use_query_error_reset_boundary().reset()` refetches every query in `Status::Error` across the client.
:::

## Next steps

- [Handle offline mode and persistence](/query/latest/docs/guides/persistence/)
- [Troubleshooting](/query/latest/docs/guides/troubleshooting/)
- [Fetching data](/query/latest/docs/guides/fetching-data/)
