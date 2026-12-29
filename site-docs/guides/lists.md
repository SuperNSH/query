---
title: Load paginated lists
summary: Fetch infinite feeds page by page, cap memory usage, handle page errors, and keep prior results visible.
kind: guide
---

## Fetch an infinite list

Append pages from a cursor API (an endpoint that returns one page and a token for the next page) with one button to request more.

Place `PagedFeed` in `src/screens/paged-feed.tsx` or `src/screens/paged_feed.rs`.

<!-- sample-pair: examples/docs-tsx/src/guide_infinite.tsx | examples/docs-rust/src/guide_infinite.rs -->
```tsx
import { Text, View } from "nsh";
import { createInfiniteQuery, type InfiniteData } from "nsh-query";

interface FeedPage {
  items: string[];
  nextCursor: number | null;
}

export function PagedFeed() {
  const feed = createInfiniteQuery<FeedPage, Error, InfiniteData<FeedPage, number>, readonly string[], number>(() => ({
    queryKey: ["feed"],
    initialPageParam: 1,
    queryFn: ({ pageParam, signal }) =>
      fetch(`https://api.example.com/feed?page=${pageParam}`, { signal }).then((r) => {
        if (!r.ok) throw new Error(`HTTP ${r.status}`);
        return r.json() as Promise<FeedPage>;
      }),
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
```
```rust
use nsh_core::platform::HttpRequest;
use nsh_core::prelude::*;
use nsh_query::{InfiniteQueryOptions, use_infinite_query};
use serde::Deserialize;

#[derive(Clone, Deserialize)]
pub struct FeedPage {
    pub items: Vec<String>,
    #[serde(rename = "nextCursor")]
    pub next_cursor: Option<u32>,
}

#[component]
pub fn PagedFeed() -> impl IntoElement {
    let feed = use_infinite_query::<u32, FeedPage, String, _, _>(
        "feed",
        InfiniteQueryOptions::new(1_u32, |page: &FeedPage| page.next_cursor).max_pages(5),
        |page, _ctx| async move {
            let url = format!("https://api.example.com/feed?page={page}");
            let res = fetch(HttpRequest::new("GET", &url)).await?;
            if !(200..300).contains(&res.status()) {
                return Err(format!("HTTP {}", res.status()));
            }
            serde_json::from_slice(&res.body).map_err(|e| e.to_string())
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

Loaded items appear above a **Load more** button. While loading another page, the label changes to `Loading more...`, then `End` when no cursor remains. This sample omits first-load and error states.

:::tsx
Wrap your app root in `QueryClientProvider` before calling `createInfiniteQuery`.

Pass `queryKey`, `initialPageParam`, `queryFn`, and `getNextPageParam`. Add `getPreviousPageParam` to scroll backward. See the [TSX API](/query/latest/docs/api/tsx/) for exported names and signatures.
:::

:::rust
Pass `InfiniteQueryOptions::new(initial_param, |page: &T| Option<P>)` and a fetcher taking `(page_param, context)`. Add `.get_previous(|page: &T| Option<P>)` to scroll backward. See the [Rust API](/query/latest/docs/api/rust/) for all options.
:::

## Guard next-page loads

Check two flags before loading the next page: confirm another page exists and no next-page request is already running.

:::tsx
Without this guard, `fetchNextPage()` cancels and restarts the running request (`cancelRefetch` defaults to `true`). Calling it when no cursor remains resolves immediately without a network request.
:::

:::rust
Without this guard, `fetch_next_page()` ignores the call while a page is already loading (the default `RequestPolicy::IgnoreWhileLoading` policy). Calling it when no cursor remains returns immediately.
:::

## Cap memory with a page limit

Loaded pages grow without bound by default. Set a page limit on long feeds to cap memory. Adding a page past the cap drops a page from the opposite end.

:::tsx
Set `maxPages` in your query options. Leave it unset for unbounded growth. See the [TSX API](/query/latest/docs/api/tsx/).
:::

:::rust
Call `.max_pages(n)` on `InfiniteQueryOptions`. The default is unbounded. Call `.unbounded_pages()` to remove an earlier cap. See the [Rust API](/query/latest/docs/api/rust/).
:::

## Reload vs reset a feed

Refetching reloads loaded pages while keeping them visible until new data arrives. Resetting drops all loaded pages and restarts from the first parameter.

:::tsx
Refetching keeps only the first page parameter and computes the rest with `getNextPageParam`.
:::

:::rust
Refetching reloads every page in memory in order using each stored parameter.
:::

> [!NOTE]
> Once a page limit drops page 1, refetching will not bring back the newest items. Reset the feed to start from the top.

## Handle page errors without blocking the list

If loading the next or previous page fails, already loaded pages stay on screen. Check the dedicated error flags to show an inline retry button.

:::tsx
Check `isFetchNextPageError` and `isFetchPreviousPageError` to show a retry action for the failed page. See the [TSX API](/query/latest/docs/api/tsx/).
:::

:::rust
Check `is_fetch_next_page_error()` and `is_fetch_previous_page_error()` to show a retry action for the failed page. See the [Rust API](/query/latest/docs/api/rust/).
:::

## Keep previous page visible in paginated queries

For page-numbered queries instead of infinite feeds, keep the previous page visible while the next loads. See [Keep data fresh](/query/latest/docs/guides/keep-data-fresh/) for the full example.

:::tsx
Pass `placeholderData: keepPreviousData`.
:::

:::rust
Call `.keep_previous_data()` on `QueryOptions`, or use `QueryConfig::placeholder_data(|prev| ...)`.
:::

## What infinite queries support

:::tsx
- Infinite queries support all standard query options, including `staleTime`, `gcTime`, and `enabled`.
- They save and restore with the same persistence APIs as regular queries.

See [Handle offline mode and persistence](/query/latest/docs/guides/persistence/) to keep feeds across restarts.
:::

:::rust
- Pages use a 60-second default `stale_time` and pause while offline.
- `use_infinite_query` has no reactive-key variant, ignores client defaults, and uses a fixed 300-second cache retention.
- `persist_to_storage` never saves infinite queries.

See the [Rust API](/query/latest/docs/api/rust/) for omitted `InfiniteQueryOptions` fields and `QueryClient` infinite query helpers.
:::

## Next steps

- [Load related data](/query/latest/docs/guides/related-data/) to chain dependent queries and prefetch upcoming items.
- [Retry failed requests](/query/latest/docs/guides/errors/) to configure retry policies and handle failures.
