# nsh-query

Async state for [Native Shell](https://nsh.dev) apps, based on [TanStack Query](https://tanstack.com/query/latest) v5: caching, deduplication, retries, invalidation, mutations and infinite lists. If you know TanStack Query, you already know the names and how they behave, so its documentation is the main reference.

What it does:

- Queries, mutations, infinite lists, parallel queries and invalidation, with TanStack Query's option and result names.
- Fine-grained reactivity: a binding reruns only when the value it reads changes.
- Persistence over NSH `Storage` (async in TSX, synchronous in Rust), hydration, and diagnostics hooks for debug panels.
- The same concepts in Rust and TSX, so a screen can move between them.

There are two versions:

| Version | Path | What it is | For |
|---|---|---|---|
| TypeScript | `tsx/` | `@tanstack/query-core` 5.107.1, unchanged, with a thin NSH adapter | TSX apps, signed packages, anything with no Rust crate |
| Rust | `src/` | A hand-written port of TanStack Query's behavior, in snake_case | Rust and Rust-with-TSX apps |

## Install

Needs NSH 0.12.0 or later.

For Rust apps:

```sh
cargo add nsh-query
```

For TSX apps, including mixed TSX and Rust apps:

```sh
nsh add github:SuperNSH/query
```

The TypeScript import is `nsh-query`. TanStack Query's published builds are vendored in `tsx/vendor/`, so the app needs no `node_modules` and no package manager. From a local checkout, `nsh add --path path/to/query` does the same.

## Try the demo

The demo in `examples/demo` is a task board: it loads a list through a query, adds and updates tasks through mutations, invalidates the list, filters by state, and has an offline switch that shows the error state and a retry. Open it on the web at https://supernsh.github.io/query/, or download a build of the latest `master`:

| Platform | Download |
|---|---|
| macOS (Apple silicon) | [query-demo-macos-arm64.zip](https://github.com/SuperNSH/query/releases/latest/download/query-demo-macos-arm64.zip) |
| macOS (Intel) | [query-demo-macos-x86_64.zip](https://github.com/SuperNSH/query/releases/latest/download/query-demo-macos-x86_64.zip) |
| Linux x86_64 | [query-demo-linux-x86_64.tar.gz](https://github.com/SuperNSH/query/releases/latest/download/query-demo-linux-x86_64.tar.gz) |
| Linux arm64 | [query-demo-linux-arm64.tar.gz](https://github.com/SuperNSH/query/releases/latest/download/query-demo-linux-arm64.tar.gz) |
| Windows x86_64 | [query-demo-windows-x86_64.zip](https://github.com/SuperNSH/query/releases/latest/download/query-demo-windows-x86_64.zip) |
| Windows arm64 | [query-demo-windows-arm64.zip](https://github.com/SuperNSH/query/releases/latest/download/query-demo-windows-arm64.zip) |
| iOS simulator | [query-demo-ios-simulator.zip](https://github.com/SuperNSH/query/releases/latest/download/query-demo-ios-simulator.zip) |
| Android (arm64) | [query-demo-android.apk](https://github.com/SuperNSH/query/releases/latest/download/query-demo-android.apk) |
| Web (static site) | [query-demo-web.tar.gz](https://github.com/SuperNSH/query/releases/latest/download/query-demo-web.tar.gz) |

- **macOS:** the app is signed ad hoc, not notarized, and needs macOS 14 or later. macOS quarantines what a browser downloads, so clear that before opening it: `xattr -dr com.apple.quarantine <the unzipped .app>`.
- **iOS simulator:** an arm64 simulator build, so it needs Xcode with an iOS simulator runtime on an Apple silicon Mac. Unzip it and install it on a booted simulator with `xcrun simctl install booted <the unzipped .app>`, or drag the `.app` onto the simulator window.

## Rust

```toml
[dependencies]
nsh-query = "0.5"
```

```rust
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{MutationOptions, QueryOptions, use_mutation_with, use_query_with};

#[component]
pub fn Todos() -> impl IntoElement {
    let todos = use_query_with::<Vec<String>, String, _, _>(
        "todos",
        QueryOptions::new().stale_time(Duration::from_secs(30)),
        |_| async { Ok(vec!["Walk".to_owned()]) },
    );
    let add = use_mutation_with::<String, (), String, _, _>(
        MutationOptions::new().invalidates("todos"),
        |_title, _| async move { Ok(()) },
    );
    view()
        .child(text(move || format!("{} todos", todos.with(|t| t.map_or(0, Vec::len)))))
        .child(text("Add").on_press(move || add.mutate("Walk".to_owned())))
}
```

Replace the two closures with your HTTP client calls, converting non-OK HTTP statuses into `Err(...)` and checking the query signal between async steps.

## TSX

```tsx
import { mount, Text, View } from "nsh";
import { createMutation, createQuery, QueryClient, QueryClientProvider, useQueryClient } from "nsh-query";

const client = new QueryClient();

function Todos() {
  const queryClient = useQueryClient();
  const todos = createQuery<string[]>(() => ({
    queryKey: ["todos"],
    queryFn: ({ signal }) =>
      fetch("https://api.example.com/todos", { signal }).then((r) => {
        if (!r.ok) throw new Error(`HTTP ${r.status}`);
        return r.json();
      }),
    staleTime: 30_000,
  }));
  const add = createMutation<void, Error, string>(() => ({
    mutationFn: async (title) => {
      const r = await fetch("https://api.example.com/todos", {
        method: "POST",
        body: JSON.stringify({ title }),
      });
      if (!r.ok) throw new Error(`HTTP ${r.status}`);
    },
    onSuccess: () => queryClient.invalidateQueries({ queryKey: ["todos"] }),
  }));
  return (
    <View>
      <Text>{`${todos.data?.length ?? 0} todos`}</Text>
      <Text role="button" onPress={() => add.mutate("Walk")}>
        Add
      </Text>
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <Todos />
  </QueryClientProvider>
));
```

[The documentation](https://supernsh.dev/query/latest/docs/overview/) (source in `site-docs/`) covers infinite lists, persistence, diagnostics and the rest.

## The same concepts in both

| TanStack Query | Rust | TypeScript |
|---|---|---|
| `useQuery` | `use_query`, `use_query_with`, `use_query_by`, `use_query_config` | `useQuery`, `createQuery` |
| `useMutation` | `use_mutation`, `use_mutation_with` | `useMutation`, `createMutation` |
| `useInfiniteQuery` | `use_infinite_query` | `useInfiniteQuery`, `createInfiniteQuery` |
| `useQueries` | `use_queries` | `useQueries`, `createQueries` |
| `useIsFetching`, `useIsMutating`, `useMutationState` | `use_is_fetching`, `use_is_mutating`, `use_mutation_state` | The same names |
| `status`, `fetchStatus` | `status_v5()`, `fetch_status()` | The same names |
| `staleTime`, `gcTime`, `retry`, `retryDelay` | `stale_time`, `gc_time`, `retry_if`, `retry_delay` | The same names |
| `QueryClient` | `query_client()`, then `invalidate_queries`, `set_query_data` and so on | `QueryClient`, `useQueryClient` |
| `focusManager`, `onlineManager` | `focus_manager()`, `online_manager()` | The same names |
| `dehydrate`, `hydrate`, persistence | `dehydrate`, `hydrate`, `persist_to_storage`, behind the `persist` feature | `dehydrate`, `hydrate`, `createStoragePersister`, `PersistQueryClientProvider` |
| `QueryCache`, `MutationCache` and their callbacks | `get_query_cache()`, `get_mutation_cache()`, `set_config` | The same as TanStack |
| Per-call callbacks | `mutate_with` | `mutate(variables, options)` |
| `throwOnError`, `QueryErrorResetBoundary` | `throw_on_error`, `use_query_error_reset_boundary`, with NSH's `catch_error` | The same names, with NSH's `ErrorBoundary` |
| `usePrefetchQuery`, `usePrefetchInfiniteQuery` | `use_prefetch_query`, `use_prefetch_infinite_query` | The same names |
| Data for a debug panel (from `gpui-query`) | `diagnostics()`, `use_diagnostics()` | `useQueryDiagnostics()` |

Focus means the app is visible, as in TanStack: `active` and `inactive` count as focused and `background` does not. Online is `true` until the app says otherwise. NSH 0.12.0 has a network status API, but this crate does not read it yet, so call `setOnline` or `set_online` yourself.

## Platforms

This library is query state, with no platform calls and no native module. It runs wherever NSH runs.

| Platform | Status |
|---|---|
| macOS, Linux, Windows | Rust and TSX build and test in CI |
| iOS, Android | Rust cross-checks and the TSX app builds in the demo matrix |
| Web | The TSX demo builds and runs on the web; the Rust crate cross-checks for wasm |

## State

Both versions follow NSH's rule that only the bindings that read a changed value run again. A binding on `data` does not rerun when a fetch starts, or when a different query changes. Tests with run counters prove this: `tests/fine_grained.rs` for Rust, and `examples/tsx-app/tests/fine.test.tsx` for TypeScript.

## Where it differs from TanStack

**TypeScript:** an `nsh-query` query is TanStack's own code, so its behavior is TanStack's. Results read as properties, and a binding on `query.data` reruns only when `data` changes. The Suspense hooks throw `ERR_NSH_QUERY_NO_SUSPENSE`, because NSH 0.12.0 has no Suspense boundary. See the [Overview](https://supernsh.dev/query/latest/docs/overview/) and [Troubleshooting](https://supernsh.dev/query/latest/docs/guides/troubleshooting/) (in `site-docs/`) for the rest.

**Rust:** these are deliberate:

- The default `stale_time` stays 60 seconds, as it was in this crate. TanStack's default is 0.
- `Query::status()` still returns `gpui-query`'s value. `status_v5()` and `fetch_status()` are TanStack's.
- `fetch_query` returns a `Result`. Its `Cancelled` error replaces TanStack's thrown one.
- `mutate_async` returns an `Option` that is always `Some`, kept for earlier callers.
- Options that carry a value type, such as `retry_if`, `initial_data` and `placeholder_data`, live on `QueryConfig<T, E>`, because `QueryOptions` has no type parameters.

Following TanStack changed these for code written against earlier versions of the crate:

- `InfiniteQuery::refetch()` reloads every loaded page and keeps them on screen. `reset()` is what `refetch()` used to do.
- Infinite lists live in the client cache, so reopening a screen within `gc_time` keeps its pages. Call `query_client().remove(key)` when a screen needs a first load.
- An infinite list has no page limit unless `max_pages` sets one. `gpui-query`'s core default of 50 no longer applies.
- `is_pending()`, `is_success()` and `is_failure()` follow TanStack's status, so `is_success()` stays true during a refetch.
- Entries made by `set_data`, `prefetch` or `fetch_query` leave the cache after `gc_time` if nothing observes them.

See the [Rust API](https://supernsh.dev/query/latest/docs/api/rust/) and [TSX API](https://supernsh.dev/query/latest/docs/api/tsx/) references (in `site-docs/`) for every TanStack and `gpui-query` export.

## Docs

Full guides and API reference are published at https://supernsh.dev/query/latest/docs/overview/ (source in `site-docs/`).

- [`docs/brief.md`](docs/brief.md) — what the library is and the two-language architecture.
- [`docs/decisions.md`](docs/decisions.md) — why the TypeScript package reuses TanStack, why the Rust crate ports it, and the layout choice.
- [`docs/goals.md`](docs/goals.md) — the acceptance gates CI enforces.

## Development

Nothing builds on a developer's machine. Compile, test and package in CI, and read the results with `gh run`. `cargo fmt` is the only local command the repo expects.

CI runs:

- `cargo fmt --all -- --check`, Clippy with `-D warnings` over all targets and features, and the test suite on Linux, macOS and Windows.
- The Rust example's Clippy and headless test.
- `scripts/publish-crates.sh verify` and `scripts/check-nsh-add.sh`, which installs the packaged TSX nshm into a fresh app, checks it with `nsh check`, builds it, and proves a misspelled import fails.
- Clippy for iOS and the iOS simulator (in the macOS test job), Android and wasm.
- `nsh check`, `nsh build` with no warnings and `nsh test` in `examples/tsx-app`, plus `nsh check` in `examples/demo`.
- The demo packaged for nine targets on `master`, the `latest` release replaced, and the web build deployed to Pages.

## License

MIT, as in `LICENSE`.
