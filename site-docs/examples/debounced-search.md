---
title: Search with Debounce and Cancellation
summary: Complete runnable search screen with debounced input, conditional fetching, previous results, and cancellation.
---

Replace `https://api.example.com` with your API base URL. The TSX screen expects:

- `GET /search?q=<term>` → `SearchResult[]` (`[{ "id": "1", "title": "Result" }]`)

Source files: `examples/docs-tsx/src/debounced_search.tsx` and `examples/docs-rust/src/debounced_search.rs`.

<!-- sample-pair: examples/docs-tsx/src/debounced_search.tsx | examples/docs-rust/src/debounced_search.rs -->
```tsx
import { cleanup, effect, mount, signal, Text, View } from "nsh";
import { Input } from "nsh/base";
import {
  createQuery,
  keepPreviousData,
  QueryClient,
  QueryClientProvider,
  skipToken,
} from "nsh-query";

interface SearchResult {
  id: string;
  title: string;
}

const API = "https://api.example.com";
const queryClient = new QueryClient();

function DebouncedSearch() {
  const input = signal("");
  const debounced = signal("");

  effect(() => {
    const term = input().trim();
    const timer = setTimeout(() => debounced.set(term), 250);
    cleanup(() => clearTimeout(timer));
  });

  const results = createQuery<SearchResult[], Error>(() => ({
    queryKey: ["search", debounced()],
    queryFn: debounced()
      ? async ({ signal }) => {
          const url = `${API}/search?q=${encodeURIComponent(debounced())}`;
          const res = await fetch(url, { signal });
          if (!res.ok) throw new Error(`HTTP ${res.status}`);
          return res.json() as Promise<SearchResult[]>;
        }
      : skipToken,
    placeholderData: keepPreviousData,
    staleTime: 30_000,
  }));

  return (
    <View class="flex-1 gap-3 p-4">
      <Input
        accessibilityLabel="Search"
        placeholder="Search..."
        value={input()}
        onChange={(event) => input.set(event.value)}
      />
      <Text>
        {!debounced()
          ? "Type to search"
          : results.isPending
            ? "Searching..."
            : results.isError
              ? `Error: ${results.error.message}`
              : results.isPlaceholderData
                ? "Updating results..."
                : `${results.data.length} results`}
      </Text>
      {results.data?.map((item) => (
        <Text>{item.title}</Text>
      ))}
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={queryClient}>
    <DebouncedSearch />
  </QueryClientProvider>
));
```
```rust
use std::time::Duration;

use nsh_core::element::input;
use nsh_core::prelude::*;
use nsh_query::{QueryKey, QueryOptions, use_query_by};

#[component]
pub fn DebouncedSearch() -> impl IntoElement {
    let query = signal(String::new());
    let debounced = signal(String::new());
    let pending_timer: Stored<Option<Spawned<()>>> = stored(None);

    effect(move || {
        let term = query.get().trim().to_owned();
        if let Some(prev) = pending_timer.with(|slot| slot.take()) {
            prev.cancel();
        }
        let handle = set_timeout(Duration::from_millis(250), move || {
            debounced.set(term);
        });
        pending_timer.with(|slot| *slot = Some(handle));
    });

    let results = use_query_by::<Vec<String>, String, _, _, _>(
        move || QueryKey::new(["search".to_owned(), debounced.get()]),
        QueryOptions::new()
            .stale_time(Duration::from_secs(30))
            .keep_previous_data()
            .enabled(move || !debounced.get().is_empty()),
        |ctx| async move {
            timer(Duration::from_millis(20)).await;
            if ctx.signal.is_cancelled() {
                return Err("cancelled".to_owned());
            }
            let term = ctx.key.parts().get(1).map_or("", |part| part.as_ref());
            Ok(vec![format!("Result for {term}")])
        },
    );

    view()
        .gap_2()
        .p_4()
        .child(
            input()
                .test_id("search")
                .placeholder("Search...")
                .value(query)
                .on_change(move |value: &str| query.set(value.to_owned())),
        )
        .child(text(move || {
            if debounced.get().is_empty() {
                "Type to search".to_owned()
            } else if results.is_placeholder_data() {
                "Updating results...".to_owned()
            } else if let Some(err) = results.error() {
                format!("Error: {err}")
            } else {
                results.with(|items| match items {
                    None => "Searching...".to_owned(),
                    Some(list) => list.join(", "),
                })
            }
        }))
}
```

## What to notice

- **Debounce before the query key**: keep raw `input` separate from `debounced` so keystrokes do not create throwaway cache entries.
- **Clean up pending timers**: TSX clears its timeout inside `cleanup(...)`; Rust stores the previous `Spawned<()>` handle and cancels it on every new keystroke.
- **Skip empty searches**: TSX uses `skipToken`; Rust uses `.enabled(move || !debounced.get().is_empty())`.
- **Smooth transitions**: `placeholderData: keepPreviousData` (TSX) and `.keep_previous_data()` (Rust) display the previous search results with `isPlaceholderData` / `is_placeholder_data()` set to `true` while the new query loads.
- **Cancellation**: TSX passes `signal` to `fetch`, and switching query keys aborts the previous query once unobserved. In Rust, changing the key does **not** abort the old request automatically — check `ctx.signal.is_cancelled()` in the fetcher and call `client.cancel_queries(old_key)` if you want to cancel superseded searches explicitly.

## Next steps

- [Query functions, errors, and cancellation](/query/latest/docs/guides/query-functions/)
- [Placeholder and initial data](/query/latest/docs/guides/placeholder-and-initial-data/)
