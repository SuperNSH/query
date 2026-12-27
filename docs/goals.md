# Goals

Async state for NSH apps that behaves like TanStack Query in both languages, with the same names, result fields and caching semantics, and tests that prove it.

Three layers carry the behavior:

- `src/`: the Rust crate — the query, mutation and infinite-query state machines over NSH signals and tasks, the client and caches, managers, persistence behind the `persist` feature, and HTTP caching behind `http-cache`.
- `tsx/`: the TypeScript package — TanStack's `@tanstack/query-core` plus the NSH adapter hooks, results, persistence and diagnostics.
- `examples/`: the demo, the TSX test app and the Rust headless example.

## Acceptance criteria

- **TanStack semantics.** A name in the TanStack API either behaves as TanStack documents it or is a recorded difference with a reason. Differences are recorded in `site-docs/get-started/rust-and-tsx-differences.md`, and `scripts/check-docs-exports.mjs` verifies that every export is documented in `site-docs/api/`.
- **Both languages tested.** Behavior changes land in both languages with tests. The Rust suite runs headless on a manual clock; the TypeScript suite opens the screens in `examples/tsx-app/App.tsx`.
- **Only what changed reruns.** A binding wakes for the value it read, not for a shared version counter. The fine-grained tests are `tests/fine_grained.rs` and `examples/tsx-app/tests/fine.test.tsx`.
- **No real time, no real network.** Tests use NSH's manual clock and scripted handlers.
- **Packaging works.** The crate packages, a consumer app installs the TSX nshm with `nsh add --path`, type-checks, builds, and rejects a misspelled import.

## Gates in CI

- **Format**: `cargo fmt --all -- --check` and `cargo fmt --check` in `examples/rust-app`.
- **Rust** on Linux, macOS and Windows: `cargo clippy -p nsh-query --all-targets --all-features -- -D warnings`, `cargo test -p nsh-query --all-features --no-fail-fast`, and Clippy plus tests in `examples/rust-app`.
- **Package**: `scripts/publish-crates.sh verify`, then `scripts/check-nsh-add.sh`: install NSH 0.11.1, install the root Bun dependencies, add the packaged crate's `tsx/` nshm to a fresh app, run `nsh check` and `nsh build`, and prove a misspelled import fails.
- **Cross-check** for `aarch64-apple-ios`, `aarch64-apple-ios-sim`, `aarch64-linux-android` and `wasm32-unknown-unknown`: Clippy with all features. The two iOS targets run in the macOS leg of the Rust job.
- **TypeScript**: `bun install --frozen-lockfile --ignore-scripts` at the repository root, then `nsh check`, `nsh build` with no warnings and `nsh test` in `examples/tsx-app`; `nsh check` in `examples/demo`.
- **Demo** on `master` and on a manual dispatch: package `examples/demo` for macOS, Linux, Windows, the iOS simulator, Android and the web (nine builds), replace the `latest` release and deploy the web build to Pages.
