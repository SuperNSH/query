---
title: Load paginated lists
summary: Load a long list page by page, limit how much stays in memory, and recover from a failed page.
kind: guide
---

Load a long list one page at a time, and add each new page below the last one.

## Load more items

Many servers send a long list in pages. Each page comes with a **cursor**, a value you send back to get the next page. An infinite query stores the pages together and remembers the next cursor.

Put this sample in `src/paged_feed.tsx` or `src/paged_feed.rs`.

<!-- sample-pair: examples/docs-tsx/src/paged_feed.tsx | examples/docs-rust/src/paged_feed.rs -->
```tsx
import { Text, View } from "nsh";
import { createInfiniteQuery, type InfiniteData } from "nsh-query";

interface FeedPage {
  items: string[];
  nextCursor: number | null;
}

export function createFeed() {
  return createInfiniteQuery<FeedPage, Error, InfiniteData<FeedPage, number>, readonly string[], number>(() => ({
    queryKey: ["feed"],
    initialPageParam: 1,
    queryFn: async ({ pageParam, signal }) => {
      const res = await fetch(`https://api.example.com/feed?page=${pageParam}`, { signal });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      return res.json() as Promise<FeedPage>;
    },
    getNextPageParam: (lastPage) => lastPage.nextCursor ?? undefined,
    maxPages: 5,
  }));
}

export function PagedFeed() {
  const feed = createFeed();
  const loadMore = () => {
    if (feed.hasNextPage && !feed.isFetchingNextPage) void feed.fetchNextPage();
  };
  return (
    <View class="gap-2">
      {feed.data?.pages.flatMap((page) => page.items).map((item) => (
        <Text>{item}</Text>
      ))}
      <Text role="button" onPress={loadMore}>
        {feed.isFetchingNextPage ? "Loading more..." : feed.hasNextPage ? "Load more" : "End"}
      </Text>
    </View>
  );
}
```

```rust
use nsh_core::prelude::*;
use nsh_query::{InfiniteQuery, InfiniteQueryOptions, use_infinite_query};
use serde::Deserialize;

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeedPage {
    pub items: Vec<String>,
    pub next_cursor: Option<u32>,
}

pub fn use_feed() -> InfiniteQuery<u32, FeedPage, String> {
    use_infinite_query(
        "feed",
        InfiniteQueryOptions::new(1_u32, |page: &FeedPage| page.next_cursor).max_pages(5),
        |page, _ctx| async move {
            let res = fetch(format!("https://api.example.com/feed?page={page}")).await?;
            if !res.ok() {
                return Err(format!("HTTP {}", res.status()));
            }
            serde_json::from_slice(&res.body).map_err(|err| err.to_string())
        },
    )
}

