---
title: Todo app with optimistic updates
summary: Complete runnable todo app with create, toggle, rename, delete, optimistic updates, and rollback.
kind: example
---

This screen implements a todo workflow with one cache entry for the list. Each mutation updates the list right away, rolls back on failure, and invalidates when done.

Each sample implements the same workflow using its own UI controls. See Language details below for setup differences.

<!-- sample-pair: examples/docs-tsx/src/todo_app.tsx | examples/docs-rust/src/todo_app.rs -->
```tsx
import { List, mount, signal, type Signal, Text, View } from "nsh";
import { Input } from "nsh/base";
import {
  createMutation,
  createQuery,
  QueryClient,
  QueryClientProvider,
  useQueryClient,
} from "nsh-query";

interface Todo {
  id: string;
  title: string;
  done: boolean;
}

const API = "https://api.example.com";
const queryClient = new QueryClient();

function TodoRow(props: {
  todo: () => Todo;
  editingId: Signal<string | null>;
  editDraft: Signal<string>;
}) {
  const client = useQueryClient();

  const toggle = createMutation<void, Error, Todo, { previous?: Todo[] }>(() => ({
    mutationFn: async (todo) => {
      const res = await fetch(`${API}/todos/${todo.id}`, {
        method: "PATCH",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ done: !todo.done }),
      });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
    },
    onMutate: async (todo) => {
      await client.cancelQueries({ queryKey: ["todos"] });
      const previous = client.getQueryData<Todo[]>(["todos"]);
      client.setQueryData<Todo[]>(["todos"], (old) =>
        old?.map((item) => (item.id === todo.id ? { ...item, done: !item.done } : item)),
      );
      return { previous };
    },
    onError: (_err, _todo, context) => {
      if (context?.previous) client.setQueryData(["todos"], context.previous);
    },
    onSettled: () => void client.invalidateQueries({ queryKey: ["todos"] }),
  }));

  const rename = createMutation<void, Error, { id: string; title: string }, { previous?: Todo[] }>(
    () => ({
      mutationFn: async ({ id, title }) => {
        const res = await fetch(`${API}/todos/${id}`, {
          method: "PATCH",
          headers: { "content-type": "application/json" },
          body: JSON.stringify({ title }),
        });
        if (!res.ok) throw new Error(`HTTP ${res.status}`);
      },
      onMutate: async ({ id, title }) => {
        await client.cancelQueries({ queryKey: ["todos"] });
        const previous = client.getQueryData<Todo[]>(["todos"]);
        client.setQueryData<Todo[]>(["todos"], (old) =>
          old?.map((item) => (item.id === id ? { ...item, title } : item)),
        );
        if (props.editingId() === id) props.editingId.set(null);
        return { previous };
      },
      onError: (_err, _variables, context) => {
        if (context?.previous) client.setQueryData(["todos"], context.previous);
      },
      onSettled: () => void client.invalidateQueries({ queryKey: ["todos"] }),
    }),
  );

  const remove = createMutation<void, Error, string, { previous?: Todo[] }>(() => ({
    mutationFn: async (id) => {
      const res = await fetch(`${API}/todos/${id}`, { method: "DELETE" });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
    },
    onMutate: async (id) => {
      await client.cancelQueries({ queryKey: ["todos"] });
      const previous = client.getQueryData<Todo[]>(["todos"]);
      client.setQueryData<Todo[]>(["todos"], (old) => old?.filter((item) => item.id !== id));
      if (props.editingId() === id) props.editingId.set(null);
      return { previous };
    },
    onError: (_err, _id, context) => {
      if (context?.previous) client.setQueryData(["todos"], context.previous);
    },
    onSettled: () => void client.invalidateQueries({ queryKey: ["todos"] }),
  }));

  return (
    <View class="flex-row items-center gap-2 border border-border p-2">
      <Text
        role="button"
        testID={`toggle-${props.todo().id}`}
        onPress={() => toggle.mutate(props.todo())}
      >
        {props.todo().done ? "[x]" : "[ ]"}
      </Text>
      {props.editingId() === props.todo().id ? (
        <View class="flex-1 flex-row gap-2">
          <Input
            testID={`edit-input-${props.todo().id}`}
            accessibilityLabel="Edit todo"
            value={props.editDraft()}
            onChange={(event) => props.editDraft.set(event.value)}
          />
          <Text
            role="button"
            testID={`save-${props.todo().id}`}
            onPress={() => {
              const title = props.editDraft().trim();
              if (title) rename.mutate({ id: props.todo().id, title });
            }}
          >
            Save
          </Text>
        </View>
      ) : (
        <Text
          role="button"
          testID={`edit-${props.todo().id}`}
          onPress={() => {
            props.editDraft.set(props.todo().title);
            props.editingId.set(props.todo().id);
          }}
          class="flex-1"
        >
          {props.todo().title}
        </Text>
      )}
      <Text
        role="button"
        testID={`delete-${props.todo().id}`}
        onPress={() => remove.mutate(props.todo().id)}
      >
        Delete
      </Text>
    </View>
  );
}

export function TodoApp() {
  const client = useQueryClient();
  const draft = signal("");
  const editingId = signal<string | null>(null);
  const editDraft = signal("");

  const todos = createQuery<Todo[], Error>(() => ({
    queryKey: ["todos"],
    queryFn: async ({ signal }) => {
      const res = await fetch(`${API}/todos`, { signal });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      return res.json() as Promise<Todo[]>;
    },
    staleTime: 30_000,
  }));

  const createTodo = createMutation<Todo, Error, string, { previous?: Todo[] }>(() => ({
    mutationFn: async (title) => {
      const res = await fetch(`${API}/todos`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ title }),
      });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      return res.json() as Promise<Todo>;
    },
    onMutate: async (title) => {
      await client.cancelQueries({ queryKey: ["todos"] });
      const previous = client.getQueryData<Todo[]>(["todos"]);
      const optimistic: Todo = { id: `temp-${Date.now()}`, title, done: false };
      client.setQueryData<Todo[]>(["todos"], (old) => (old ? [optimistic, ...old] : [optimistic]));
      draft.set("");
      return { previous };
    },
    onError: (_err, _title, context) => {
      if (context?.previous) client.setQueryData(["todos"], context.previous);
    },
    onSettled: () => void client.invalidateQueries({ queryKey: ["todos"] }),
  }));

  const submit = () => {
    const title = draft().trim();
    if (title) createTodo.mutate(title);
  };

  return (
    <View class="flex-1 gap-3 p-4">
      <View class="flex-row items-center gap-2">
        <Input
          accessibilityLabel="New todo"
          placeholder="Add a todo"
          value={draft()}
          onChange={(event) => draft.set(event.value)}
        />
        <Text role="button" testID="add-todo" onPress={submit}>
          Add
        </Text>
      </View>
      <Text>
        {todos.isPending
          ? "Loading todos..."
          : todos.isError
            ? `Failed: ${todos.error.message}`
            : todos.data.length === 0
              ? "No todos yet."
              : `${todos.data.length} todos`}
      </Text>
      <List class="flex-1" each={todos.data ?? []} keyExtractor={(todo) => todo.id}>
        {(todo) => <TodoRow todo={todo} editingId={editingId} editDraft={editDraft} />}
      </List>
    </View>
  );
}

export function mountTodoApp() {
  mount(() => (
    <QueryClientProvider client={queryClient}>
      <TodoApp />
    </QueryClientProvider>
  ));
}
```
```rust
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_query::{
    MutationOptions, QueryOptions, query_client, use_mutation_with_context, use_query_with,
};

#[derive(Clone, PartialEq)]
pub struct Todo {
    pub id: String,
    pub title: String,
    pub done: bool,
}

#[derive(Clone)]
pub enum TodoEdit {
    Toggle(String),
    Rename { id: String, title: String },
}

#[component]
pub fn TodoApp() -> impl IntoElement {
    let store = Rc::new(RefCell::new(vec![Todo {
        id: "1".to_owned(),
        title: "Read the docs".to_owned(),
        done: false,
    }]));
    let next_id = Rc::new(RefCell::new(2_u32));

    let list_store = store.clone();
    let todos = use_query_with::<Vec<Todo>, String, _, _>(
        "todos",
        QueryOptions::new().stale_time(Duration::from_secs(30)),
        move |_ctx| {
            let items = list_store.borrow().clone();
            async move { Ok(items) }
        },
    );

    let add_store = store.clone();
    let add_id = next_id.clone();
    let add = use_mutation_with_context::<String, Todo, String, Option<Vec<Todo>>, _, _>(
        MutationOptions::new()
            .on_mutate(move |title: &String| {
                query_client().cancel("todos");
                let previous = todos.data();
                let optimistic = Todo {
                    id: format!("temp-{title}"),
                    title: title.clone(),
                    done: false,
                };
                todos.set_data({
                    let mut list = previous.clone().unwrap_or_default();
                    list.insert(0, optimistic);
                    list
                });
                previous
            })
            .on_error_ctx(
                move |_err: &String, _title: &String, previous: &Option<Vec<Todo>>| {
                    if let Some(previous) = previous {
                        todos.set_data(previous.clone());
                    }
                },
            )
            .on_settled(|_| query_client().invalidate("todos")),
        move |title, _signal| {
            let store = add_store.clone();
            let id_counter = add_id.clone();
            async move {
                let id = {
                    let mut current = id_counter.borrow_mut();
                    let out = current.to_string();
                    *current += 1;
                    out
                };
                let todo = Todo {
                    id,
                    title,
                    done: false,
                };
                store.borrow_mut().insert(0, todo.clone());
                Ok(todo)
            }
        },
    );

    let edit_store = store.clone();
    let edit = use_mutation_with_context::<TodoEdit, (), String, Option<Vec<Todo>>, _, _>(
        MutationOptions::new()
            .on_mutate(move |change: &TodoEdit| {
                query_client().cancel("todos");
                let previous = todos.data();
                query_client().update_query_data::<Vec<Todo>, String>("todos", |old| {
                    let mut next = old.cloned()?;
                    match change {
                        TodoEdit::Toggle(id) => {
                            if let Some(item) = next.iter_mut().find(|item| item.id == *id) {
                                item.done = !item.done;
                            }
                        }
                        TodoEdit::Rename { id, title } => {
                            if let Some(item) = next.iter_mut().find(|item| item.id == *id) {
                                item.title = title.clone();
                            }
                        }
                    }
                    Some(next)
                });
                previous
            })
            .on_error_ctx(
                move |_err: &String, _change: &TodoEdit, previous: &Option<Vec<Todo>>| {
                    if let Some(previous) = previous {
                        todos.set_data(previous.clone());
                    }
                },
            )
            .on_settled(|_| query_client().invalidate("todos")),
        move |change, _signal| {
            let store = edit_store.clone();
            async move {
                let mut list = store.borrow_mut();
                match change {
                    TodoEdit::Toggle(id) => {
                        if let Some(item) = list.iter_mut().find(|item| item.id == id) {
                            item.done = !item.done;
                        }
                    }
                    TodoEdit::Rename { id, title } => {
                        if let Some(item) = list.iter_mut().find(|item| item.id == id) {
                            item.title = title;
                        }
                    }
                }
                Ok(())
            }
        },
    );

    let delete_store = store;
    let remove = use_mutation_with_context::<String, (), String, Option<Vec<Todo>>, _, _>(
        MutationOptions::new()
            .on_mutate(move |id: &String| {
                query_client().cancel("todos");
                let previous = todos.data();
                query_client().update_query_data::<Vec<Todo>, String>("todos", |old| {
                    Some(
                        old.cloned()
                            .unwrap_or_default()
                            .into_iter()
                            .filter(|item| item.id != *id)
                            .collect(),
                    )
                });
                previous
            })
            .on_error_ctx(
                move |_err: &String, _id: &String, previous: &Option<Vec<Todo>>| {
                    if let Some(previous) = previous {
                        todos.set_data(previous.clone());
                    }
                },
            )
            .on_settled(|_| query_client().invalidate("todos")),
        move |id, _signal| {
            let store = delete_store.clone();
            async move {
                store.borrow_mut().retain(|item| item.id != id);
                Ok(())
            }
        },
    );

    view()
        .gap_3()
        .p_4()
        .child(text(move || {
            todos.with(|list| match list {
                None => "Loading todos...".to_owned(),
                Some(items) if items.is_empty() => "No todos yet.".to_owned(),
                Some(items) => items
                    .iter()
                    .map(|item| format!("{} {}", if item.done { "[x]" } else { "[ ]" }, item.title))
                    .collect::<Vec<_>>()
                    .join(" | "),
            })
        }))
        .child(text("Add").on_press(move || add.mutate("Write examples".to_owned())))
        .child(text("Toggle first").on_press(move || edit.mutate(TodoEdit::Toggle("1".to_owned()))))
        .child(text("Rename first").on_press(move || {
            edit.mutate(TodoEdit::Rename {
                id: "1".to_owned(),
                title: "Updated".to_owned(),
            });
        }))
        .child(text("Delete first").on_press(move || remove.mutate("1".to_owned())))
}
```

