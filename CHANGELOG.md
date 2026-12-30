# Changelog

## [0.5.1] - 2026-12-30

- Require NSH 0.12.0.

## [0.5.0] - 2026-12-27

- Require NSH 0.11.1.

## [0.4.0] - 2026-12-24

- Require NSH 0.11.0.

## [0.3.0] - 2026-12-18

- Require NSH 0.10.1.

## [0.2.1] - 2026-12-13

- The repository root is a TSX-only nshm for NSH 0.9.0, so `nsh add github:SuperNSH/query` works in TSX and mixed apps.
- TanStack Query is vendored in `tsx/vendor/` by `scripts/vendor.mjs`, so consumers need no `node_modules`. `package.json` no longer lists dependencies and `bun.lock` is gone.

## [0.2.0] - 2026-12-09

- The Rust crate and TSX package share the repository root. The TSX package is consumed from `tsx/` and requires NSH 0.9.0.
- CI run [48341551823](https://github.com/SuperNSH/query/actions/runs/48341551823) passed every Linux, Windows, Android and web job; with GitHub's macOS runners unavailable, the macOS and iOS jobs' commands passed locally on 2026-12-09.

## [0.1.0] - 2026-11-24

- First release on crates.io.