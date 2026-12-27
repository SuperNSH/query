---
title: Queries & Mutations
summary: Quick overview of query keys, mutations, invalidation, and links to focused guides.
---

This page summarizes the core query-and-mutation loop and points to the detailed guides for each topic.

## Core mutation with invalidation

Use `createMutation` (TSX) or `use_mutation_with` (Rust) to run writes and invalidate matching cache entries on success.

<!-- sample-pair: examples/docs-tsx/src/guide_queries_and_mutations.tsx | examples/docs-rust/src/guide_queries_and_mutations.rs -->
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

function AddTodoButton() {
  const queryClient = useQueryClient();

  const addTodo = createMutation<unknown, Error, string>(() => ({
    mutationFn: (title: string) =>
      fetch("https://api.example.com/todos", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ title }),
      }).then((r) => r.json()),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: ["todos"] });
    },
  }));

  return (
    <Text role="button" onPress={() => addTodo.mutate("Ship docs")}>
      {addTodo.isPending ? "Saving..." : "Add todo"}
    </Text>
  );
}

function TodoScreen() {
  const todos = createQuery<string[]>(() => ({
    queryKey: ["todos"],
    queryFn: ({ signal }) =>
      fetch("https://api.example.com/todos", { signal }).then((r) => r.json() as Promise<string[]>),
  }));

  return (
    <View class="gap-2 p-4">
      <AddTodoButton />
      {todos.data?.map((title) => (
        <Text>{title}</Text>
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
use nsh_query::{Mutation, MutationOptions, use_mutation_with};

async fn save_todo(_title: String) -> Result<(), String> {
    Ok(())
}

pub fn add_todo_mutation() -> Mutation<String, (), String> {
    use_mutation_with(
        MutationOptions::new().invalidates("todos"),
        |title: String, _signal| save_todo(title),
    )
}
```

## Detailed guides

- [Query keys](/query/latest/docs/guides/query-keys/) — structuring keys, prefix vs exact matching, hashing.
- [Query functions, errors, and cancellation](/query/latest/docs/guides/query-functions/) — HTTP error handling, `AbortSignal` / `QuerySignal`, `meta`.
- [Status and fetch status](/query/latest/docs/guides/status-and-fetch-status/) — loading, paused, error, empty, and refetch states.
- [Stale time, GC, and refetching](/query/latest/docs/guides/stale-gc-and-refetching/) — freshness, retention, focus, reconnect, polling.
- [Mutations](/query/latest/docs/guides/mutations/) — `mutate` vs `mutateAsync`, scopes, context, reset.
- [Invalidation and updating the cache](/query/latest/docs/guides/invalidation-and-updates/) — filters, direct cache writes, reading cache state.
- [Optimistic updates with rollback](/query/latest/docs/guides/optimistic-updates/) — instant UI updates and error recovery.
- [Dependent, conditional, and parallel queries](/query/latest/docs/guides/dependent-and-parallel/) — `enabled`, `skipToken`, `use_query_manual`, `useQueries`.
