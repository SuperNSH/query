import { List, signal, type Signal, Text, View } from "nsh";
import { Input } from "nsh/base";
import { createMutation, createQuery, useQueryClient } from "nsh-query";

interface Todo {
  id: number;
  title: string;
  done: boolean;
}

let saved: Todo[] = [{ id: 1, title: "Read the docs", done: false }];

function replaceTodo(todos: Todo[], changed: Todo): Todo[] {
  return todos.map((todo) => (todo.id === changed.id ? changed : todo));
}

function checkTitle(id: number, title: string) {
  if (saved.some((todo) => todo.id !== id && todo.title === title)) {
    throw new Error(`${title} is already on the list`);
  }
}

async function saveNew(title: string): Promise<void> {
  checkTitle(0, title);
  const id = Math.max(0, ...saved.map((todo) => todo.id)) + 1;
  saved = [{ id, title, done: false }, ...saved];
}

async function saveChange(changed: Todo): Promise<void> {
  checkTitle(changed.id, changed.title);
  saved = replaceTodo(saved, changed);
}

async function saveRemoval(id: number): Promise<void> {
  const open = saved.find((todo) => todo.id === id && !todo.done);
  if (open) throw new Error(`Finish ${open.title} before you delete it`);
  saved = saved.filter((todo) => todo.id !== id);
}

function createTodoMutation<V>(
  save: (value: V) => Promise<void>,
  apply: (todos: Todo[], value: V) => Todo[],
) {
  const client = useQueryClient();
  return createMutation<void, Error, V, { previous?: Todo[] }>(() => ({
    mutationFn: save,
    onMutate: async (value) => {
      await client.cancelQueries({ queryKey: ["todos"] });
      const previous = client.getQueryData<Todo[]>(["todos"]);
      client.setQueryData<Todo[]>(["todos"], (old) => old && apply(old, value));
      return { previous };
    },
    onError: (_error, _value, onMutateResult) => {
      if (onMutateResult?.previous) client.setQueryData(["todos"], onMutateResult.previous);
    },
    onSettled: () => client.invalidateQueries({ queryKey: ["todos"] }),
  }));
}

function TodoRow(props: {
  todo: () => Todo;
  editingId: Signal<number | null>;
  editDraft: Signal<string>;
  onChange: (changed: Todo) => void;
  onDelete: (id: number) => void;
}) {
  const startEditing = () => {
    props.editDraft.set(props.todo().title);
    props.editingId.set(props.todo().id);
  };
  const rename = () => {
    const title = props.editDraft().trim();
    if (!title) return;
    props.onChange({ ...props.todo(), title });
    props.editingId.set(null);
  };

  return (
    <View class="flex-row gap-2">
      <Text
        role="button"
        testID={`toggle-${props.todo().id}`}
        onPress={() => props.onChange({ ...props.todo(), done: !props.todo().done })}
      >
        {props.todo().done ? "[x]" : "[ ]"}
      </Text>
      {props.editingId() === props.todo().id ? (
        <View class="flex-row gap-2">
          <Input
            testID={`title-${props.todo().id}`}
            accessibilityLabel="Title"
            value={props.editDraft()}
            onChange={(event) => props.editDraft.set(event.value)}
          />
          <Text role="button" onPress={rename}>
            Save
          </Text>
        </View>
      ) : (
        <Text role="button" onPress={startEditing}>
          {props.todo().title}
        </Text>
      )}
      <Text
        role="button"
        testID={`delete-${props.todo().id}`}
        onPress={() => props.onDelete(props.todo().id)}
      >
        Delete
      </Text>
    </View>
  );
}

export function TodoApp() {
  const draft = signal("");
  const editingId = signal<number | null>(null);
  const editDraft = signal("");

  const todos = createQuery<Todo[]>(() => ({
    queryKey: ["todos"],
    queryFn: async () => saved,
  }));
  const add = createTodoMutation(saveNew, (list, title: string) => [
    { id: 0, title, done: false },
    ...list,
  ]);
  const change = createTodoMutation(saveChange, replaceTodo);
  const remove = createTodoMutation(saveRemoval, (list, id: number) =>
    list.filter((todo) => todo.id !== id),
  );

  const problems = () =>
    [add.error, change.error, remove.error].flatMap((error) => (error ? [error.message] : []));

  const submit = () => {
    const title = draft().trim();
    if (title) add.mutate(title, { onSuccess: () => draft.set("") });
  };

  return (
    <View class="flex-1 gap-3 p-4">
      <View class="flex-row gap-2">
        <Input
          testID="new-todo"
          accessibilityLabel="New todo"
          placeholder="Add a todo"
          value={draft()}
          onChange={(event) => draft.set(event.value)}
        />
        <Text role="button" onPress={submit}>
          Add
        </Text>
      </View>
      <Text>{problems().join(". ")}</Text>
      <Text>
        {todos.isPending
          ? "Loading todos..."
          : todos.isError
            ? `Failed: ${todos.error.message}`
            : `Todos: ${todos.data.length}`}
      </Text>
      <List class="flex-1" each={todos.data ?? []} keyExtractor={(todo) => String(todo.id)}>
        {(todo) => (
          <TodoRow
            todo={todo}
            editingId={editingId}
            editDraft={editDraft}
            onChange={(changed) => change.mutate(changed)}
            onDelete={(id) => remove.mutate(id)}
          />
        )}
      </List>
    </View>
  );
}
