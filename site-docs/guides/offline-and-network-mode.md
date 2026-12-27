---
title: Offline and Network Mode
summary: Pause queries and mutations offline, report connectivity changes manually, and resume paused writes.
---

<!-- sample-pair: examples/docs-tsx/src/guide_offline.tsx | examples/docs-rust/src/guide_offline.rs -->
```tsx
import { effect, mount, network, Text, View } from "nsh";
import {
  createMutation,
  createQuery,
  onlineManager,
  QueryClient,
  QueryClientProvider,
  useQueryClient,
} from "nsh-query";

const client = new QueryClient();

async function loadNotes(signal: AbortSignal): Promise<string[]> {
  const res = await fetch("https://api.example.com/notes", { signal });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.json() as Promise<string[]>;
}

function OfflineBanner() {
  effect(() => onlineManager.setOnline(network().online));
  const queryClient = useQueryClient();
  const notes = createQuery<string[], Error>(() => ({
    queryKey: ["notes"],
    queryFn: ({ signal }) => loadNotes(signal),
  }));
  const add = createMutation<void, Error, string>(() => ({
    mutationFn: async (body) => {
      const res = await fetch("https://api.example.com/notes", { method: "POST", body });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
    },
    onSettled: () => void queryClient.invalidateQueries({ queryKey: ["notes"] }),
  }));

  return (
    <View class="gap-2 p-4">
      <Text>{network().online ? "Online" : "Offline"}</Text>
      <Text>{`${notes.data?.length ?? 0} notes`}</Text>
      <Text>{add.isPaused ? "Will be sent when back online" : notes.isPaused ? "Waiting for network" : ""}</Text>
      <Text role="button" onPress={() => add.mutate("New note")}>
        Add note
      </Text>
      <Text role="button" onPress={() => void notes.refetch()}>
        Refresh
      </Text>
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <OfflineBanner />
  </QueryClientProvider>
));
```
```rust
use nsh_core::prelude::*;
use nsh_query::{NetworkMode, QueryOptions, online_manager, query_client, use_query_with};

#[component]
pub fn OfflineBanner() -> impl IntoElement {
    let notes = use_query_with::<Vec<String>, String, _, _>(
        "notes",
        QueryOptions::new().network_mode(NetworkMode::Online),
        |_ctx| async { Ok(vec!["Saved note".to_owned()]) },
    );

    view()
        .gap_2()
        .child(text(move || {
            if notes.is_paused() {
                "Paused while offline".to_owned()
            } else {
                format!("{} notes", notes.with(|n| n.map_or(0, Vec::len)))
            }
        }))
        .child(text("Go offline").on_press(|| online_manager().set_online(false)))
        .child(text("Go online").on_press(|| {
            online_manager().set_online(true);
            query_client().resume_paused_mutations();
        }))
}
```

## Online state is manual

In both TSX and Rust, `onlineManager.isOnline()` / `online_manager().is_online()` starts as `true` and stays `true` until your app calls `onlineManager.setOnline(false)` / `online_manager().set_online(false)`. `nsh-query` does **not** automatically subscribe to NSH's network status API.

In TSX, you can wire NSH's reactive `network().online` into `onlineManager` once at your app root:

```text
import { effect, network } from "nsh";
import { onlineManager } from "nsh-query";

effect(() => {
  onlineManager.setOnline(network().online);
});
```

In Rust, updating `online_manager().set_online(...)` remains manual from your app's connectivity listener.

## The three network modes

| Mode | Behavior when offline |
|---|---|
| `online` / `NetworkMode::Online` (default) | Does not start fetching or mutating. Sets `fetchStatus` to `paused` (`isPaused` = `true`) and waits until online. |
| `offlineFirst` / `NetworkMode::OfflineFirst` | Runs the first attempt even offline. If it fails and retries remain, pauses retries until online. |
| `always` / `NetworkMode::Always` | Never pauses; runs initial attempts and retries regardless of online state. |

## Resuming paused mutations

- **TSX**: `queryClient.resumePausedMutations()` returns a `Promise` that resumes paused mutations only when `onlineManager.isOnline()` is `true` (it returns `Promise.resolve()` immediately while offline). Calling `onlineManager.setOnline(true)` triggers `QueryClient`'s online listener to resume paused mutations automatically when mounted.
- **Rust**: `query_client().resume_paused_mutations()` wakes paused mutations even while `online_manager()` still reports offline. Paused **queries** stay paused until `set_online(true)` is called.

## Reconnect refetching

When `onlineManager` transitions from `false` to `true`, observed queries with `refetchOnReconnect` (`true` / `RefetchTrigger::IfStale` by default) or `always` / `RefetchTrigger::Always` automatically refetch.

## Next steps

- [Persistence and hydration](/query/latest/docs/guides/persistence/)
- [Offline-first notes example](/query/latest/docs/examples/offline-notes/)
- [Status and fetch status](/query/latest/docs/guides/status-and-fetch-status/)
