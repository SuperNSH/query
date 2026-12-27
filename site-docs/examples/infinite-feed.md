---
title: Infinite Feed
summary: Complete runnable cursor-paginated feed with load-more, refresh, error handling, and maxPages.
---

Replace `https://api.example.com` with your API base URL. The TSX screen expects:

- `GET /feed` and `GET /feed?cursor=<nextCursor>` → `{ "items": [{ "id": "1", "title": "Post 1" }], "nextCursor": "page-2" | null }`

Source files: `examples/docs-tsx/src/infinite_feed.tsx` and `examples/docs-rust/src/infinite_feed.rs`.

<!-- sample-pair: examples/docs-tsx/src/infinite_feed.tsx | examples/docs-rust/src/infinite_feed.rs -->
```tsx
import { mount, Text, View } from "nsh";
import {
  createInfiniteQuery,
  type InfiniteData,
  QueryClient,
  QueryClientProvider,
  useQueryClient,
} from "nsh-query";

interface Post {
  id: string;
  title: string;
}

interface FeedPage {
  items: Post[];
  nextCursor: string | null;
}

const API = "https://api.example.com";
const queryClient = new QueryClient();

function InfiniteFeed() {
  const client = useQueryClient();
  const feed = createInfiniteQuery<
    FeedPage,
    Error,
    InfiniteData<FeedPage, string | null>,
    readonly string[],
    string | null
  >(() => ({
    queryKey: ["feed"],
    initialPageParam: null,
    queryFn: async ({ pageParam, signal }) => {
      const url = pageParam
        ? `${API}/feed?cursor=${encodeURIComponent(pageParam)}`
        : `${API}/feed`;
      const res = await fetch(url, { signal });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      return res.json() as Promise<FeedPage>;
    },
    getNextPageParam: (lastPage) => lastPage.nextCursor ?? undefined,
    maxPages: 5,
  }));

  const items = () => feed.data?.pages.flatMap((page) => page.items) ?? [];

  return (
    <View class="flex-1 gap-3 p-4">
      <View class="flex-row gap-3">
        <Text role="button" testID="refresh-feed" onPress={() => void client.resetQueries({ queryKey: ["feed"] })}>
          Refresh
        </Text>
        <Text>{feed.isRefetching ? "Refreshing..." : `${items().length} posts`}</Text>
      </View>
      <Text>
        {feed.isPending
          ? "Loading feed..."
          : feed.isError && items().length === 0
            ? `Failed: ${feed.error.message}`
            : ""}
      </Text>
      {items().map((post) => (
        <Text>{post.title}</Text>
      ))}
      <Text>{feed.isFetchNextPageError ? `Next page failed: ${feed.error?.message}` : ""}</Text>
      <Text
        role="button"
        testID="load-more"
        onPress={() => {
          if (feed.hasNextPage && !feed.isFetchingNextPage) {
            void feed.fetchNextPage();
          }
        }}
      >
        {feed.isFetchingNextPage
          ? "Loading more..."
          : feed.hasNextPage
            ? "Load more"
            : "End of feed"}
      </Text>
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={queryClient}>
    <InfiniteFeed />
  </QueryClientProvider>
));
```
```rust
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{InfiniteQueryOptions, use_infinite_query};

#[derive(Clone)]
pub struct Post {
    pub id: String,
    pub title: String,
}

#[derive(Clone)]
pub struct FeedPage {
    pub items: Vec<Post>,
    pub next_cursor: Option<u32>,
}

async fn load_feed_page(page: u32) -> Result<FeedPage, String> {
    timer(Duration::from_millis(20)).await;
    Ok(FeedPage {
        items: vec![Post {
            id: page.to_string(),
            title: format!("Post {page}"),
        }],
        next_cursor: (page < 3).then_some(page + 1),
    })
}

#[component]
pub fn InfiniteFeed() -> impl IntoElement {
    let feed = use_infinite_query::<u32, FeedPage, String, _, _>(
        "feed",
        InfiniteQueryOptions::new(1_u32, |page: &FeedPage| page.next_cursor).max_pages(5),
        |page, _ctx| load_feed_page(page),
    );

    view()
        .gap_3()
        .p_4()
        .child(text("Refresh").on_press(move || feed.refetch()))
        .child(text(move || {
            if feed.is_pending() {
                "Loading feed...".to_owned()
            } else {
                feed.pages()
                    .iter()
                    .flat_map(|page| page.items.iter().map(|post| post.title.clone()))
                    .collect::<Vec<_>>()
                    .join(", ")
            }
        }))
        .child(text(move || match feed.error() {
            Some(err) if feed.is_fetch_next_page_error() => {
                format!("Next page failed: {err}")
            }
            Some(err) => format!("Refresh failed: {err}"),
            None => String::new(),
        }))
        .child(
            text(move || {
                if feed.is_fetching_next_page() {
                    "Loading more..."
                } else if feed.has_next_page() {
                    "Load more"
                } else {
                    "End of feed"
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

## What to notice

- **Guard against duplicate loads**: check `hasNextPage && !isFetchingNextPage` before calling `fetchNextPage` / `fetch_next_page`.
- **Cap memory**: `maxPages: 5` / `.max_pages(5)` drops the oldest page when a 6th page arrives. Without it, both TSX and Rust grow unbounded.
- **Non-blocking next-page error**: `isFetchNextPageError` / `is_fetch_next_page_error()` shows the failure next to the button while keeping already loaded posts visible.
- **Refresh vs reset**: `refetch()` reloads every loaded page in order using each page's stored param. In Rust, once `max_pages` trims page 1, `refetch()` reloads only the remaining stored `page_params()` and will **not** bring back the newest posts — call `reset()` to drop back to page 1.
- **Rust automatic refresh limits**: Rust infinite queries do not refresh on focus, reconnect, or remount when pages already exist, and they do not pause offline.

## Next steps

- [Pagination and infinite queries](/query/latest/docs/guides/infinite-queries/)
- [Prefetching](/query/latest/docs/guides/prefetching/)
