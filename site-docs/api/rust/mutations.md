---
title: Mutations
summary: Mutation, MutationOptions, MutateOptions, MutationState, MutationDefaults, and mutation hooks.
---

Covers `src/mutation.rs` and `MutationDefaults` from `src/options.rs`.

## Mutation hooks

| Function | Signature |
|---|---|
| `use_mutation` | `fn use_mutation<V: Clone, T, E, F, Fut>(mutator: F) -> Mutation<V, T, E>` |
| `use_mutation_with` | `fn use_mutation_with<V: Clone, T, E, F, Fut>(options: MutationOptions<V, T, E>, mutator: F) -> Mutation<V, T, E>` |
| `use_mutation_with_context` | `fn use_mutation_with_context<V: Clone, T, E, C, F, Fut>(options: MutationOptions<V, T, E, C>, mutator: F) -> Mutation<V, T, E, C>` |

The `mutator` signature is `Fn(V, QuerySignal) -> Fut` returning `Result<T, E>`.

If `mutation_key` matches a prefix registered via `QueryClient::set_mutation_defaults`, defaults apply for `retry`, `network_mode`, and `gc_time` only when the corresponding builder was not explicitly called on `MutationOptions`.

## `MutationOptions`

`MutationOptions<V, T, E = QueryError, C = ()>` has `new()` and `Default` only when `C = ()`:

| Builder | Type | Default |
|---|---|---|
| `on_mutate` | `Fn(&V) -> C` (changes `C` from `()` and clears prior `*_ctx` hooks) | `None` |
| `retry` | `RetryPolicy` | `RetryPolicy::no_retries()` |
| `retry_delay` | `Fn(u32, &E) -> Duration` | `None` (uses `RetryPolicy`) |
| `throw_on_error` | `()` (requires `E: Debug`) | `None` |
| `network_mode` | `NetworkMode` | `NetworkMode::Online` |
| `gc_time` | `Duration` | `Duration::from_secs(300)` |
| `mutation_key` | `impl Into<QueryKey>` | `None` |
| `scope` | `impl Into<String>` | `None` |
| `invalidates` | `impl Into<QueryKey>` (repeatable) | empty (runs only on `Ok`; use `on_settled` to invalidate on both success and failure) |
| `on_success` / `on_success_ctx` | `Fn(&T, &V)` / `Fn(&T, &V, &C)` | `None` |
| `on_error` / `on_error_ctx` | `Fn(&E, &V)` / `Fn(&E, &V, &C)` | `None` |
| `on_settled` / `on_settled_ctx` | `Fn(&V)` / `Fn(&V, &C)` | `None` |

Call `on_mutate` before any `*_ctx` builder.

## `MutateOptions`

`#[non_exhaustive]` per-call callbacks passed to `Mutation::mutate_with`:
- `new()` / `Default`
- `on_success(Fn(&T, &V))`
- `on_error(Fn(&E, &V))`
- `on_settled(Fn(&V))`

Per-call callbacks run only for the latest call and only while the component is still mounted. Calling `mutate` / `mutate_with` / `mutate_async` again supersedes the older call's callbacks and `.invalidates(...)` (even when `.scope(...)` serializes execution).

## `Mutation`

`Mutation<V, T, E = QueryError, C = ()>` is `Clone + Copy`. All methods require `V: Clone`.

- Actions:
  - `mutate(&self, variables: V)` (a newer call supersedes the older call's callbacks and `.invalidates(...)`, even with `.scope(...)`)
  - `mutate_by_ref(&self, variables: &V)` (clones once)
  - `mutate_arc(&self, variables: Arc<V>)` (avoids cloning if uniquely owned)
  - `mutate_with(&self, variables: V, options: MutateOptions<V, T, E>)`
  - `async fn mutate_async(&self, variables: V) -> Option<Result<T, E>>` (requires `T: Clone, E: Clone`; always returns `Some(...)`)
  - `reset(&self)`
- Reads:
  - `status(&self) -> MutationStatus`
  - `is_loading(&self) -> bool`, `is_pending(&self) -> bool` (alias of `is_loading()`)
  - `is_idle(&self) -> bool`, `is_success(&self) -> bool`, `is_failure(&self) -> bool`, `is_paused(&self) -> bool`
  - `data(&self) -> Option<T>` (`T: Clone`)
  - `error(&self) -> Option<E>` (`E: Clone`; panics if `throw_on_error` is set and an error exists)
  - `failure_count(&self) -> u32`, `failure_reason(&self) -> Option<E>` (`E: Clone`)
  - `submitted_at(&self) -> u64`, `context(&self) -> Option<C>` (`C: Clone`), `variables(&self) -> Option<V>` (`V: Clone`)

## `MutationState`

Fields: `status: MutationStatus`, `is_paused: bool`, `submitted_at: u64`, `failure_count: u32`, `mutation_key: Option<QueryKey>`, `scope: Option<String>`.

## `MutationDefaults`

Fields (all `Option`, `Default` is `None`):
- `retry: Option<RetryPolicy>`
- `network_mode: Option<NetworkMode>`
- `gc_time: Option<Duration>`
