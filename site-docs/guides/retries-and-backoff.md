---
title: Retries and Backoff
summary: Control retry counts, error-specific retry predicates, and exponential backoff delays.
---

<!-- sample-pair: examples/docs-tsx/src/guide_retries.tsx | examples/docs-rust/src/guide_retries.rs -->
```tsx
import { mount, Text } from "nsh";
import { createQuery, QueryClient, QueryClientProvider } from "nsh-query";

const client = new QueryClient();

class HttpError extends Error {
  constructor(readonly status: number) {
    super(`HTTP ${status}`);
  }
}

function ResilientProfile(props: { id: string }) {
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

mount(() => (
  <QueryClientProvider client={client}>
    <ResilientProfile id="1" />
  </QueryClientProvider>
));
```
```rust
use std::cell::Cell;
use std::rc::Rc;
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

    let attempts = Rc::new(Cell::new(0_u32));
    let profile =
        use_query_config::<String, String, _, _>(["profile", id.as_str()], config, move |_ctx| {
            attempts.set(attempts.get() + 1);
            let attempt = attempts.get();
            async move {
                if attempt <= 2 {
                    Err("busy".to_owned())
                } else {
                    Ok("Ada".to_owned())
                }
            }
        });

    text(move || match profile.error() {
        Some(err) => err,
        None => profile
            .data()
            .unwrap_or_else(|| format!("Attempt {}", profile.failure_count() + 1)),
    })
}

#[component]
pub fn ProfileScreen() -> impl IntoElement {
    resilient_profile("1".to_owned())
}
```

## Defaults

- **TSX queries**: retries 3 times (4 total attempts) with delay `Math.min(1000 * 2 ** failureCount, 30_000)`.
- **Rust queries**: uses `RetryPolicy::default()` from `gpui-query`.
- **Mutations (both)**: no retries by default.
- **`client.query` (both)**: no retries by default unless `retry` is explicitly set (in Rust, `RetryPolicy::no_retries()` replaces `RetryPolicy::default()`).

## Stopping retries early

Both languages pass the **number of failures before this attempt** (`0` on the first failure) and the error:

- **TSX**: `retry: (failureCount, error) => boolean`, or `retry: false` / a number.
- **Rust**: `QueryConfig::retry_if(|failure_count, error: &E| bool)`, or `QueryOptions::retry(RetryPolicy::no_retries())` / `RetryPolicy::new(n).with_delay(ms)`.

In TSX, `retry` and `retryDelay` can live directly on `useQuery` options. In Rust, `retry_if` and `retry_delay` carry the error type `E`, so they live on `QueryConfig<T, E>` (passed to `use_query_config` or `use_query_by_config`).

> [!WARNING]
> In Rust, `retry_if` **replaces** the retry count limit completely — `RetryPolicy::new(3)` is ignored once a `retry_if` predicate is set. Always check `failure_count < max` inside the predicate, or transient errors will retry forever.

## Custom retry delay

- **TSX**: `retryDelay: (attemptIndex, error) => ms` (or a fixed number in ms).
- **Rust**: `QueryConfig::retry_delay(|attempt, error: &E| Duration)` (queries) or `MutationOptions::retry_delay(|attempt, error: &E| Duration)` (mutations).

## Tracking failures in the UI

While retries are running:

- `status` / `status_v5()` remains `pending` (for an initial load with no data yet).
- `failureCount` / `failure_count()` increments after each failed attempt and resets on success or the start of a new load.
- `failureReason` / `failure_reason()` holds the latest attempt's error during retries and the final error once retries are exhausted.
- In Rust, `Query::retry_count()` reads `gpui-query`'s retry counter.

## Next steps

- [Query functions, errors, and cancellation](/query/latest/docs/guides/query-functions/)
- [Authenticated API with token refresh](/query/latest/docs/examples/auth-token-refresh/)
- [Error boundaries and resetting errors](/query/latest/docs/guides/error-boundaries/)
