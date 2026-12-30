---
title: Retry failed requests
summary: Choose how often a failed request tries again, how long it waits, and where the error appears.
kind: guide
---

A failed query tries again by itself before it shows an error. You choose how many times, and how long it waits.

## Choose when to try again

Some errors go away, such as a busy server. Others do not, such as `404`. Retry the first kind and stop at once for the second.

The sample waits longer after each failure, which gives the server time to recover. This is called **backoff**.

Put this sample in `src/resilient_profile.tsx` or `src/resilient_profile.rs`.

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

use nsh_core::prelude::*;
use nsh_query::{QueryConfig, use_query_config};
use serde::Deserialize;

#[derive(Clone, PartialEq, Deserialize)]
struct Profile {
    name: String,
}

pub fn resilient_profile(id: String) -> impl IntoElement {
    let config = QueryConfig::<Profile, String>::new()
        .retry_if(|failure_count, error: &String| error != "HTTP 404" && failure_count < 3)
        .retry_delay(|attempt, _error: &String| {
            let ms = (1_000_u64.saturating_mul(1_u64 << attempt.min(4))).min(10_000);
            Duration::from_millis(ms)
        });

    let url = format!("https://api.example.com/users/{id}");
    let profile =
        use_query_config::<Profile, String, _, _>(["profile", id.as_str()], config, move |_ctx| {
            let url = url.clone();
            async move {
                let res = fetch(url.as_str()).await?;
                if !res.ok() {
                    return Err(format!("HTTP {}", res.status()));
                }
                serde_json::from_slice::<Profile>(&res.body).map_err(|err| err.to_string())
            }
        });

    text(move || match profile.error() {
        Some(err) => err,
        None => profile.data().map_or_else(
            || format!("Attempt {}", profile.failure_count() + 1),
            |p| p.name,
        ),
    })
}
```

The screen shows `Attempt 1`, `Attempt 2`, and so on. The waits are 1, 2, and 4 seconds, and never more than 10. After three retries, or right after a `404`, the screen shows the error.

The query stays in the loading state while it retries. Two functions in the sample decide whether to retry and how long to wait. Each one gets the number of earlier failures. After the first failure, that number is `0`.

Without these options, a query retries three times. It waits 1, 2, and 4 seconds. A [mutation](/query/latest/docs/guides/mutations/), which sends a change to your server, does not retry by default. `client.query`, which loads data outside a component, does not retry either.

:::tsx
Set `retry` to `false`, to a number, or to a function that returns `true` or `false`. Set `retryDelay` to change the wait.
:::

:::rust
For a simple limit, use `QueryOptions::new().retry(RetryPolicy::new(5))`. It waits one second between tries. Add `.with_exponential_backoff()` to wait longer each time, or use `RetryPolicy::no_retries()` to turn retries off.

> [!WARNING]
> `retry_if` replaces the retry limit. Always check `failure_count` inside it, or the query retries forever.
:::

## Show errors in one shared place

An **error boundary** is a wrapper that catches an error from the views inside it and shows something else. Use one when several parts of a screen should share the same error message.

Put `ProfileWithBoundary` in `src/profile_boundary.tsx` or `src/profile_boundary.rs`.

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
            let res = fetch("https://api.example.com/profile").await?;
            if !res.ok() {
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

If the request fails, the screen shows `Failed:`, the message, and a **Try again** button. The button calls `boundary.reset()` first. It then resets the error boundary, so the view is built again and the request restarts.

:::tsx
`boundary.reset()` keeps the old error from being thrown again while the request restarts, so call it first.

`throwOnError: true` sends the query's error to the boundary. You can also pass a function that receives the error and returns `true` or `false`.

Mutations accept `throwOnError` too. They do not need `boundary.reset()`. The `reset` of the error boundary builds the view again with a new mutation.
:::

:::rust
`boundary.reset()` loads every failed query again. Call it first, or the new view may still find the old error.

`throw_on_error()` sends the query's error to `catch_error`. The error type must implement `Debug`. The boundary shows that `Debug` text, so a `String` error appears in quote marks.

While the query holds an error, `data()` and `error()` panic, and `catch_error` catches the panic. Do not call them outside the boundary.

> [!WARNING]
> Web builds, and builds with `panic = "abort"`, cannot catch a panic. The app stops instead. Read `error()` in the view there, without `throw_on_error()`.
:::

See the [TSX API](/query/latest/docs/api/tsx/) and [Rust API](/query/latest/docs/api/rust/) for the full list of retry and error options.

## Next steps

- [Fetch data](/query/latest/docs/guides/fetching-data/)
- [Create, update, and delete data](/query/latest/docs/guides/mutations/)
- [Handle offline mode and persistence](/query/latest/docs/guides/persistence/)
- [Troubleshooting](/query/latest/docs/guides/troubleshooting/)