#[component]
pub fn PagedFeed() -> impl IntoElement {
    let feed = use_feed();
    view()
        .child(text(move || {
            let pages = feed.pages();
            let items: Vec<_> = pages.iter().flat_map(|page| page.items.clone()).collect();
            items.join(", ")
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
            .on_press(move || feed.fetch_next_page()),
        )
}
```

The items appear above a **Load more** button. The button says `Loading more...` while a page loads, and `End` when the server sends no next cursor. To keep the sample short, it does not show the first load or its errors.

The sample keeps at most five pages in memory. When page six arrives, page one is dropped. Without this option there is no limit.

:::tsx
The button also says `End` until the first page arrives, because there is no next page yet.

Check `hasNextPage` and `isFetchingNextPage` before you call `fetchNextPage()`, as the sample does. A second call while a page is loading cancels the first request and starts it again.

To load earlier pages as well, add `getPreviousPageParam` and call `fetchPreviousPage()`. If you set `maxPages`, you need this to bring back dropped pages.
:::

:::rust
The button also says `Loading more...` while the first page loads.

You can call `fetch_next_page()` at any time. The call does nothing while the next page is loading, during a reload, or when there are no more pages. It cancels a running load of the previous page.

To load earlier pages as well, add `.get_previous(...)` and call `fetch_previous_page()`. If you set `max_pages`, you need this to bring back dropped pages.

After `max_pages` drops a page, call `refetch()` before `fetch_previous_page()`. Until then, the list does not know about the dropped page.
:::

## Reload, start over, or retry a page

If one page fails, the pages you already have stay on screen. Offer a button that asks for the failed page again.

Put `FeedActions` in `src/feed_actions.tsx` or `src/feed_actions.rs`. It uses the same key as the list, so both share the same pages.

<!-- sample-pair: examples/docs-tsx/src/feed_actions.tsx | examples/docs-rust/src/feed_actions.rs -->
```tsx
import { Text, View } from "nsh";
import { useQueryClient } from "nsh-query";
import { createFeed } from "./paged_feed";

export function FeedActions() {
  const client = useQueryClient();
  const feed = createFeed();
  return (
    <View class="gap-2">
      <Text role="button" onPress={() => void feed.refetch()}>
        Reload
      </Text>
      <Text role="button" onPress={() => void client.resetQueries({ queryKey: ["feed"] })}>
        Start over
      </Text>
      {feed.isFetchNextPageError ? (
        <Text role="button" onPress={() => void feed.fetchNextPage()}>
          Page failed. Try again
        </Text>
      ) : null}
    </View>
  );
}
```

```rust
use nsh_core::prelude::*;

use crate::paged_feed::use_feed;

#[component]
pub fn FeedActions() -> impl IntoElement {
    let feed = use_feed();
    view()
        .child(text("Reload").on_press(move || feed.refetch()))
        .child(text("Start over").on_press(move || feed.reset()))
        .child(when(
            move || feed.is_fetch_next_page_error(),
            move || text("Page failed. Try again").on_press(move || feed.fetch_next_page()),
        ))
}
```

- **Reload** asks for every loaded page again. The old items stay on screen until the new ones arrive.
- **Start over** removes all pages and loads the first one.
- **Page failed. Try again** appears only after a page fails. It asks for the same page again.

> [!NOTE]
> If the page limit has dropped page one, **Reload** does not bring it back. Use **Start over** to see the newest items.

A failed page is retried three times before the error shows, like any other query. See [Retry failed requests](/query/latest/docs/guides/errors/).

:::tsx
**Reload** keeps the first cursor and reads the next ones from the new pages. The list stays correct if items were added or removed.

Infinite queries accept the same options as other queries. They are also saved to storage in the same way.
:::

:::rust
**Reload** uses the cursors it already has, one page after another.

Infinite queries differ from other queries in a few ways:

- The key cannot change while the screen is open. The next sample shows what to do instead.
- Unused pages stay in memory for 5 minutes, and you cannot change this time.
- Defaults that you set on the client do not apply.
- Pages are never saved to storage.
- Some options do not exist, such as `enabled` and `refetch_interval`. The [Rust API](/query/latest/docs/api/rust/) lists the ones that do.

To change the key, for example for a new topic, build the list again. Put `FilteredFeed` in `src/filtered_feed.rs`:

<!-- sample: examples/docs-rust/src/filtered_feed.rs -->
```rust
use nsh_core::prelude::*;
use nsh_query::{InfiniteQueryOptions, QueryKey, use_infinite_query};

use crate::paged_feed::FeedPage;

fn feed_for(topic: String) -> impl IntoElement {
    let feed = use_infinite_query::<u32, FeedPage, String, _, _>(
        QueryKey::from(["feed", topic.as_str()]),
        InfiniteQueryOptions::new(1_u32, |page: &FeedPage| page.next_cursor),
        move |page, _ctx| {
            let url = format!("https://api.example.com/feed?topic={topic}&page={page}");
            async move {
                let res = fetch(url).await?;
                if !res.ok() {
                    return Err(format!("HTTP {}", res.status()));
                }
                serde_json::from_slice(&res.body).map_err(|err| err.to_string())
            }
        },
    );
    text(move || {
        let pages = feed.pages();
        let items: Vec<_> = pages.iter().flat_map(|page| page.items.clone()).collect();
        items.join(", ")
    })
}

#[component]
pub fn FilteredFeed() -> impl IntoElement {
    let topic = signal("news".to_owned());
    view()
        .child(text("Show sports").on_press(move || topic.set("sports".to_owned())))
        .child(dynamic(move || {
            let topic = topic.get();
            untracked(|| feed_for(topic))
        }))
}
```

`dynamic` builds its content again when `topic` changes. Pressing **Show sports** replaces the news items with sports items. `untracked` makes sure that nothing else causes a rebuild.
:::

## Choose between a growing list and single pages

An infinite query fits a feed that grows as the user scrolls. For numbered pages, where the user sees one page at a time, use a normal query. Put the page number in its key.

[Keep data fresh](/query/latest/docs/guides/keep-data-fresh/) shows how to keep the old page visible while the next one loads.

See the [TSX API](/query/latest/docs/api/tsx/) and [Rust API](/query/latest/docs/api/rust/) for every option of an infinite query.

## Next steps

- [Load related data](/query/latest/docs/guides/related-data/)
- [Retry failed requests](/query/latest/docs/guides/errors/)
- [Keep data fresh](/query/latest/docs/guides/keep-data-fresh/)
