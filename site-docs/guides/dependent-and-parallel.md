---
title: Dependent, Conditional, and Parallel Queries
summary: Gate queries on prerequisites and run dynamic query lists in parallel.
---

<!-- sample-pair: examples/docs-tsx/src/guide_dependent_parallel.tsx | examples/docs-rust/src/guide_dependent_parallel.rs -->
```tsx
import { mount, signal, Text, View } from "nsh";
import { createQueries, createQuery, QueryClient, QueryClientProvider, skipToken } from "nsh-query";

const client = new QueryClient();

interface User {
  id: string;
  name: string;
}

function UserProjects(props: { userId: string | null }) {
  const user = createQuery<User>(() => ({
    queryKey: ["user", props.userId],
    queryFn: props.userId
      ? ({ signal }) =>
          fetch(`https://api.example.com/users/${props.userId}`, { signal }).then(
            (r) => r.json() as Promise<User>,
          )
      : skipToken,
  }));

  const details = createQueries(() => ({
    queries: ["summary", "settings"].map((section) => ({
      queryKey: ["user", user.data?.id, section],
      queryFn: ({ signal }: { signal: AbortSignal }) =>
        fetch(`https://api.example.com/users/${user.data?.id}/${section}`, { signal }).then(
          (r) => r.json() as Promise<{ label: string }>,
        ),
      select: (data: { label: string }) => data.label,
      enabled: Boolean(user.data?.id),
    })),
  }));

  return (
    <View>
      <Text>{user.data?.name ?? "No user"}</Text>
      <Text>{details[0]?.data ?? "..."}</Text>
      <Text>{details[1]?.data ?? "..."}</Text>
    </View>
  );
}

function ProjectsScreen() {
  const userId = signal<string | null>(null);

  return (
    <View class="gap-2 p-4">
      <Text role="button" onPress={() => userId.set("1")}>
        Load user
      </Text>
      <UserProjects userId={userId()} />
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <ProjectsScreen />
  </QueryClientProvider>
));
```
```rust
use nsh_core::prelude::*;
use nsh_query::{QueryOptions, use_queries, use_query_with};

pub fn user_projects(user_id: Signal<Option<String>>) -> impl IntoElement {
    let user = use_query_with::<String, String, _, _>(
        "user",
        QueryOptions::new().enabled(move || user_id.get().is_some()),
        move |_ctx| {
            let id = user_id.get_untracked();
            async move {
                let Some(id) = id else {
                    return Err("missing user id".to_owned());
                };
                Ok(format!("Ada ({id})"))
            }
        },
    );

    let details = use_queries::<String, String, _, _, _>(
        vec![
            (
                "summary",
                QueryOptions::new().enabled(move || user.data().is_some()),
            ),
            (
                "settings",
                QueryOptions::new().enabled(move || user.data().is_some()),
            ),
        ],
        |ctx| async move { Ok(ctx.key.parts()[0].to_string()) },
    );
    let (summary, settings) = (details[0], details[1]);

    view()
        .child(text(move || {
            user.data().unwrap_or_else(|| "No user".to_owned())
        }))
        .child(text(move || {
            summary.data().unwrap_or_else(|| "...".to_owned())
        }))
        .child(text(move || {
            settings.data().unwrap_or_else(|| "...".to_owned())
        }))
}

#[component]
pub fn ProjectsScreen() -> impl IntoElement {
    let user_id = signal(None::<String>);

    view()
        .gap_2()
        .p_4()
        .child(text("Load user").on_press(move || user_id.set(Some("1".to_owned()))))
        .child(user_projects(user_id))
}
```

## Dependent and conditional queries

Wait for prerequisite data or user input before firing a request:

- **TSX**: pass `enabled: Boolean(id())` or pass `queryFn: id() ? (...) => ... : skipToken` (type-safe when `id` may be nullish).
- **Rust**: pass `QueryOptions::new().enabled(move || id.get().is_some())`. Reading a signal inside the `enabled` closure makes it reactive — the query starts as soon as the closure returns `true`. Disabled queries report `is_enabled() == false` and `is_stale() == false`. Note that `enabled(false)` in Rust gates automatic triggers (invalidation, reset, reconnect, foreground, and interval); keep your fetcher safe when prerequisite IDs are missing in case of manual `refetch()` or a race right as inputs change.

If you want to observe a cache entry and **never** fetch automatically (even when enabled), use:

- **TSX**: `enabled: false` with manual `refetch()`.
- **Rust**: `use_query_manual` / `use_query_manual_opts` (runs its fetcher only when `refetch()` is called), or `QueryOptions::new().subscribed(false)` (reads the cache without observing or stopping cache-map eviction, though it holds the entry from disposal until unmount).

## Parallel queries

- **TSX (`createQueries` / `useQueries`)**: accepts an array of independent query options (each with its own `queryKey` and `queryFn`). Without `combine`, it returns an array-like proxy where `results[i].field` tracks only that index and field. With `combine`, `combine` must return an **object or array** (a primitive such as a `number` or `string` throws `ERR_NSH_QUERY_COMBINE_VALUE`), and reads subscribe to the whole combined result. The presence of `combine` is read once when the hook is called.
- **Rust (`use_queries` / `use_queries_combined`)**: accepts `Vec<(K, QueryOptions)>` and one shared fetcher that inspects `context.key`. Each `Query<T, E>` in the returned `Vec` is tracked independently. Use `use_queries_combined` to derive a `Memo<R>` across all results.

## Next steps

- [Select and fine-grained updates](/query/latest/docs/guides/select-and-fine-grained/)
- [Debounced search example](/query/latest/docs/examples/debounced-search/)
- [Query keys](/query/latest/docs/guides/query-keys/)
