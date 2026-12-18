# nsh-query: brief

Async state for Native Shell apps, in Rust and TSX, following [TanStack Query](https://tanstack.com/query/latest) v5: caching, deduplication, retries, invalidation, mutations, infinite lists and persistence. If you know TanStack Query, you already know the names and how they behave.

## Two implementations, one behavior

| Version | Where | What it is | For |
|---|---|---|---|
| TypeScript | `tsx/` | `@tanstack/query-core` 5.107.1, unchanged, with a thin NSH adapter | TSX apps, signed packages, anything with no Rust crate |
| Rust | `src/` | A hand-written port of TanStack Query's behavior, in snake_case, on `gpui-query`'s GPUI-free core | Rust and Rust-with-TSX apps |

TSX runs on NSH's prebuilt runtime in QuickJS, where TanStack's JavaScript core runs unmodified. The adapter adds NSH signals for results, NSH's lifecycle for focus, its batching for notifications, and its async `Storage` for persistence.

A Rust app cannot run that JavaScript core, so the crate ports its behavior. It builds on `gpui-query` 0.3.1's `core` feature: `QueryResource`, `MutationResource`, `InfiniteQueryResource`, `CachePolicy`, `RetryPolicy` and `QueryKey`. The crate replaces its GPUI layers with NSH signals, tasks and timers.

## Layout

- `src/` — the Rust crate.
- `tests/` — Rust integration tests, including the fine-grained reactivity tests.
- `tsx/` — the TypeScript package. `tsx/nsh.json` is its TSX nshm manifest; the repository root `nsh.json` is the Rust crate's package metadata.
- `examples/demo` — the user-facing demo.
- `examples/tsx-app` — the TSX test app and suite.
- `examples/rust-app` — the Rust example and headless test.

The Rust crate is a plain library, not an NSH native module. `nsh add` treats a path whose root has a `Cargo.toml` as an NSH module and requires a `#[native_module]` there. This library has no Rust-to-TSX bridge, so the TSX package is its own nshm in `tsx/`, and the root `nsh.json` stays as the crate's package metadata.

## Versions

NSH 0.10.0 or later. The TypeScript package pins `@tanstack/query-core`, `@tanstack/query-persist-client-core` and `@tanstack/query-async-storage-persister` at 5.107.1. The Rust crate builds on `gpui-query` 0.3.1.

## Status

`docs/parity-rust.md` and `docs/parity-typescript.md` list every TanStack name and the test that covers it. `docs/parity.md` is the index. `docs/decisions.md` records the choices, and `docs/goals.md` the acceptance gates.

The older implementation briefs (`brief-common.md`, `brief-rust.md`, `brief-typescript.md`, the `brief-finish-*` files) are preserved as research records. They describe the worktree layout from before the unified root move; the current paths are the ones above.
