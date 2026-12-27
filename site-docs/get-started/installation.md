---
title: Installation
summary: Install nsh-query in TSX or Rust apps, pick Cargo features, and verify the setup.
---

## Requirements

- **NSH**: `>=0.11.1` (pinned in `nsh.json`, `tsx/nsh.json`, and `Cargo.toml`).
- **Rust edition**: `2024` (for Rust apps).
- **No `node_modules` needed for TSX**: TanStack's published ESM builds are vendored inside `tsx/vendor/`.

## TSX installation

Add the repository as a TSX nshm from your NSH app directory:

```bash
nsh add github:SuperNSH/query
```

From a local checkout:

```bash
nsh add --path path/to/query
```

Import from `"nsh-query"`. Do not install `@tanstack/query-core` separately. Because the crate root has no `#[native_module]`, NSH treats the package as TSX-only and does not compile Rust.

If your `nsh.json` defines a `capabilities` section, add every API host your queries call under `capabilities.network.hosts` (for example, `["api.example.com"]`) so runtime requests are permitted.

## Rust installation

Add the crate with `cargo add`:

```bash
cargo add nsh-query
```

Or add it to `Cargo.toml`:

```toml
[dependencies]
nsh-query = "0.5"
```

### Cargo features

`nsh-query` has two optional features and no default features enabled beyond `gpui-query`'s `core` feature:

| Feature | Dependencies added | Exports unlocked |
|---|---|---|
| `persist` | `serde`, `serde_json` | `dehydrate`, `dehydrate_with`, `hydrate`, `hydrate_with`, `persist_to_storage`, `persist_to_storage_with`, `restore_from_storage`, `restore_from_storage_with`, `use_is_restoring`, `DehydrateOptions`, `DehydratedMutation`, `DehydratedQuery`, `DehydratedState`, `HydrateOptions`, `PersistOptions`, `QueryConfig::persist` |
| `http-cache` | `gpui-query-http` | `HttpBackend`, `HttpCache` |

Enable one or both:

```bash
cargo add nsh-query --features persist
cargo add nsh-query --features persist,http-cache
```

Additional crates used by specific guides:

- **Rust persistence**: add `serde = { version = "1", features = ["derive"] }` so cached types can derive `Serialize` and `Deserialize`.
- **HTTP caching example**: add `bytes = "1"` and `gpui-query-http = "0.1"` when implementing `HttpBackend` (types such as `BackendResponse` and `Conditionals` are not re-exported by `nsh-query`).

## Verify the install

In a TSX app:

```bash
nsh check
nsh build
```

In a Rust app:

```bash
cargo clippy --all-targets -- -D warnings
cargo test
```

## Next steps

- [Quick start](/query/latest/docs/get-started/quick-start/)
- [Persistence and hydration](/query/latest/docs/guides/persistence/)
- [HTTP caching](/query/latest/docs/guides/http-caching/)
