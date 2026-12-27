---
title: Performance
summary: Keep bindings narrow, avoid unnecessary cloning or refetching, and cap infinite query memory.
---

After this page, you can avoid common re-render and memory pitfalls in NSH `nsh-query` screens.

## 1. Never destructure query results (TSX)

`reactiveResult` creates one `computed()` memo per field. Destructuring at the top of a component reads every value once and breaks fine-grained reactivity:

```text
// Bad: reads once, never updates
const { data, isPending } = createQuery(() => ({ ... }));

// Good: each binding tracks only the field it reads
const todos = createQuery(() => ({ ... }));
<Text>{todos.data?.length ?? 0}</Text>
```

## 2. Select narrow values

- **TSX**: use `select` on `createQuery` so components that display one field do not wake when unrelated fields change.
- **Rust**: use `query.select(|t| ...)` or `use_query_select(...)` (returns `Memo<Option<U>>` requiring `U: PartialEq`). Bindings wake only when the selected value changes.

## 3. Enable structural sharing in Rust when `T: PartialEq`

TSX enables `replaceEqualDeep` by default. Rust does not assume `PartialEq`, so refetches returning equal data still bump `data_version`. Add `QueryConfig::structural_sharing(|a, b| a == b)` on frequently refetched Rust queries.

## 4. Borrow without cloning in Rust

`query.data()` and `client.get_query_data()` clone `T`. For large structs or non-`Clone` types, use `query.with(|opt| ...)` or `client.with_query_data::<T, E, _>(key, |value| ...)`.

## 5. Pass `mutate_arc` for large payloads in Rust

`Mutation::mutate_arc(arc)` unwraps the `Arc` without cloning when it is uniquely owned (`Arc::unwrap_or_clone`).

## 6. Tune `staleTime`, `gcTime`, and `maxPages`

- Raise `staleTime` / `stale_time` to avoid redundant focus and mount refetches on slow-changing data.
- Set `maxPages` / `max_pages(n)` on infinite feeds. Neither TSX nor Rust caps page count by default.
- In Rust, remember `InfiniteQueryOptions` has no `stale_time` or `gc_time` option; infinite entries live for a fixed 300 seconds after their last observer unmounts.

## 7. Use `useQueries` without `combine` for independent rows (TSX)

Without `combine`, `useQueries` creates one memo per index and field so updating query 1 does not wake bindings reading query 0. With `combine`, bindings subscribe to the whole combined result.

## Next steps

- [Select and fine-grained updates](/query/latest/docs/guides/select-and-fine-grained/)
- [Diagnostics and debugging](/query/latest/docs/guides/diagnostics/)
