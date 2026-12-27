---
title: Optimistic Updates with Rollback
summary: Update the UI immediately on mutation and restore the previous cache value if the server fails.
---

After this page, you can implement instant UI feedback for toggles, edits, creates, and deletes with reliable rollback on failure.

<!-- sample-pair: examples/docs-tsx/src/guide_optimistic.tsx | examples/docs-rust/src/guide_optimistic.rs -->
```tsx
import { Text } from "nsh";
import { createMutation, useQueryClient } from "nsh-query";

interface Todo {
  id: string;
  title: string;
  done: boolean;
}

export function ToggleTodo(props: { todo: Todo }) {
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
```
```rust
use nsh_core::prelude::*;
use nsh_query::{MutationOptions, use_mutation_with, use_query};

#[component]
pub fn LikeButton() -> impl IntoElement {
    let liked = use_query::<bool, String, _, _>("liked", |_ctx| async { Ok(false) });

    let toggle = use_mutation_with::<bool, bool, String, _, _>(
        MutationOptions::new()
            .on_mutate(move |next: &bool| liked.set_data(*next))
            .on_error(move |_err: &String, _next: &bool| {
                liked.rollback();
            })
            .invalidates("liked"),
        |_next, _signal| async { Err("offline".to_owned()) },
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

1. **Cancel in-flight reads** (TSX: `await client.cancelQueries({ queryKey })`) so a slow background response does not overwrite the optimistic value.
2. **Snapshot and write**: save the previous value in `onMutate` context (TSX) or write via `query.set_data(...)` / `client.update_query_data(...)` (Rust, where `gpui-query` retains the previous value internally).
3. **Roll back on error**: restore `context.previous` in TSX `onError`, or call `query.rollback()` in Rust `on_error` (runs after the last retry fails).
4. **Re-sync in `onSettled` / `.invalidates(...)`**: refetch so the cache converges with server truth regardless of whether the request succeeded or failed.

## Rust note on `rollback()`

`Query::rollback()` restores the single previous value saved by `gpui-query`'s `QueryResource::set_data`. If you need multi-step rollback across concurrent mutations, snapshot your own previous value in `MutationOptions::on_mutate` and pass it through `use_mutation_with_context` with `on_error_ctx` and `on_settled_ctx`, or serialize writes with `.scope(...)`.

## Next steps

- [Todo app example](/query/latest/docs/examples/basic/)
- [Mutations](/query/latest/docs/guides/mutations/)
- [Invalidation and updating the cache](/query/latest/docs/guides/invalidation-and-updates/)
