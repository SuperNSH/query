---
title: Select and Fine-Grained Updates
summary: Keep UI bindings asleep when unrelated query fields or un-selected data change.
---

After this page, you can transform cached data and ensure NSH bindings re-run only for the exact values they read.

<!-- sample-pair: examples/docs-tsx/src/guide_select_fine.tsx | examples/docs-rust/src/guide_select_fine.rs -->
```tsx
import { Text, View } from "nsh";
import { createQuery } from "nsh-query";

interface Profile {
  id: string;
  name: string;
  bio: string;
}

export function ProfileNameOnly(props: { id: string }) {
  const name = createQuery<Profile, Error, string>(() => ({
    queryKey: ["profile", props.id],
    queryFn: ({ signal }) =>
      fetch(`https://api.example.com/users/${props.id}`, { signal }).then(
        (r) => r.json() as Promise<Profile>,
      ),
    select: (profile) => profile.name,
  }));

  return (
    <View>
      <Text>{name.data ?? "Loading..."}</Text>
      <Text>{name.isFetching ? "Syncing..." : "Idle"}</Text>
    </View>
  );
}
```
```rust
use nsh_core::prelude::*;
use nsh_query::{QueryOptions, use_query_select, use_query_with};

#[derive(Clone, PartialEq)]
pub struct Profile {
    pub id: String,
    pub name: String,
}

pub fn profile_name_only(id: String) -> impl IntoElement {
    let name = use_query_select::<Profile, String, String, _, _>(
        ["profile", id.as_str()],
        QueryOptions::new(),
        |_ctx| async {
            Ok(Profile {
                id: "1".to_owned(),
                name: "Ada".to_owned(),
            })
        },
        |profile| profile.name.clone(),
    );

    let status = use_query_with::<Profile, String, _, _>(
        ["profile", id.as_str()],
        QueryOptions::new(),
        |_ctx| async {
            Ok(Profile {
                id: "1".to_owned(),
                name: "Ada".to_owned(),
            })
        },
    );

    view()
        .child(text(move || {
            name.get().unwrap_or_else(|| "Loading...".to_owned())
        }))
        .child(text(move || {
            if status.is_fetching() {
                "Syncing..."
            } else {
                "Idle"
            }
        }))
}
```

## How fine-grained tracking works

- **TSX (`tsx/result.ts`)**: `reactiveResult` exposes every result property as a getter backed by its own `computed()` memo. Reading `query.data` in one `<Text>` and `query.isFetching` in another keeps the `data` binding asleep when a background refetch starts. Do not destructure `const { data } = createQuery(...)` at the top of a component, or you read once and lose reactivity.
- **Rust (`src/tracked.rs`, `src/query.rs`)**: each `Query`, `Mutation`, and `InfiniteQuery` field reads its own memo (`data_version`, `fetching`, `paused`, `failures`, `error_key`, and so on). Changing `fetch_status` does not wake a binding reading `data()`.

This behavior is verified by run counters in `tests/fine_grained.rs` (Rust) and `examples/tsx-app/tests/fine.test.tsx` (TSX).

## Transforming data with `select`

- **TSX**: pass `select: (data) => derived` to `createQuery` / `useQuery`. The full response stays in the cache, and `query.data` returns the selected value.
- **Rust**: use `query.select(|data| derived)` or `use_query_select(key, options, fetcher, |data| derived)`. Both return a `Memo<Option<U>>` (`U: PartialEq`), so downstream bindings wake only when the selected value actually changes.

For `QueryClient` imperative calls in Rust, `client.query_selected(key, config, fetcher, select)` applies `select` before returning.

## Structural sharing

- **TSX**: `@tanstack/query-core` runs `replaceEqualDeep` by default so unchanged objects keep their identity across refetches.
- **Rust**: structural sharing is off by default because `T` is not required to implement `PartialEq`. Opt in via `QueryConfig::structural_sharing(|old: &T, new: &T| old == new)`. When equal, `data_version` does not increment and `data()` bindings stay asleep.

## Reading non-`Clone` values in Rust

Use `query.with(|opt| ...)` or `client.with_query_data::<T, E, _>(key, |data| ...)` to borrow cached data by reference without cloning `T`.

## Next steps

- [Performance](/query/latest/docs/guides/performance/)
- [Dependent, conditional, and parallel queries](/query/latest/docs/guides/dependent-and-parallel/)
