---
title: Load paginated lists
summary: Fetch infinite feeds page by page, cap memory usage, handle page errors, and keep prior results visible.
kind: guide
---

## Fetch an infinite list

Append pages from a cursor API while wiring a single control to request the next page.

Place the `PagedFeed` component in `src/screens/paged-feed.tsx` or `src/screens/paged_feed.rs`.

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

You see loaded items above a button labeled `Load more`. While the next page loads, the label changes to `Loading more...`, then `End` once no cursor remains.

:::tsx
Wrap your app root in `QueryClientProvider` before calling `createInfiniteQuery`.

Pass `queryKey`, `initialPageParam`, `queryFn` (receiving `pageParam`, `direction`, and `signal`), and `getNextPageParam`. Add `getPreviousPageParam` for bidirectional scrolling. See the [TanStack Query v5 docs](https://tanstack.com/query/v5/docs/framework/react/guides/infinite-queries) for all options, or the [TSX API reference](/query/latest/docs/api/tsx/) for exported names.
:::

:::rust
Pass `InfiniteQueryOptions::new(initial_param, |page: &T| Option<P>)` and a fetcher taking `(page_param, context)`. Add `.get_previous(|page: &T| Option<P>)` for bidirectional scrolling. Check the [Rust API reference](/query/latest/docs/api/rust/) for all options.
:::

## Guard next-page loads

Check both state flags before requesting another page: confirm a next page exists and no next-page request is already running.

:::tsx
Without this guard, calling `fetchNextPage()` while a fetch is already running cancels and restarts the in-flight request (`cancelRefetch` defaults to `true`). Calling it when no next page parameter remains resolves immediately without starting a network request.
:::

:::rust
Without this guard, calling `fetch_next_page()` while a page is already loading is ignored (`RequestPolicy::IgnoreWhileLoading`). Calling it when no next page parameter remains returns immediately without fetching.
:::

## Cap memory with a page limit

Loaded pages grow without bound by default. Set a page limit on long feeds to cap memory. Adding a page past the cap drops a page from the opposite end.

:::tsx
Pass `maxPages` in your query options. Leave it unset for unbounded growth.
:::

:::rust
Call `.max_pages(n)` on `InfiniteQueryOptions`. The default is unbounded, overriding the core 50-page limit. Call `.unbounded_pages()` to remove an earlier cap.
:::

## Reload vs reset a feed

Refetching reloads loaded pages while existing pages stay visible until the new ones finish. Resetting drops all loaded pages and starts over from the initial parameter.

:::rust
Refetching reloads every page currently in memory in order using each stored page parameter.
:::

:::tsx
Refetching keeps only the first stored page parameter and recomputes the remaining parameters with `getNextPageParam` from the freshly fetched pages.
:::

> [!NOTE]
> Once a page limit trims page 1, refetching will not bring back the newest items. Reset the feed when you want to restart from the top.

## Handle page errors without blocking the list

When a next-page or previous-page load fails, already loaded pages remain on screen. Check the dedicated error flags to display an inline retry button instead of replacing the whole list.

:::tsx
Check `isFetchNextPageError` for next-page failures and `isFetchPreviousPageError` for previous-page failures.
:::

:::rust
Check `is_fetch_next_page_error()` for next-page failures and `is_fetch_previous_page_error()` for previous-page failures.
:::

## Keep previous page visible in paginated queries

For page-numbered queries instead of infinite feeds, keep the previous page visible while the next loads using placeholder data. See [Keep data fresh](/query/latest/docs/guides/keep-data-fresh/) for the placeholder data pattern applied to an item view.

:::tsx
Pass `placeholderData: keepPreviousData`.
:::

:::rust
Pass `.placeholder_data(keep_previous_data)` on `QueryOptions`.
:::

## Platform caveats

:::rust
- Stale pages older than the 60-second default `stale_time` reload on remount, return from background, and reconnect. Page loads pause while offline.
- `use_infinite_query` has no reactive-key variant and ignores client default options.
- `InfiniteQueryOptions` has no `gc_time`, `enabled`, `refetch_interval`, `initial_data`, `placeholder_data`, or `persist`.
- Infinite entries use a fixed 300-second retention timer in the client.
- `persist_to_storage` never persists infinite queries.
- `QueryClient::fetch_infinite_query` and `QueryClient::infinite_query` always reload all pages. `QueryClient::ensure_infinite_query_data` skips starting a fetch when pages are cached, but still waits for any in-flight fetch and returns `Err` if the last fetch failed even when pages are cached.
:::

:::tsx
Infinite queries support the full observer options, including `staleTime`, `gcTime`, and `enabled`, and dehydrate like regular queries. See [Handle offline mode and persistence](/query/latest/docs/guides/persistence/) to save feeds across restarts.
:::

## Next steps

- [Load related data](/query/latest/docs/guides/related-data/) to chain dependent queries and prefetch upcoming items.
- [Retries and errors](/query/latest/docs/guides/errors/) to configure retry policies and handle failures.
