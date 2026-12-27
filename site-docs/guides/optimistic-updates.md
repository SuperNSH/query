---
title: Optimistic Updates with Rollback
summary: Update the UI immediately on mutation and restore the previous cache value if the server fails.
---

<!-- sample-pair: examples/docs-tsx/src/guide_optimistic.tsx | examples/docs-rust/src/guide_optimistic.rs -->
```tsx
import { mount, Text, View } from "nsh";
import {
  createMutation,
  createQuery,
  QueryClient,
  QueryClientProvider,
  useQueryClient,
} from "nsh-query";

const client = new QueryClient();

interface Todo {
  id: string;
  title: string;
  done: boolean;
}

function ToggleTodo(props: { todo: Todo }) {
  const client = useQueryClient();

  const toggle = createMutation<void, Error, string, { previous?: Todo[] }>(() => ({
    mutationFn: async (id) => {
      const res = await fetch(`https://api.example.com/todos/${id}`, { method: "PATCH" });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
    },
    onMutate: async (id) => {
      await client.cancelQueries({ queryKey: ["todos"] });
      const previous = client.getQueryData<Todo[]>(["todos"]);
      client.setQueryData<Todo[]>(["todos"], (old) =>
        old?.map((item) => (item.id === id ? { ...item, done: !item.done } : item)),
      );
      return { previous };
    },
    onError: (_error, _id, context) => {
      if (context?.previous) {
        client.setQueryData(["todos"], context.previous);
      }
    },
    onSettled: () => {
      void client.invalidateQueries({ queryKey: ["todos"] });
    },
  }));

  return (
    <Text role="button" onPress={() => toggle.mutate(props.todo.id)}>
      {props.todo.done ? "Done" : "Open"}
    </Text>
  );
}

function TodoScreen() {
  const todos = createQuery<Todo[]>(() => ({
    queryKey: ["todos"],
    queryFn: ({ signal }) =>
      fetch("https://api.example.com/todos", { signal }).then((r) => r.json() as Promise<Todo[]>),
  }));

  return (
    <View class="gap-2 p-4">
      {todos.data?.map((todo) => (
        <ToggleTodo todo={todo} />
      ))}
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <TodoScreen />
  </QueryClientProvider>
));
```
```rust
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{MutationOptions, query_client, use_mutation_with, use_query};

#[component]
pub fn LikeButton() -> impl IntoElement {
    let liked = use_query::<bool, String, _, _>("liked", |_ctx| async { Ok(false) });

    let toggle = use_mutation_with::<bool, bool, String, _, _>(
        MutationOptions::new()
            .on_mutate(move |next: &bool| {
                query_client().cancel("liked");
                liked.set_data(*next);
            })
            .on_error(move |_err: &String, _next: &bool| {
                liked.rollback();
            })
            .on_settled(|_| query_client().invalidate("liked")),
        |_next, _signal| async {
            timer(Duration::from_millis(500)).await;
            Err("offline".to_owned())
        },
    );

    text(move || {
        if liked.data().unwrap_or(false) {
            "Liked"
        } else {
            "Like"
        }
    })
    .on_press(move || toggle.mutate(!liked.data().unwrap_or(false)))
}
```

## The four-step pattern

1. **Cancel in-flight reads** (TSX: `await client.cancelQueries({ queryKey })`; Rust: `client.cancel_queries(key)`) so a slow background response does not overwrite the optimistic value.
2. **Snapshot and write**: save the previous value in `onMutate` context (TSX) or write via `query.set_data(...)` / `client.update_query_data(...)` (Rust, where `gpui-query` retains the previous value internally).
3. **Roll back on error**: restore `context.previous` in TSX `onError`, or call `query.rollback()` in Rust `on_error` (runs after the last retry fails).
4. **Re-sync when settled**: use `onSettled` in TSX. In Rust, `.invalidates(...)` runs only on `Ok` — use `.on_settled(...)` to invalidate on both success and failure.

## Rust note on `rollback()`

`Query::rollback()` restores the single previous value saved by `gpui-query`'s `QueryResource::set_data`. If you need multi-step rollback across concurrent mutations, snapshot your own previous value in `MutationOptions::on_mutate` and pass it through `use_mutation_with_context` with `on_error_ctx` and `on_settled_ctx`, or serialize writes with `.scope(...)`. Note that even with `.scope(...)` (which only serializes execution), a newer `mutate` call supersedes an older call's callbacks and invalidation.

## Next steps

- [Todo app example](/query/latest/docs/examples/basic/)
- [Mutations](/query/latest/docs/guides/mutations/)
- [Invalidation and updating the cache](/query/latest/docs/guides/invalidation-and-updates/)
