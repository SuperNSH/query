---
title: Prefetching
summary: Warm the cache before a user opens a screen or scrolls to the next page.
---

<!-- sample-pair: examples/docs-tsx/src/guide_prefetch.tsx | examples/docs-rust/src/guide_prefetch.rs -->
```tsx
import { mount, Text } from "nsh";
import {
  createQuery,
  QueryClient,
  QueryClientProvider,
  usePrefetchQuery,
  useQueryClient,
} from "nsh-query";

const client = new QueryClient();

interface Article {
  id: string;
  title: string;
}

function ArticleListItem(props: { id: string }) {
  const client = useQueryClient();

  usePrefetchQuery(() => ({
    queryKey: ["article", props.id],
    queryFn: ({ signal }) =>
      fetch(`https://api.example.com/articles/${props.id}`, { signal }).then(
        (r) => r.json() as Promise<Article>,
      ),
    staleTime: 60_000,
  }));

  const article = createQuery<Article>(() => ({
    queryKey: ["article", props.id],
    queryFn: ({ signal }) =>
      fetch(`https://api.example.com/articles/${props.id}`, { signal }).then(
        (r) => r.json() as Promise<Article>,
      ),
    staleTime: 60_000,
  }));

  return (
    <Text
      role="button"
      onPress={() =>
        void client.prefetchQuery({
          queryKey: ["article-comments", props.id],
          queryFn: ({ signal }) =>
            fetch(`https://api.example.com/articles/${props.id}/comments`, { signal }).then((r) =>
              r.json(),
            ),
        })
      }
    >
      {article.data?.title ?? "Loading..."}
    </Text>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <ArticleListItem id="1" />
  </QueryClientProvider>
));
```
```rust
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{QueryKey, QueryOptions, query_client, use_prefetch_query, use_query_with};

pub fn article_list_item(id: String) -> impl IntoElement {
    let key = QueryKey::new(["article".to_owned(), id.clone()]);
    let comments_key = QueryKey::new(["article-comments".to_owned(), id]);
    use_prefetch_query(
        key.clone(),
        QueryOptions::new().stale_time(Duration::from_secs(60)),
        |_ctx| async { Ok::<String, String>("Loaded article".to_owned()) },
    );

    let article = use_query_with::<String, String, _, _>(
        key,
        QueryOptions::new().stale_time(Duration::from_secs(60)),
        |_ctx| async { Ok("Loaded article".to_owned()) },
    );

    text(move || article.data().unwrap_or_else(|| "Loading...".to_owned())).on_press(move || {
        query_client().prefetch(comments_key.clone(), QueryOptions::new(), |_ctx| async {
            Ok::<Vec<String>, String>(vec!["First comment".to_owned()])
        });
    })
}

#[component]
pub fn ArticleList() -> impl IntoElement {
    article_list_item("1".to_owned())
}
```

## Prefetch hooks

Start loading while a component is mounted, without creating an observer:

- **TSX**: `usePrefetchQuery(options)` and `usePrefetchInfiniteQuery(options)`. Both re-run inside an `effect` whenever the options accessor changes.
- **Rust**: `use_prefetch_query(key, options, fetcher)` and `use_prefetch_infinite_query(key, options, fetch_page)`. Both run once when the component is built.

## Imperative prefetching

Inside press handlers or async workflows:

- **TSX**: `client.prefetchQuery(options)`, `client.prefetchInfiniteQuery(options)`, `client.ensureQueryData(options)`, `client.ensureInfiniteQueryData(options)`.
- **Rust**: `client.prefetch(key, options, fetcher)`, `client.prefetch_infinite_query(key, options, fetch_page)`, `client.ensure_query_data(key, options, fetcher)`, `client.ensure_infinite_query_data(key, options, fetch_page)`.

## Cache lifetime of prefetched entries

Prefetched entries have no observer. They start their `gcTime` / `gc_time` timer immediately (5 minutes by default). If the user opens the target screen before `gcTime` expires, the observer attaches, cancels the GC timer, and uses the cached data. If not, the entry is evicted automatically.

## `prefetch` vs `ensureQueryData`

- `prefetch` / `prefetchQuery` returns nothing (or `Promise<void>` in TSX) and ignores errors.
- `ensureQueryData` / `ensure_query_data` returns cached data immediately if present (in Rust, regardless of staleness; in TSX, it returns cached data immediately and fires a background `prefetchQuery` if `revalidateIfStale` is truthy and data is stale), otherwise fetches and returns `Result<T, FetchQueryError<E>>` (Rust) or `Promise<T>` (TSX).
- In `@tanstack/query-core` 5.107.1 (TSX), `fetchQuery` and `ensureQueryData` are deprecated in favor of `client.query(...)` (pass `staleTime: "static"` to match `ensureQueryData`), and `ensureInfiniteQueryData` is deprecated in favor of `client.infiniteQuery({ ...options, staleTime: "static" })`.

## Next steps

- [Stale time, GC, and refetching](/query/latest/docs/guides/stale-gc-and-refetching/)
- [Pagination and infinite queries](/query/latest/docs/guides/infinite-queries/)
