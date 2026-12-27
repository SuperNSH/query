---
title: Offline and Network Mode
summary: Connect the device network, pause queries and mutations offline, and resume paused writes.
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
use nsh_query::{MutationOptions, online_manager, query_client, use_mutation_with, use_query};

#[component]
pub fn OfflineBanner() -> impl IntoElement {
    effect(|| {
        let online = network().online();
        online_manager().set_online(online);
        if online {
            query_client().resume_paused_mutations();
        }
    });

    let notes = use_query::<Vec<String>, String, _, _>("notes", |_ctx| async {
        Ok(vec!["Saved note".to_owned()])
    });
    let add = use_mutation_with::<String, (), String, _, _>(
        MutationOptions::new().invalidates("notes"),
        |_body, _signal| async { Ok(()) },
    );

    view()
        .gap_2()
        .p_4()
        .child(text(|| {
            if network().online() {
                "Online"
            } else {
                "Offline"
            }
        }))
        .child(text(move || {
            format!("{} notes", notes.with(|list| list.map_or(0, Vec::len)))
        }))
        .child(text(move || {
            if add.is_paused() {
                "Will be sent when back online"
            } else if notes.is_paused() {
                "Waiting for network"
            } else {
                ""
            }
        }))
        .child(text("Add note").on_press(move || add.mutate("New note".to_owned())))
        .child(text("Refresh").on_press(move || notes.refetch()))
}
```

## Online state is manual

`onlineManager.isOnline()` / `online_manager().is_online()` starts as `true` and stays `true` until your app calls `onlineManager.setOnline(false)` / `online_manager().set_online(false)`. `nsh-query` does not subscribe to the device network on its own.

Both screens above connect it once: an effect reads NSH `network()` and passes `online` on. Put the same effect at your app root.

NSH reports the network on iOS, macOS, Android and the web. On Linux and Windows it stays `Unknown`, which counts as online, so queries do not pause there. See [NSH `network()`](https://docs.rs/nsh-core/0.11.1/nsh_core/element/fn.network.html).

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
