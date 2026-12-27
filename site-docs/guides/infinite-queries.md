---
title: Pagination and Infinite Queries
summary: Load cursor or page-based lists in both directions, cap memory with maxPages, and handle refetches.
---

<!-- sample-pair: examples/docs-tsx/src/guide_infinite.tsx | examples/docs-rust/src/guide_infinite.rs -->
```tsx
import { mount, Text, View } from "nsh";
import {
  createInfiniteQuery,
  type InfiniteData,
  QueryClient,
  QueryClientProvider,
} from "nsh-query";

const client = new QueryClient();

interface FeedPage {
  items: string[];
  nextCursor: number | null;
}

function PagedFeed() {
  const feed = createInfiniteQuery<FeedPage, Error, InfiniteData<FeedPage, number>, readonly string[], number>(() => ({
    queryKey: ["feed"],
    initialPageParam: 1,
    queryFn: ({ pageParam, signal }) =>
      fetch(`https://api.example.com/feed?page=${pageParam}`, { signal }).then(
        (r) => r.json() as Promise<FeedPage>,
      ),
    getNextPageParam: (lastPage) => lastPage.nextCursor ?? undefined,
    maxPages: 5,
  }));

  return (
    <View class="gap-2">
      {feed.data?.pages.flatMap((page) => page.items).map((item) => (
        <Text>{item}</Text>
      ))}
      <Text
        role="button"
        onPress={() => {
          if (feed.hasNextPage && !feed.isFetchingNextPage) {
            void feed.fetchNextPage();
          }
        }}
      >
        {feed.isFetchingNextPage ? "Loading more..." : feed.hasNextPage ? "Load more" : "End"}
      </Text>
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <PagedFeed />
  </QueryClientProvider>
));
```
```rust
use nsh_core::prelude::*;
use nsh_query::{InfiniteQueryOptions, use_infinite_query};

#[derive(Clone)]
pub struct FeedPage {
    pub items: Vec<String>,
    pub next_cursor: Option<u32>,
}

#[component]
pub fn PagedFeed() -> impl IntoElement {
    let feed = use_infinite_query::<u32, FeedPage, String, _, _>(
        "feed",
        InfiniteQueryOptions::new(1_u32, |page: &FeedPage| page.next_cursor).max_pages(5),
        |page, _ctx| async move {
            Ok(FeedPage {
                items: vec![format!("Item {page}")],
                next_cursor: (page < 3).then_some(page + 1),
            })
        },
    );

    view()
        .gap_2()
        .child(text(move || {
            feed.pages()
                .iter()
                .flat_map(|page| page.items.clone())
                .collect::<Vec<_>>()
                .join(", ")
        }))
        .child(
            text(move || {
                if feed.is_fetching_next_page() {
                    "Loading more..."
                } else if feed.has_next_page() {
                    "Load more"
                } else {
                    "End"
                }
            })
            .on_press(move || {
                if feed.has_next_page() && !feed.is_fetching_next_page() {
                    feed.fetch_next_page();
                }
            }),
        )
}
```

## Required options

- **TSX**: `queryKey`, `initialPageParam`, `queryFn: ({ pageParam, direction, signal }) => ...`, and `getNextPageParam: (lastPage, allPages, lastPageParam, allPageParams) => nextParam | undefined`.
- **Rust**: `InfiniteQueryOptions::new(initial_param, |page: &T| Option<P>)` and fetcher `|page_param: P, context: QueryContext| async { ... }`. Add `.get_previous(|page: &T| Option<P>)` for bidirectional scrolling.

## Page limits (`maxPages`)

Both TSX and Rust are **unbounded by default**. In Rust, `nsh-query` explicitly clears `gpui-query` core's default 50-page limit.

To cap memory on long feeds, set `maxPages` (TSX) or `.max_pages(n)` (Rust). Adding a page past the cap drops a page from the opposite end. In Rust, `.unbounded_pages()` removes an earlier limit.

## Refetch vs reset (Rust)

- `feed.refetch()` reloads every currently loaded page in order, using each page's stored param from `page_params()`, keeping existing pages on screen until the new pages finish. Once `max_pages` trims page 1, `refetch()` reloads only the remaining stored `page_params()` and will **not** bring back the newest posts.
- `feed.reset()` drops all loaded pages and starts over from `initial`.

## Error flags

When a next-page or previous-page load fails, already loaded pages stay on screen:

- `isFetchNextPageError` / `is_fetch_next_page_error()` is `true` only when the next-page fetch failed.
- `isFetchPreviousPageError` / `is_fetch_previous_page_error()` is `true` only when the previous-page fetch failed.

## Rust-specific limits on infinite queries

- `InfiniteQueryOptions` has no `stale_time`, `gc_time`, `enabled`, `refetch_on_mount`, `refetch_interval`, `initial_data`, `placeholder_data`, or `persist`.
- Rust infinite queries do not refresh on focus, reconnect, or remount when pages already exist, and they do not pause offline.
- Infinite entries are cached in the client with a fixed `gc` of 300 seconds and `CachePolicy::NoCache`.
- Infinite queries are never persisted by `persist_to_storage` in Rust.
- `QueryClient::fetch_infinite_query` and `QueryClient::infinite_query` always reload all pages. Use `QueryClient::ensure_infinite_query_data` to reuse cached pages when present.

## Next steps

- [Infinite feed example](/query/latest/docs/examples/infinite-feed/)
- [Prefetching](/query/latest/docs/guides/prefetching/)
- [Placeholder and initial data](/query/latest/docs/guides/placeholder-and-initial-data/)
