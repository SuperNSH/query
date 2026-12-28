import { mount, signal, Text, View } from "nsh";
import { Input } from "nsh/base";
import { createMutation, createQuery, QueryClient, QueryClientProvider, useQueryClient } from "nsh-query";

type Task = { id: number; title: string; done: boolean };
type Filter = "all" | "open" | "done";

let nextId = 4;
const online = signal(true);
let tasks: Task[] = [
  { id: 1, title: "Read the TanStack Query guide", done: true },
  { id: 2, title: "Move a screen to nsh-query", done: false },
  { id: 3, title: "Ship the demo", done: false },
];

const pause = (ms: number) => new Promise<void>((resolve) => setTimeout(() => resolve(), ms));

async function listTasks(): Promise<Task[]> {
  await pause(350);
  if (!online()) throw new Error("the demo server is offline");
  return tasks.map((task) => ({ ...task }));
}

async function addTask(title: string): Promise<Task> {
  await pause(250);
  if (!online()) throw new Error("the demo server is offline");
  const task = { id: nextId++, title, done: false };
  tasks = [task, ...tasks];
  return task;
}

async function toggleTask(id: number): Promise<void> {
  await pause(180);
  if (!online()) throw new Error("the demo server is offline");
  tasks = tasks.map((task) => (task.id === id ? { ...task, done: !task.done } : task));
}

async function removeTask(id: number): Promise<void> {
  await pause(180);
  if (!online()) throw new Error("the demo server is offline");
  tasks = tasks.filter((task) => task.id !== id);
}

function TaskRow(props: { task: Task }) {
  const client = useQueryClient();
  const toggle = createMutation(() => ({
    mutationFn: () => toggleTask(props.task.id),
    onSuccess: () => client.invalidateQueries({ queryKey: ["tasks"] }),
  }));
  const remove = createMutation(() => ({
    mutationFn: () => removeTask(props.task.id),
    onSuccess: () => client.invalidateQueries({ queryKey: ["tasks"] }),
  }));
  return (
    <View class="flex-row items-center gap-3 rounded-(--radius) border border-border px-3 py-2">
      <Text role="button" testID={`toggle-${props.task.id}`} onPress={() => toggle.mutate()} class="text-foreground">
        {props.task.done ? "Done" : "Open"}
      </Text>
      <Text class="flex-1 text-foreground">{props.task.title}</Text>
      <Text role="button" testID={`remove-${props.task.id}`} onPress={() => remove.mutate()} class="text-muted">
        Remove
      </Text>
    </View>
  );
}

function Board() {
  const client = useQueryClient();
  const filter = signal<Filter>("all");
  const draft = signal("");
  const tasks = createQuery<Task[]>(() => ({
    queryKey: ["tasks"],
    queryFn: listTasks,
    staleTime: 10_000,
    retry: false,
  }));
  const add = createMutation({
    mutationFn: (title: string) => addTask(title),
    onSuccess: () => {
      draft.set("");
      void client.invalidateQueries({ queryKey: ["tasks"] });
    },
  });
  const visible = () => {
    const all = tasks.data ?? [];
    const shown = filter();
    if (shown === "open") return all.filter((task) => !task.done);
    if (shown === "done") return all.filter((task) => task.done);
    return all;
  };
  const open = () => (tasks.data ?? []).filter((task) => !task.done).length;
  const submit = () => {
    const title = draft().trim();
    if (title) add.mutate(title);
  };
  return (
    <View class="flex-1 gap-4 p-4">
      <Text class="text-foreground">{`${open()} open of ${tasks.data?.length ?? 0}`}</Text>
      <View class="flex-row gap-2">
        {(["all", "open", "done"] as Filter[]).map((name) => (
          <Text
            role="button"
            testID={`filter-${name}`}
            onPress={() => filter.set(name)}
            class={filter() === name ? "rounded-(--radius) bg-muted px-3 py-2 text-foreground" : "rounded-(--radius) px-3 py-2 text-muted"}
          >
            {name}
          </Text>
        ))}
      </View>
      <View class="flex-row items-center gap-2">
        <Input
          accessibilityLabel="New task"
          placeholder="New task"
          value={draft()}
          onChange={(event) => draft.set(event.value)}
        />
        <Text role="button" testID="add" onPress={submit} class="rounded-(--radius) bg-muted px-3 py-2 text-foreground">
          Add
        </Text>
      </View>
      {tasks.isError ? (
        <View class="gap-2 rounded-(--radius) border border-border p-3">
          <Text class="text-foreground">{`Could not load tasks: ${(tasks.error as Error | null)?.message ?? "unknown error"}`}</Text>
          <Text role="button" testID="retry" onPress={() => tasks.refetch()} class="text-foreground">
            Retry
          </Text>
        </View>
      ) : tasks.isPending ? (
        <Text class="text-muted">Loading tasks…</Text>
      ) : visible().length === 0 ? (
        <Text class="text-muted">Nothing here yet.</Text>
      ) : (
        visible().map((task) => <TaskRow task={task} />)
      )}
      <View class="flex-row gap-4">
        <Text role="button" testID="refresh" onPress={() => tasks.refetch()} class="text-muted">
          Refresh
        </Text>
        <Text
          role="button"
          testID="offline"
          onPress={() => {
            online.set(!online());
            void tasks.refetch();
          }}
          class="text-muted"
        >
          {online() ? "Take the server offline" : "Bring the server back"}
        </Text>
      </View>
      <Text class="text-muted">{add.isPending ? "Saving…" : "Ready"}</Text>
    </View>
  );
}

const client = new QueryClient();

mount(() => (
  <QueryClientProvider client={client}>
    <Board />
  </QueryClientProvider>
));
