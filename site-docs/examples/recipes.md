---
title: More Examples
summary: Complete runnable examples: infinite feed, debounced search, offline-first notes, and auth token refresh.
---

## Infinite feed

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

export function InfiniteFeed() {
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
        <Text role="button" testID="refresh-feed" onPress={() => void feed.refetch()}>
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

export function mountInfiniteFeed() {
  mount(() => (
    <QueryClientProvider client={queryClient}>
      <InfiniteFeed />
    </QueryClientProvider>
  ));
}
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

### What to notice

- **Guard against duplicate loads**: check `hasNextPage && !isFetchingNextPage` before calling `fetchNextPage` / `fetch_next_page`.
- **Cap memory**: `maxPages: 5` / `.max_pages(5)` drops the oldest page when a 6th page arrives. Without it, both TSX and Rust grow unbounded.
- **Non-blocking next-page error**: `isFetchNextPageError` / `is_fetch_next_page_error()` shows the failure next to the button while keeping already loaded posts visible.
- **Refresh vs reset**: `refetch()` reloads every loaded page in order using each page's stored param. In Rust, once `max_pages` trims page 1, `refetch()` reloads only the remaining stored `page_params()` and will **not** bring back the newest posts — call `reset()` to drop back to page 1.
- **Automatic refresh in Rust**: stale pages (older than `stale_time`, 60 seconds by default) reload on remount, on return from the background, and on reconnect. Page loads pause while offline.

---

## Debounced search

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

export function DebouncedSearch() {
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

export function mountDebouncedSearch() {
  mount(() => (
    <QueryClientProvider client={queryClient}>
      <DebouncedSearch />
    </QueryClientProvider>
  ));
}
```
```rust
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{QueryKey, QueryOptions, use_query_by};

pub fn debounced_search(input: Signal<String>) -> impl IntoElement {
    let debounced = signal(String::new());
    let pending_timer: Stored<Option<Spawned<()>>> = stored(None);

    effect(move || {
        let term = input.get().trim().to_owned();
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

    view().gap_2().p_4().child(text(move || {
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

### What to notice

- **Debounce before the query key**: keep raw `input` separate from `debounced` so keystrokes do not create throwaway cache entries.
- **Clean up pending timers**: TSX clears its timeout inside `cleanup(...)`; Rust stores the previous `Spawned<()>` handle and cancels it on every new keystroke.
- **Skip empty searches**: TSX uses `skipToken`; Rust uses `.enabled(move || !debounced.get().is_empty())`.
- **Smooth transitions**: `placeholderData: keepPreviousData` (TSX) and `.keep_previous_data()` (Rust) display the previous search results with `isPlaceholderData` / `is_placeholder_data()` set to `true` while the new query loads.
- **Cancellation**: TSX passes `signal` to `fetch`, and switching query keys aborts the previous query once unobserved. In Rust, changing the key does **not** abort the old request automatically — check `ctx.signal.is_cancelled()` in the fetcher and call `client.cancel_queries(old_key)` if you want to cancel superseded searches explicitly.

---

## Offline-first notes

> [!NOTE]
> In Rust, unsent paused mutations do **not** survive app restarts — only queries opted in with `QueryConfig::persist()` are saved to storage.

Replace `https://api.example.com` with your API base URL. The TSX screen expects:

- `GET /notes` → `Note[]` (`[{ "id": "1", "body": "Initial note" }]`)
- `POST /notes` with `{ "body": string }` → `Note`

Source files: `examples/docs-tsx/src/offline_notes.tsx` and `examples/docs-rust/src/offline_notes.rs`.

<!-- sample-pair: examples/docs-tsx/src/offline_notes.tsx | examples/docs-rust/src/offline_notes.rs -->
```tsx
import { mount, signal, Text, View } from "nsh";
import { Input } from "nsh/base";
import {
  createMutation,
  createQuery,
  createStoragePersister,
  onlineManager,
  PersistQueryClientProvider,
  QueryClient,
  useIsRestoring,
  useQueryClient,
} from "nsh-query";

interface Note {
  id: string;
  body: string;
}

const API = "https://api.example.com";
const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      gcTime: 1000 * 60 * 60 * 24,
      staleTime: 60_000,
      networkMode: "offlineFirst",
    },
    mutations: {
      networkMode: "online",
      retry: 2,
    },
  },
});

async function addNoteRequest(body: string): Promise<Note> {
  const res = await fetch(`${API}/notes`, {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify({ body }),
  });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.json() as Promise<Note>;
}

queryClient.setMutationDefaults(["notes", "add"], {
  mutationFn: addNoteRequest,
  onSettled: () => void queryClient.invalidateQueries({ queryKey: ["notes"] }),
});

const persister = createStoragePersister({
  key: "notes-cache",
  throttleTime: 500,
});

export function OfflineNotes() {
  const client = useQueryClient();
  const isRestoring = useIsRestoring();
  const offline = signal(false);
  const draft = signal("");

  const notes = createQuery<Note[], Error>(() => ({
    queryKey: ["notes"],
    queryFn: async ({ signal }) => {
      const res = await fetch(`${API}/notes`, { signal });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      return res.json() as Promise<Note[]>;
    },
  }));

  const addNote = createMutation<Note, Error, string, { previous?: Note[] }>(() => ({
    mutationKey: ["notes", "add"],
    mutationFn: addNoteRequest,
    onMutate: async (body) => {
      await client.cancelQueries({ queryKey: ["notes"] });
      const previous = client.getQueryData<Note[]>(["notes"]);
      client.setQueryData<Note[]>(["notes"], (old) => [
        { id: `local-${Date.now()}`, body },
        ...(old ?? []),
      ]);
      draft.set("");
      return { previous };
    },
    onError: (_err, _body, context) => {
      if (context?.previous) client.setQueryData(["notes"], context.previous);
    },
    onSettled: () => void client.invalidateQueries({ queryKey: ["notes"] }),
  }));

  const toggleOnline = () => {
    const nextOffline = !offline();
    offline.set(nextOffline);
    onlineManager.setOnline(!nextOffline);
    if (!nextOffline) void client.resumePausedMutations();
  };

  return (
    <View class="flex-1 gap-3 p-4">
      <View class="flex-row gap-3">
        <Text role="button" testID="toggle-online" onPress={toggleOnline}>
          {offline() ? "Go online" : "Go offline"}
        </Text>
        <Text>{addNote.isPaused ? "Queued offline" : isRestoring() ? "Restoring..." : "Ready"}</Text>
      </View>
      <View class="flex-row gap-2">
        <Input
          testID="note-input"
          accessibilityLabel="New note"
          placeholder="Write a note"
          value={draft()}
          onChange={(event) => draft.set(event.value)}
        />
        <Text
          role="button"
          testID="save-note"
          onPress={() => {
            const body = draft().trim();
            if (body) addNote.mutate(body);
          }}
        >
          Save
        </Text>
      </View>
      {notes.data?.map((note) => (
        <Text>{note.body}</Text>
      ))}
    </View>
  );
}

export function OfflineNotesApp() {
  return (
    <PersistQueryClientProvider
      client={queryClient}
      persistOptions={{
        persister,
        maxAge: 1000 * 60 * 60 * 24,
        buster: "v1",
      }}
      onSuccess={() => void queryClient.resumePausedMutations()}
    >
      <OfflineNotes />
    </PersistQueryClientProvider>
  );
}

export function mountOfflineNotes() {
  mount(() => <OfflineNotesApp />);
}
```
```rust
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{
    HydrateOptions, MutationOptions, NetworkMode, PersistOptions, QueryConfig, QueryOptions,
    online_manager, persist_to_storage_with, query_client, restore_from_storage_with,
    use_mutation_with, use_query_config,
};
use serde::{Deserialize, Serialize};

const NOTES_CACHE_KEY: &str = "notes-cache";

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Note {
    pub id: String,
    pub body: String,
}

#[component]
pub fn OfflineNotes() -> impl IntoElement {
    let client = query_client();
    let offline = signal(false);

    let persist_opts = PersistOptions::new()
        .max_age(Duration::from_secs(24 * 60 * 60))
        .buster("v1");
    // Unsent paused mutations are not restored across restarts in Rust.
    let _ = restore_from_storage_with(
        &client,
        NOTES_CACHE_KEY,
        &persist_opts,
        &HydrateOptions::new(),
    );

    let notes_config = QueryConfig::<Vec<Note>, String>::from(
        QueryOptions::new()
            .stale_time(Duration::from_secs(60))
            .gc_time(Duration::from_secs(24 * 60 * 60))
            .network_mode(NetworkMode::OfflineFirst),
    )
    .persist();

    let notes = use_query_config::<Vec<Note>, String, _, _>("notes", notes_config, |_ctx| async {
        Ok(vec![Note {
            id: "1".to_owned(),
            body: "Initial note".to_owned(),
        }])
    });

    let add_note = use_mutation_with::<String, Note, String, _, _>(
        MutationOptions::new()
            .mutation_key(["notes", "add"])
            .network_mode(NetworkMode::Online)
            .on_mutate(move |body: &String| {
                client.update_query_data::<Vec<Note>, String>("notes", |old| {
                    let mut list = old.cloned().unwrap_or_default();
                    list.insert(
                        0,
                        Note {
                            id: format!("local-{}", list.len() + 1),
                            body: body.clone(),
                        },
                    );
                    Some(list)
                });
            })
            .on_success(move |server: &Note, _body: &String| {
                client.update_query_data::<Vec<Note>, String>("notes", |old| {
                    let mut list = old.cloned().unwrap_or_default();
                    if let Some(item) = list
                        .iter_mut()
                        .find(|item| item.id.starts_with("local-") && item.body == server.body)
                    {
                        *item = server.clone();
                    } else if !list.iter().any(|item| item.id == server.id) {
                        list.insert(0, server.clone());
                    }
                    Some(list)
                });
                let _ = persist_to_storage_with(
                    &client,
                    NOTES_CACHE_KEY,
                    &PersistOptions::new().buster("v1"),
                );
            })
            .on_error(move |_err: &String, _body: &String| {
                notes.rollback();
            })
            .invalidates("notes"),
        |body, _signal| async move {
            Ok(Note {
                id: "server-1".to_owned(),
                body,
            })
        },
    );

    view()
        .gap_3()
        .p_4()
        .child(
            text(move || {
                if offline.get() {
                    "Go online"
                } else {
                    "Go offline"
                }
            })
            .on_press(move || {
                let next_offline = !offline.get_untracked();
                offline.set(next_offline);
                online_manager().set_online(!next_offline);
                if !next_offline {
                    client.resume_paused_mutations();
                }
            }),
        )
        .child(text(move || {
            if add_note.is_paused() {
                "Queued offline"
            } else {
                "Ready"
            }
        }))
        .child(text("Save note").on_press(move || add_note.mutate("Draft".to_owned())))
        .child(text(move || {
            notes.with(|items| {
                items.map_or(String::new(), |list| {
                    list.iter()
                        .map(|note| note.body.clone())
                        .collect::<Vec<_>>()
                        .join(" | ")
                })
            })
        }))
}
```

### What to notice

- **TSX automatic persistence**: `PersistQueryClientProvider` restores from `Storage` before subscribing queries (`useIsRestoring()` is `true` during restore), then saves changes throttled every 500 ms. For paused mutations to resume after an app restart, register their `mutationFn` via `queryClient.setMutationDefaults(["notes", "add"], { mutationFn: ... })` before mounting, and pass `onSuccess={() => void queryClient.resumePausedMutations()}` to `<PersistQueryClientProvider>`.
- **Rust explicit persistence**: call `restore_from_storage_with` before reading the query, opt the query in with `QueryConfig::persist()`, and call `persist_to_storage_with` after writes succeed. Requires Cargo feature `persist`. Unsent paused writes are **not** restored across restarts.
- **Network modes**: queries use `offlineFirst` / `NetworkMode::OfflineFirst` so cached/initial attempts run offline; mutations use `online` / `NetworkMode::Online` so they pause with `isPaused` = `true` until online.
- **Online is manual**: the toggle calls `onlineManager.setOnline(...)` / `online_manager().set_online(...)` and `resumePausedMutations()` / `resume_paused_mutations()` when returning online.

---

## Auth token refresh

`nsh-query` has no built-in HTTP interceptor API. Token attachment and refresh live in your own fetch helper, while `nsh-query` handles deduplication, conditional retries (`retry` / `retry_if`), and clearing cached user data on sign-out (`client.clear()`).

Replace `https://api.example.com` with your API base URL. The TSX screen expects:

- `GET /me` (with `authorization: Bearer <accessToken>`) → `{ "name": "Ada" }` (or `401` when expired)
- `POST /auth/refresh` → `{ "accessToken": "<new-token>" }`

Source files: `examples/docs-tsx/src/auth_refresh.tsx` and `examples/docs-rust/src/auth_refresh.rs`.

<!-- sample-pair: examples/docs-tsx/src/auth_refresh.tsx | examples/docs-rust/src/auth_refresh.rs -->
```tsx
import { mount, signal, Text, View } from "nsh";
import { createQuery, QueryClient, QueryClientProvider, useQueryClient } from "nsh-query";

class AuthError extends Error {
  constructor(readonly status: number) {
    super(`HTTP ${status}`);
  }
}

const API = "https://api.example.com";
const queryClient = new QueryClient();

let accessToken: string | null = "expired-token";
let sessionEpoch = 0;
let refreshInFlight: Promise<string | null> | null = null;

async function refreshToken(): Promise<string | null> {
  if (!refreshInFlight) {
    const epoch = sessionEpoch;
    refreshInFlight = fetch(`${API}/auth/refresh`, { method: "POST" })
      .then(async (res) => {
        if (!res.ok) return null;
        const body = (await res.json()) as { accessToken: string };
        if (epoch !== sessionEpoch) return null;
        accessToken = body.accessToken;
        return accessToken;
      })
      .finally(() => {
        refreshInFlight = null;
      });
  }
  return refreshInFlight;
}

async function fetchWithAuth<T>(path: string, signal: AbortSignal): Promise<T> {
  const send = () =>
    fetch(`${API}${path}`, {
      signal,
      headers: accessToken ? { authorization: `Bearer ${accessToken}` } : {},
    });

  let res = await send();
  if (res.status === 401) {
    const next = await refreshToken();
    if (!next) throw new AuthError(401);
    res = await send();
  }
  if (!res.ok) throw new AuthError(res.status);
  return res.json() as Promise<T>;
}

export function AuthenticatedProfile() {
  const client = useQueryClient();
  const signedOut = signal(false);

  const profile = createQuery<{ name: string }, AuthError>(() => ({
    queryKey: ["me"],
    queryFn: ({ signal }) => fetchWithAuth<{ name: string }>("/me", signal),
    enabled: !signedOut(),
    retry: (failureCount, error) => error.status !== 401 && error.status !== 403 && failureCount < 2,
  }));

  const signOut = () => {
    sessionEpoch += 1;
    accessToken = null;
    signedOut.set(true);
    void client.cancelQueries();
    client.clear();
  };

  return (
    <View class="gap-2 p-4">
      <Text>
        {signedOut()
          ? "Signed out"
          : profile.isPending
            ? "Loading..."
            : profile.isError
              ? `Auth error: ${profile.error.message}`
              : profile.data.name}
      </Text>
      <Text role="button" testID="sign-out" onPress={signOut}>
        Sign out
      </Text>
    </View>
  );
}

export function mountAuthApp() {
  mount(() => (
    <QueryClientProvider client={queryClient}>
      <AuthenticatedProfile />
    </QueryClientProvider>
  ));
}
```
```rust
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use nsh_core::prelude::*;
use nsh_query::{QueryConfig, QueryFilters, QueryOptions, query_client, use_query_config};

#[derive(Clone, Debug, PartialEq)]
pub struct AuthError {
    pub status: u16,
}

async fn fetch_with_auth(
    token: Rc<RefCell<Option<String>>>,
    epoch: u64,
    session_epoch: Rc<Cell<u64>>,
) -> Result<String, AuthError> {
    if epoch != session_epoch.get() {
        return Err(AuthError { status: 401 });
    }
    if token.borrow().as_deref() == Some("expired") {
        *token.borrow_mut() = Some("fresh".to_owned());
    }
    match token.borrow().as_deref() {
        Some("fresh") => Ok("Ada".to_owned()),
        _ => Err(AuthError { status: 401 }),
    }
}

#[component]
pub fn AuthenticatedProfile() -> impl IntoElement {
    let client = query_client();
    let token = Rc::new(RefCell::new(Some("expired".to_owned())));
    let session_epoch = Rc::new(Cell::new(0_u64));
    let signed_out = signal(false);

    let config = QueryConfig::<String, AuthError>::from(
        QueryOptions::new().enabled(move || !signed_out.get()),
    )
    .retry_if(|failure_count, error: &AuthError| {
        error.status != 401 && error.status != 403 && failure_count < 2
    });

    let fetch_token = token.clone();
    let fetch_epoch = session_epoch.clone();
    let profile = use_query_config::<String, AuthError, _, _>("me", config, move |_ctx| {
        let token = fetch_token.clone();
        let epoch = fetch_epoch.get();
        let session_epoch = fetch_epoch.clone();
        async move { fetch_with_auth(token, epoch, session_epoch).await }
    });

    view()
        .gap_2()
        .p_4()
        .child(text(move || {
            if signed_out.get() {
                "Signed out".to_owned()
            } else if profile.is_pending() {
                "Loading...".to_owned()
            } else if let Some(err) = profile.error() {
                format!("Auth error: HTTP {}", err.status)
            } else {
                profile.data().unwrap_or_default()
            }
        }))
        .child(text("Sign out").on_press(move || {
            session_epoch.set(session_epoch.get() + 1);
            *token.borrow_mut() = None;
            signed_out.set(true);
            client.cancel_queries(QueryFilters::default());
            client.clear();
        }))
}
```

### What to notice

- **Single-flight refresh (TSX)**: `refreshInFlight` deduplicates concurrent 401 refreshes so multiple mounted queries trigger only one `/auth/refresh` call.
- **Skip retrying auth failures**: `retry` (TSX) and `retry_if` (Rust) return `false` for `401` and `403` so unrecoverable auth errors fail immediately instead of burning retries.
- **Clear cache on sign-out**: cancel in-flight queries (`await client.cancelQueries()` / `client.cancel_queries(QueryFilters::default())`) **before** calling `client.clear()`, and remove any persisted cache entry from NSH `Storage` if you use persistence so the next user never sees stale data.
- **Prevent stale refresh after sign-out**: track a monotonically increasing `sessionEpoch` counter. Capture `const epoch = sessionEpoch` before starting `/auth/refresh`, increment `sessionEpoch` on sign-out, and only write `accessToken` when `epoch === sessionEpoch` so an in-flight refresh cannot restore a token after the user signs out.
- **Limit**: this example stores the token in memory for clarity. In production, store refresh tokens using your platform's secure storage and handle `refreshInFlight` deduplication in Rust the same way if multiple async requests can expire concurrently.
