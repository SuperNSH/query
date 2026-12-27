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
