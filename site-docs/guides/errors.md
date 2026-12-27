---
title: Retries and errors
summary: Control retry counts and backoff delays, track failures, and catch thrown errors with boundaries.
kind: guide
---

Failed queries retry automatically with backoff before surfacing an error, while mutations do not retry by default.

## Retry failed requests with backoff

Configure retry predicates and delays to stop early on permanent errors like `404` and slow down between transient failures.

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
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{QueryConfig, QueryOptions, RetryPolicy, use_query_config};

pub fn resilient_profile(id: String) -> impl IntoElement {
    let config =
        QueryConfig::<String, String>::from(QueryOptions::new().retry(RetryPolicy::new(3)))
            .retry_if(|failure_count, error: &String| error != "not-found" && failure_count < 3)
            .retry_delay(|attempt, _error: &String| {
                let ms = (1_000_u64.saturating_mul(1_u64 << attempt.min(4))).min(10_000);
                Duration::from_millis(ms)
            });

    let attempts = Arc::new(AtomicUsize::new(0));
    let profile = use_query_config::<String, String, _, _>(
        ["profile", id.as_str()],
        config,
        move |_ctx| {
            let attempts = attempts.clone();
            async move {
                let attempt = attempts.fetch_add(1, Ordering::Relaxed) + 1;
                if attempt < 3 {
                    return Err(format!("transient failure {attempt}"));
                }
                Ok("Ada".to_owned())
            }
        },
    );

    text(move || match profile.error() {
        Some(err) => err,
        None => profile
            .data()
            .unwrap_or_else(|| format!("Attempt {}", profile.failure_count() + 1)),
    })
}
```

On a transient failure, the screen displays `Attempt 1`, `Attempt 2`, and so on. Delays grow from 1 to 2 to 4 seconds, capped at 10 seconds. After three retries or a permanent error, it displays the error message. The Rust sample fails twice before succeeding so you can watch `Attempt 1`, `Attempt 2`, and `Attempt 3` progress to `Ada`.

While retries run on a first load, the query remains pending. The failure counter increments after each failed attempt and resets on success or when a new load starts. The failure reason holds the latest attempt's error during retries and the final error once retries stop.

Both callbacks receive the number of failures before the current attempt (`0` on the first failure) and the error value.

:::tsx
Queries retry 3 times (4 total attempts) by default with delay `Math.min(1000 * 2 ** failureCount, 30_000)`. Mutations and `client.query` do not retry by default.

Pass `retry: false`, a number, or `(failureCount, error) => boolean` on the query options. Pass a millisecond number or `(attemptIndex, error) => number` to `retryDelay`. See the [TSX API reference](/query/latest/docs/api/tsx/).
:::

:::rust
Queries use `RetryPolicy::default()`: 3 retries (4 total attempts) with exponential backoff starting at `1000` ms and capped at `30_000` ms (`RetryPolicy::new(3).with_exponential_backoff()`). `RetryPolicy::new(n)` uses a fixed `1000` ms delay unless you chain `.with_exponential_backoff()`. Mutations and `client.query` do not retry by default.

Because `retry_if` and `retry_delay` take the typed error `&E`, configure them on `QueryConfig<T, E>` and pass it to `use_query_config` or `use_query_by_config`. Use `QueryOptions::retry(RetryPolicy::no_retries())` or `RetryPolicy::new(n).with_delay(ms)` when you do not need error inspection. See the [Rust API reference](/query/latest/docs/api/rust/).

> [!WARNING]
> In Rust, `retry_if` replaces the retry count limit completely. `RetryPolicy::new(3)` is ignored once `retry_if` is set, so always check `failure_count < max` inside the predicate or transient errors will retry forever.
:::

## Catch errors with an error boundary

Route query failures to a surrounding error boundary when you want a shared fallback screen with a reset button.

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

  return (
    <View>
      {user.isError ? (
        <View class="gap-2">
          <Text>{user.error.message}</Text>
          <Text role="button" onPress={() => void user.refetch()}>
            Retry
          </Text>
        </View>
      ) : (
        <Text>{user.data?.name ?? "Loading..."}</Text>
      )}
    </View>
  );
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
use nsh_core::prelude::*;
use nsh_query::{
    QueryConfig, QueryOptions, RetryPolicy, use_query_config, use_query_error_reset_boundary,
};

#[component]
pub fn ProfileWithBoundary() -> impl IntoElement {
    let attempts = signal(0_u32);
    let profile = use_query_config::<String, String, _, _>(
        "profile",
        QueryConfig::<String, String>::from(QueryOptions::new().retry(RetryPolicy::no_retries()))
            .throw_on_error(),
        move |_ctx| async move {
            let next = attempts.get_untracked() + 1;
            attempts.set(next);
            if next == 1 {
                Err("boom".to_owned())
            } else {
                Ok("Ada".to_owned())
            }
        },
    );
    let boundary = use_query_error_reset_boundary();

    catch_error(
        move || text(move || profile.data().unwrap_or_else(|| "Loading...".to_owned())),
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

When the request fails, the fallback displays `Failed: <message>` and a `Try again` button. Pressing `Try again` resets the query error state and the boundary so the screen retries and renders the loaded profile on success.

Always reset the query error boundary before resetting the view boundary, or the previous error can re-throw immediately.

:::tsx
Wrap `<ErrorBoundary>` inside `<QueryErrorResetBoundary>` and set `throwOnError: true` on `createQuery`, `createInfiniteQuery`, or `createMutation`. Predicate functions receive `(error, query)` on queries and `(error)` on mutations. `useMutation` does not read `useQueryErrorResetBoundary()`.
:::

:::tsx
With `throwOnError: true`, errors throw directly to the surrounding `ErrorBoundary`, which renders `RetryButton` and resets both boundaries on press. The inline `user.isError` branch in `UserPanel` is only reached when `throwOnError` is `false`.
:::

:::rust
> [!WARNING]
> Rust `throw_on_error` relies on panics and unwinding. Under `panic = "abort"`, throwing ends the app instead of reaching `catch_error`. Web builds set `panic = "abort"`, so read `error()` and render it directly in web apps instead.

Call `.throw_on_error()` on `QueryConfig<T, E>` or `MutationOptions<V, T, E, C>` (both require `E: Debug`), then wrap the view in `catch_error`. `Query::with()`, `data()`, `select()`, and `error()` panic when the query is in error and not fetching; `Mutation::error()` panics when an error is stored. Calling `use_query_error_reset_boundary().reset()` refetches every query currently in `Status::Error`.
:::

## Next steps

- Learn how queries handle offline pauses in [Offline & persistence](/query/latest/docs/guides/persistence/).
- Check common error codes and traps in [Troubleshooting](/query/latest/docs/guides/troubleshooting/).
- Review fetching and cancellation in [Fetching data](/query/latest/docs/guides/fetching-data/).