## What you see on screen

- Adding a todo prepends it immediately before the request finishes.
- Toggling switches `[ ]` and `[x]`, renaming replaces the title, and deleting removes the row.
- If an update fails after the list has loaded, the saved snapshot restores the previous list.
- When an update finishes (success or failure), the app reloads the todo list so the screen matches stored data.

## Language details

:::tsx
Call `mountTodoApp()` from your app entry file (for example `App.tsx`) to wrap `TodoApp` in `<QueryClientProvider client={queryClient}>`.

Replace `https://api.example.com` with your API base URL. If your `nsh.json` defines `capabilities`, add that host under `capabilities.network.hosts` (see [Quick start](/query/latest/docs/get-started/quick-start/)). This screen expects:

- `GET /todos` returning `Todo[]` (`[{ "id": "1", "title": "Read the docs", "done": false }]`)
- `POST /todos` with `{ "title": string }` returning `Todo`
- `PATCH /todos/:id` with `{ "done": boolean }` or `{ "title": string }` returning `200 OK`
- `DELETE /todos/:id` returning `200 OK`

Each mutation cancels in-flight reads and snapshots `previous` inside `onMutate`. Adding before the first load completes writes a one-item list containing the new todo, and `onError` skips restore when `previous` is `undefined`. Note that `draft` clears immediately in `onMutate` and is not restored if the request fails. Read `todos.isPending`, `todos.isError`, and `todos.data` inside JSX bindings so only those nodes update. For editable rows, use a keyed `<List>` and lift edit state out of each row.
:::

