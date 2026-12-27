---
title: Error Boundaries and Resetting Errors
summary: Propagate query and mutation errors to NSH error boundaries and recover cleanly on retry.
---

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

  return user.isError ? (
    <View class="gap-2">
      <Text>{user.error.message}</Text>
      <Text role="button" onPress={() => void user.refetch()}>
        Retry
      </Text>
    </View>
  ) : (
    <Text>{user.data?.name ?? "Loading..."}</Text>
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

## TSX

- Set `throwOnError: true` on `createQuery`, `createInfiniteQuery`, or `createMutation`. For predicates, `createQuery` / `createInfiniteQuery` pass `(error, query)`, while `createMutation` passes `(error)` only.
- Wrap the subtree in `<QueryErrorResetBoundary>` outside NSH's `<ErrorBoundary>`.
- In the fallback's retry handler, call `boundary.reset()` **and** the boundary's `reset()`. Without `boundary.reset()`, the query's throw effect may immediately re-throw the previous error before a new fetch succeeds.
- In `useBaseQuery`, if `errorReset.isReset()` is `true`, the throw effect does not re-throw. After calling `boundary.reset()`, a second failure will surface as query error state (`isError === true`) instead of throwing to `<ErrorBoundary>` again unless you also call `boundary.clearReset()`.
- Note: `useMutation` does not check `useQueryErrorResetBoundary()`. `useQueries` checks both `suspense` and `throwOnError`.

## Rust

> [!WARNING]
> Rust `throw_on_error` relies on panics and unwinding. Under `panic = "abort"` (such as typical web/WASM release builds), throwing a query or mutation error aborts the app instead of triggering `catch_error`.

- Call `.throw_on_error()` on `QueryConfig<T, E>` (requires `E: Debug`) or `MutationOptions<V, T, E, C>` (requires `E: Debug`).
- Wrap the view reading the query or mutation in NSH's `catch_error(...)`.
- For queries, `Query::with()`, `Query::data()`, `Query::select()`, and `Query::error()` panic with `format!("{error:?}")` when `status_v5() == Error && !fetching`.
- For mutations, `Mutation::error()` panics with `format!("{error:?}")` when an error is stored.
- Calling `use_query_error_reset_boundary().reset()` refetches every query currently in `Status::Error`. Call it before `reset.reset()` in `catch_error`'s fallback handler.

## Next steps

- [Status and fetch status](/query/latest/docs/guides/status-and-fetch-status/)
- [Retries and backoff](/query/latest/docs/guides/retries-and-backoff/)
- [Troubleshooting](/query/latest/docs/guides/troubleshooting/)
