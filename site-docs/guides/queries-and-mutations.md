---
title: Queries & Mutations
summary: Structure query keys, tune staleTime, and invalidate cached views after mutations.
---

## Query Keys

Every query is uniquely identified by a serializable key tuple. Prefix matching lets you invalidate an entire family of queries at once.

```tsx
import { Text } from "nsh";
import { createQuery, queryOptions } from "nsh-query";

export const todoListOptions = (filter: "all" | "open") =>
  queryOptions({
    queryKey: ["todos", { filter }] as const,
    queryFn: ({ signal }) =>
      fetch(`https://api.example.com/todos?filter=${filter}`, { signal }).then((r) => r.json()),
    staleTime: 30_000,
  });

export function OpenTodoCount() {
  const todos = createQuery(() => todoListOptions("open"));
  return <Text>{`${todos.data?.length ?? 0} open`}</Text>;
}
```

## Mutations & Invalidation

Use `createMutation` (TSX) or `use_mutation_with` (Rust) to run writes and invalidate matching cache entries on success.

```tsx
import { createMutation, useQueryClient } from "nsh-query";

export function useAddTodo() {
  const queryClient = useQueryClient();

  return createMutation({
    mutationFn: (title: string) =>
      fetch("https://api.example.com/todos", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ title }),
      }).then((r) => r.json()),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ["todos"] });
    },
  });
}
```

```rust
use nsh_query::{Mutation, MutationOptions, use_mutation_with};

async fn save_todo(_title: String) -> Result<(), String> {
    Ok(())
}

pub fn add_todo_mutation() -> Mutation<String, (), String> {
    use_mutation_with(
        MutationOptions::new().invalidates("todos"),
        |title: String, _| save_todo(title),
    )
}
```

## Parallel & Dependent Queries

- Use `use_queries` / `createQueries` to fan out dynamic lists of queries in parallel.
- Pass `enabled: false` (or `use_query_manual` in Rust) to defer execution until a prerequisite ID or auth session is ready.
