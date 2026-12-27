---
title: API Reference
summary: Complete public API reference for nsh-query in Rust and TSX.
---

Every public export is checked against `src/lib.rs`, `tsx/index.ts`, `tsx/types.ts`, and vendored TanStack `index.d.ts` files in CI.

- [Rust API](/query/latest/docs/api/rust/) — all 93 crate exports (`QueryClient`, hooks, mutations, options, persistence, HTTP cache, diagnostics, and `gpui-query` re-exports).
- [TSX API](/query/latest/docs/api/tsx/) — all 49 adapter exports plus vendored `@tanstack/query-core`, `@tanstack/query-persist-client-core`, and `@tanstack/query-async-storage-persister` exports.

## Adapter error codes (TSX)

- `ERR_NSH_QUERY_NO_CLIENT` — hook ran without `QueryClientProvider` or explicit `client`.
- `ERR_NSH_QUERY_NO_SUSPENSE` — Suspense hooks or `suspense: true` called (NSH has no Suspense boundary).
- `ERR_NSH_QUERY_COMBINE_VALUE` — `useQueries` `combine` returned a primitive instead of an object or array.
