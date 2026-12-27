---
title: Rust API — Managers, Persist, HTTP Cache & Diagnostics
summary: FocusManager, OnlineManager, persist feature exports, http-cache feature exports, and diagnostic types.
---

Covers `src/managers.rs`, `src/persist.rs` (`persist` feature), `src/diagnostics.rs`, and `gpui_query_http` re-exports (`http-cache` feature).

## Managers (`src/managers.rs`)

- `focus_manager() -> FocusManager`: returns `FocusManager`.
- `FocusManager::is_focused(&self) -> bool`: returns `lifecycle() != Lifecycle::Background`.
- `online_manager() -> OnlineManager`: returns `OnlineManager`.
- `OnlineManager::is_online(&self) -> bool`: starts `true`.
- `OnlineManager::set_online(&self, online: bool)`: updates connectivity and wakes online waiters when switching to `true`.

## Diagnostics (`src/diagnostics.rs`)

- `use_diagnostics() -> Memo<ClientDiagnostic>`: reactive snapshot driven by `client.activity()`.
- `QueryClient::diagnostics(&self) -> ClientDiagnostic`: point-in-time snapshot.
- `ClientDiagnostic` (`#[non_exhaustive]`): `query_count: usize`, `mutation_count: usize`, `queries: Vec<QueryDiagnostic>`, `mutations: Vec<MutationDiagnostic>`. Queries are sorted by `key`.
- `QueryDiagnostic` (`#[non_exhaustive]`): `key: String`, `status: QueryStatus`, `cache_policy: String`, `cache_age_ms: Option<u64>`, `cache_hits: u64`, `retry_count: u32`.
- `MutationDiagnostic` (`#[non_exhaustive]`): `key: Option<String>`, `status: MutationStatus`, `retry_count: u32`.

## Persistence (`#[cfg(feature = "persist")]`, `src/persist.rs`)

### Functions

| Function | Signature |
|---|---|
| `dehydrate` | `fn dehydrate(client: &QueryClient) -> DehydratedState` |
| `dehydrate_with` | `fn dehydrate_with(client: &QueryClient, options: &DehydrateOptions) -> DehydratedState` |
| `hydrate` | `fn hydrate(client: &QueryClient, state: DehydratedState)` |
| `hydrate_with` | `fn hydrate_with(client: &QueryClient, state: DehydratedState, options: &HydrateOptions)` |
| `persist_to_storage` | `fn persist_to_storage(client: &QueryClient, storage_key: &str) -> Result<(), StorageFull>` |
| `persist_to_storage_with` | `fn persist_to_storage_with(client: &QueryClient, storage_key: &str, options: &PersistOptions) -> Result<(), StorageFull>` |
| `restore_from_storage` | `fn restore_from_storage(client: &QueryClient, storage_key: &str) -> bool` |
| `restore_from_storage_with` | `fn restore_from_storage_with(client: &QueryClient, storage_key: &str, options: &PersistOptions, hydrate_options: &HydrateOptions) -> bool` |
| `use_is_restoring` | `fn use_is_restoring() -> Memo<bool>` (always `false` in practice; restores are synchronous) |

### Types

- `DehydratedQuery`: `key: QueryKey`, `value: serde_json::Value`, `updated_at: u64`.
- `DehydratedMutation`: `mutation_key: Option<QueryKey>`, `submitted_at: u64`. (Listed only; `hydrate_with` does not restore mutations.)
- `DehydratedState`: `queries: Vec<DehydratedQuery>`, `mutations: Vec<DehydratedMutation>`.
- `DehydrateOptions` (`#[non_exhaustive]`, `pub` fields):
  - `new()` / `Default`
  - `should_dehydrate_query(Fn(&QueryState) -> bool)` (default: `state.status == Status::Success`)
  - `should_dehydrate_mutation(Fn(&MutationState) -> bool)` (default: `state.is_paused`)
- `HydrateOptions` (`#[non_exhaustive]`, `pub` fields):
  - `new()` / `Default`
  - `query_defaults(QueryOptions)`
- `PersistOptions` (`#[non_exhaustive]`, `pub` fields):
  - `new()` / `Default`
  - `max_age(Duration)` (default: 24 hours)
  - `buster(impl Into<String>)` (default: `""`)

Only queries built with `QueryConfig::persist()` are included in `dehydrate`. Infinite queries always return `None` from `dehydrate`.

## HTTP Cache (`#[cfg(feature = "http-cache")]`)

Re-exported from `gpui-query-http` 0.1 (see [HTTP caching guide](/query/latest/docs/guides/http-caching/)):

- `HttpBackend`: trait with `type Error` and `fn fetch(&self, url: &str, conditionals: Conditionals) -> impl Future<Output = Result<BackendResponse, Self::Error>>`.
- `HttpCache`: constructed via `HttpCache::new(backend)`; `cache.fetch(url)` returns `(Bytes, CachePolicy, meta)` on success.
