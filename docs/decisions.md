# Decisions

Each entry says what was chosen and why. [goals.md](goals.md) holds the acceptance criteria; [parity.md](parity.md) indexes the detailed parity tables.

## Decided

### The TypeScript package reuses TanStack's core

`tsx/` is `@tanstack/query-core` 5.107.1 with a thin NSH adapter. TanStack's core does caching, deduplication, retries, garbage collection, invalidation and mutation state, so the adapter adds only NSH signals for results, NSH's lifecycle for focus, its batching for notifications and its async `Storage` for persistence. The option names, result fields and behavior stay TanStack's. Reimplementing the core would drift from the documentation users already know.

### The Rust crate ports the behavior on a GPUI-free core

Rust apps cannot run the JavaScript core, so the crate ports its behavior in snake_case. It builds on `gpui-query` 0.3.1's `core` feature for the state machines (`QueryResource`, `MutationResource`, `InfiniteQueryResource`, `CachePolicy`, `RetryPolicy`, `QueryKey`) and replaces the GPUI layers with NSH signals, tasks and timers. The port is deliberately a behavior port, not a second design.

### Parity is the contract

A name in the TanStack API either works the same way in both versions or is recorded as a deliberate difference with its reason in `docs/parity-rust.md` or `docs/parity-typescript.md`. A behavior change lands in both, with a test in both. The detailed parity tables name the test that covers each row.

### The default Rust `stale_time` stays 60 seconds

TanStack's default is 0. The Rust crate shipped with 60 seconds before it followed TanStack, and changing it would silently stop existing screens from refetching as often as they expect. The difference is recorded in `docs/parity-rust.md`; the TypeScript package keeps TanStack's default because it is TanStack's own code.

### The TypeScript package is not on npm

It is consumed as a TSX nshm from a checkout. The repository root has the three `@tanstack` dependencies and `bun.lock` so CI and local development can install them once. A consumer adds a path dependency to the checkout's `tsx/` directory; see the README.

### The TSX package is a TSX-only nshm in `tsx/`

`nsh add` reads any path whose root has a `Cargo.toml` as an NSH module and requires a `#[native_module]` at the crate root. `nsh-query` is a plain Rust library with no Rust-to-TSX bridge, so the crate root cannot also be the TSX package. The TSX package is therefore its own nshm at `tsx/nsh.json`; the root `nsh.json` remains the crate's package metadata, exporting `tsx/index.ts`. This is a deliberate deviation from the spec's single-root-manifest layout, required by the crate's shape.

### NSH 0.9.0 is the pin

The crate and its examples use the NSH 0.9.0 runtime and platform crates. The TSX package's `nsh.json` requires 0.9.0. CI installs 0.9.0 with the official installer. This keeps the Rust and TypeScript versions on one runtime and one set of generated declarations.

### No native module, no platform code

Query state, caching, retries and persistence are pure Rust and TypeScript. There is no camera, sensor or OS service to call, so no `#[native_module]` and no per-platform bridges. Every NSH target that runs Rust or TSX can use the library.
