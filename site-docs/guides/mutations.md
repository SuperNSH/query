---
title: Mutations
summary: Execute writes, serialize calls with scopes, handle retries, and choose between mutate and mutateAsync.
---

<!-- sample-pair: examples/docs-tsx/src/guide_mutations.tsx | examples/docs-rust/src/guide_mutations.rs -->
```tsx
import { mount, Text, View } from "nsh";
import { createMutation, QueryClient, QueryClientProvider } from "nsh-query";

const client = new QueryClient();

function RenameUser(props: { id: string }) {
  const rename = createMutation<{ name: string }, Error, string>(() => ({
    mutationFn: (name) =>
      fetch(`https://api.example.com/users/${props.id}`, {
        method: "PATCH",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ name }),
      }).then((r) => {
        if (!r.ok) throw new Error(`HTTP ${r.status}`);
        return r.json() as Promise<{ name: string }>;
      }),
    scope: { id: `user-${props.id}` },
  }));

  return (
    <View class="gap-2">
      <Text role="button" onPress={() => rename.mutate("Ada")}>
        {rename.isPending ? "Saving..." : "Rename"}
      </Text>
      <Text>{rename.isError ? rename.error.message : (rename.data?.name ?? "")}</Text>
      <Text role="button" onPress={() => rename.reset()}>
        Reset
      </Text>
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <RenameUser id="1" />
  </QueryClientProvider>
));
```
```rust
use nsh_core::prelude::*;
use nsh_query::{MutationOptions, use_mutation_with};

pub fn rename_user(id: String) -> impl IntoElement {
    let rename = use_mutation_with::<String, String, String, _, _>(
        MutationOptions::new().scope(format!("user-{id}")),
        |name, _signal| async move { Ok(name) },
    );

    view()
        .gap_2()
        .child(
            text(move || {
                if rename.is_pending() {
                    "Saving..."
                } else {
                    "Rename"
                }
            })
            .on_press(move || rename.mutate("Ada".to_owned())),
        )
        .child(text(move || match rename.error() {
            Some(err) => err,
            None => rename.data().unwrap_or_default(),
        }))
        .child(text("Reset").on_press(move || rename.reset()))
}

#[component]
pub fn RenameScreen() -> impl IntoElement {
    rename_user("1".to_owned())
}
```

## `mutate` vs `mutateAsync`

- **TSX**: `mutate(variables, options)` never rejects (the adapter attaches `.catch(noop)`). Use `mutateAsync(variables, options)` when the caller needs a `Promise` to `await` or catch.
- **Rust**: `mutate(variables)` spawns on the mutation's owner. `mutate_by_ref(&variables)` borrows and clones once; `mutate_arc(arc)` unwraps without cloning when uniquely owned. `mutate_async(variables)` returns `Option<Result<T, E>>` (always `Some(...)`, kept for older callers).

## Per-call callbacks

- **TSX**: pass `{ onSuccess, onError, onSettled }` as the second argument to `mutate`. Per-call callbacks run only for the latest call and only while the component is still mounted.
- **Rust**: call `mutation.mutate_with(variables, MutateOptions::new().on_success(...).on_error(...).on_settled(...))`. Per-call callbacks in Rust run only for the latest call and only while the component is still mounted.

## Mutation context in Rust

In Rust, `MutationOptions::on_mutate` changes the context type parameter `C` from `()` to `C`. Call `on_mutate` **before** calling `on_success_ctx`, `on_error_ctx`, or `on_settled_ctx`, because `on_mutate` resets those hooks. Pass the resulting options to `use_mutation_with_context`.

## Serial execution with `scope`

Pass `scope: { id: "..." }` (TSX) or `.scope("...")` (Rust) so mutations sharing that scope ID execute one at a time in start order.

## Lifetime and garbage collection

An in-flight mutation finishes even if its component unmounts before the request resolves. Once settled and unobserved, it stays in the mutation cache for `gcTime` / `gc_time` (default 5 minutes) and is then removed.

## Superseded calls

If you call `mutate` twice before the first finishes:

- **Rust**: only the latest call updates the mutation handle's state, runs callbacks, and triggers `.invalidates(...)` — even when using `.scope(...)`, which only serializes execution order. Note that `.invalidates(...)` runs only on `Ok`; use `.on_settled(...)` to invalidate on both success and failure. A replaced `mutate_async` call still resolves with its own `Result`.
- **TSX**: `MutationObserver` similarly surfaces the latest call's state and runs per-call callbacks only for the latest call while mounted.

## Resetting state

Call `mutation.reset()` to clear `data`, `error`, `variables`, `context`, and return the mutation to `idle`.

## Next steps

- [Invalidation and updating the cache](/query/latest/docs/guides/invalidation-and-updates/)
- [Optimistic updates with rollback](/query/latest/docs/guides/optimistic-updates/)
- [Offline and network mode](/query/latest/docs/guides/offline-and-network-mode/)
