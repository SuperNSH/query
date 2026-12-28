# Decisions

Each entry says what was chosen and why. [goals.md](goals.md) holds the acceptance criteria; `site-docs/` holds the user documentation and API reference.

## Decided

### The TypeScript package reuses TanStack's core

`tsx/` is `@tanstack/query-core` 5.107.1 with a thin NSH adapter. TanStack's core does caching, deduplication, retries, garbage collection, invalidation and mutation state, so the adapter adds only NSH signals for results, NSH's lifecycle for focus, its batching for notifications and its async `Storage` for persistence. The option names, result fields and behavior stay TanStack's. Reimplementing the core would drift from the documentation users already know.

### The Rust crate ports the behavior on a GPUI-free core

Rust apps cannot run the JavaScript core, so the crate ports its behavior in snake_case. It builds on `gpui-query` 0.3.1's `core` feature for the state machines (`QueryResource`, `MutationResource`, `InfiniteQueryResource`, `CachePolicy`, `RetryPolicy`, `QueryKey`) and replaces the GPUI layers with NSH signals, tasks and timers. The port is deliberately a behavior port, not a second design.

### Parity is the contract

A name in the TanStack API either works the same way in both versions or is recorded as a deliberate difference with its reason in `site-docs/overview.md` and `site-docs/guides/` (with API references in `site-docs/api/`). A behavior change lands in both, with a test in both. `scripts/check-docs-exports.ts` checks that every Rust and TSX export is documented in `site-docs/api/`.

### The default Rust `stale_time` stays 60 seconds

TanStack's default is 0. The Rust crate shipped with 60 seconds before it followed TanStack, and changing it would silently stop existing screens from refetching as often as they expect. The difference is recorded in `site-docs/overview.md` and `site-docs/guides/keep-data-fresh.md`; the TypeScript package keeps TanStack's default because it is TanStack's own code.

### The TypeScript package is not on npm

It is consumed as a TSX nshm straight from the repository: `nsh add github:SuperNSH/query`, or `nsh add --path` on a checkout.

### TanStack is vendored in `tsx/vendor/`

NSH resolves an nshm's imports inside the nshm and has no `node_modules`, so a bare `@tanstack/...` import fails in a consumer's `nsh check` and `nsh build`. `scripts/vendor.ts` copies the published ESM builds (`.js` and `.d.ts`) of `@tanstack/query-core`, `@tanstack/query-persist-client-core` and `@tanstack/query-async-storage-persister` 5.107.1 into `tsx/vendor/`, rewrites their `@tanstack` imports to relative paths and writes `versions.json`. The adapter imports `./vendor/<package>/index.js`. The published builds are used instead of the sources because the sources do not type check under NSH's strict, DOM-free settings; the `.d.ts` files are skipped by `skipLibCheck`. To upgrade, change the pinned versions in the script, rerun it and commit the result.

### The repository root is the TSX nshm

The crate root has no `#[native_module]`, so NSH 0.9 reads the root `nsh.json` as a TSX-only nshm whose export is `tsx/index.ts`. A TSX or mixed app that adds it never compiles the Rust crate. Adding a `#[native_module]` would make every consumer build `nsh-query` and its Rust dependencies for nothing.

### NSH 0.11.1 is the pin

The crate and its examples use the NSH 0.11.1 runtime and platform crates. The TSX package's `nsh.json` requires 0.11.1. CI installs 0.11.1 with the official installer. This keeps the Rust and TypeScript versions on one runtime and one set of generated declarations.

### No native module, no platform code

Query state, caching, retries and persistence are pure Rust and TypeScript. There is no camera, sensor or OS service to call, so no `#[native_module]` and no per-platform bridges. Every NSH target that runs Rust or TSX can use the library.
