# AGENTS.md

Hard rules for humans and coding agents in this repo.

- Never build, test, or run Docker, emulators or simulators on a developer's machine. GitHub Actions compiles and tests everything. Commit, push to `master`, and read the results with `gh run`.
- Commit small changes, each with a short conventional message and no attribution lines.
- Comments are 1-2 lines and state a non-obvious constraint. Never narrate the next line.
- Docs read like a competent human wrote them: direct, concrete, no marketing filler.
- Dead code is deleted. No speculative abstractions.
- Keep the Rust and TypeScript versions' semantics the same. A behavior change lands in both, with a test in both.
- The Rust crate is a plain library, not an NSH native module. The root `nsh.json` is crate metadata; the TSX package is the TSX-only nshm at `tsx/nsh.json` because `nsh add` rejects a Cargo crate root without a `#[native_module]`. Do not add one.
- Tests go through the UI on a manual clock. No real network and no real time.
- Rust gates: `cargo fmt --all -- --check`, `cargo clippy -p nsh-query --all-targets --all-features -- -D warnings`, `cargo test -p nsh-query --all-features`, and the same in `examples/rust-app`.
- TypeScript gates, from `examples/tsx-app`: `nsh check`, `nsh build`, `nsh test`; `nsh check` in `examples/demo`.
- The main branch is `master`.

## Releasing

Add a `## [X.Y.Z] - YYYY-MM-DD` entry at the top of `CHANGELOG.md` and push to `master`. The Changelog Release workflow bumps the versions, tags `vX.Y.Z`, creates the GitHub release with that entry as its notes and publishes to crates.io. Do not bump versions or push tags by hand. A crates.io version cannot be replaced, so CI must be green before the entry lands. To finish a release that stopped halfway: `gh workflow run changelog-release.yml`, or `gh workflow run publish.yml -f tag=vX.Y.Z` for an older tag.