:::rust
For desktop windows, wrap `TodoApp` in `window().id("main").content(TodoApp)` inside your root `App` component passed to `platform::run_app`. See [Quick start](/query/latest/docs/get-started/quick-start/) for the `src/main.rs` setup. Headless tests can pass `Root::of::<TodoApp>()` directly.

This screen keeps an in-memory store seeded with `Read the docs`, so it runs without a backend. It is button-driven, edits hard-coded id `"1"` without text inputs or per-row controls, and shows `Loading todos...` when no list is loaded (it omits an error branch).

Each mutation uses `use_mutation_with_context` to snapshot `todos.data()` in `on_mutate` and restore it in `on_error_ctx`. That keeps overlapping mutations from overwriting the single previous-value slot used by `rollback()` (see [Create, update, and delete data](/query/latest/docs/guides/mutations/)). Use `.on_settled(...)` to invalidate on both success and failure; `.invalidates("todos")` runs only on `Ok`. Add `.scope("todos")` to run calls one at a time.
:::

## Next steps

- [Create, update, and delete data](/query/latest/docs/guides/mutations/)
- [Keep data fresh](/query/latest/docs/guides/keep-data-fresh/)
- [Fetching data](/query/latest/docs/guides/fetching-data/)
- [Retry failed requests](/query/latest/docs/guides/errors/)
- [TSX API](/query/latest/docs/api/tsx/)
- [Rust API](/query/latest/docs/api/rust/)
