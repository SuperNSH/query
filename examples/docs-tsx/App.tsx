import { mount, signal, Text, View } from "nsh";
import { createQuery, QueryClient, QueryClientProvider } from "nsh-query";
import { AddNote } from "./src/add_note";
import { PersistedRoot } from "./src/cache";
import { FeedActions } from "./src/feed_actions";
import { QueryDebugPanel } from "./src/guide_diagnostics";
import { UserSummary } from "./src/guide_dependent";
import { ProfileWithBoundary } from "./src/guide_error_boundary";
import { ArticleInitialDataView } from "./src/guide_initial_data";
import { AddAndPatchTodo } from "./src/guide_invalidation";
import { RenameUser } from "./src/guide_mutations";
import { OfflineBanner } from "./src/guide_offline";
import { ToggleTodo } from "./src/guide_optimistic";
import { Dashboard } from "./src/guide_parallel";
import { ArticleView } from "./src/guide_placeholder_initial";
import { ArticleRow, ArticleScreen } from "./src/guide_prefetch";
import { UserProfile } from "./src/guide_query_fn";
import { OpenTodoCount } from "./src/guide_query_keys";
import { ResilientProfile } from "./src/guide_retries";
import { ProfileNameOnly } from "./src/guide_select_fine";
import { LiveMetrics } from "./src/guide_stale_refetch";
import { StatusScreen } from "./src/guide_status";
import { TodosScreen } from "./src/hero";
import { PagedFeed } from "./src/paged_feed";
import { signOut } from "./src/sign_out";
import { TodoApp } from "./src/todo_app";
import { TodoList } from "./src/todos_fetch";

const client = new QueryClient();

const screens = [
  "todos-fetch",
  "todo-app",
  "toggle-todo",
  "add-todo",
  "feed",
  "prefetch",
  "dependent",
  "parallel",
  "cached",
  "offline",
  "initial-data",
  "hero",
  "guides",
] as const;

type Screen = (typeof screens)[number];

function FeedScreen() {
  return (
    <View>
      <PagedFeed />
      <FeedActions />
    </View>
  );
}

function PrefetchScreen() {
  const open = signal(false);
  return (
    <View>
      <ArticleRow id="1" />
      <Text role="button" testID="open-article" onPress={() => open.set(true)}>
        open
      </Text>
      {open() ? <ArticleScreen id="1" /> : null}
    </View>
  );
}

function SavedTodos() {
  const todos = createQuery<string[]>(() => ({
    queryKey: ["saved-todos"],
    queryFn: async () => {
      const res = await fetch("https://api.example.com/todos");
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      return res.json() as Promise<string[]>;
    },
    staleTime: 60_000,
  }));
  return <Text>{todos.data?.join(", ") ?? "Loading..."}</Text>;
}

function CachedScreen() {
  return (
    <PersistedRoot>
      <View>
        <SavedTodos />
        <Text role="button" testID="sign-out" onPress={() => void signOut()}>
          sign out
        </Text>
      </View>
    </PersistedRoot>
  );
}

function OfflineScreen() {
  return (
    <PersistedRoot>
      <View>
        <OfflineBanner />
        <AddNote />
      </View>
    </PersistedRoot>
  );
}

function AddTodoScreen() {
  return (
    <View>
      <ToggleTodo id="1" />
      <AddAndPatchTodo />
    </View>
  );
}

function GuideGallery() {
  return (
    <View>
      <OpenTodoCount />
      <UserProfile id="1" />
      <StatusScreen />
      <LiveMetrics />
      <ResilientProfile id="1" />
      <ProfileNameOnly id="1" />
      <ArticleView id="1" />
      <ArticleInitialDataView id="2" title="From the list" seededAt={Date.now()} />
      <PagedFeed />
      <RenameUser id="1" />
      <AddAndPatchTodo />
      <OfflineBanner />
      <ProfileWithBoundary />
      <QueryDebugPanel />
    </View>
  );
}

function ActiveScreen(props: { name: Screen }) {
  switch (props.name) {
    case "todos-fetch":
      return <TodoList />;
    case "todo-app":
      return <TodoApp />;
    case "toggle-todo":
      return <ToggleTodo id="1" />;
    case "add-todo":
      return <AddTodoScreen />;
    case "feed":
      return <FeedScreen />;
    case "prefetch":
      return <PrefetchScreen />;
    case "dependent":
      return <UserSummary id="1" />;
    case "parallel":
      return <Dashboard />;
    case "cached":
      return <CachedScreen />;
    case "offline":
      return <OfflineScreen />;
    case "initial-data":
      return <ArticleInitialDataView id="1" title="From the list" seededAt={Date.now() - 61_000} />;
    case "hero":
      return <TodosScreen />;
    case "guides":
      return <GuideGallery />;
  }
}

function DocsHarness() {
  const active = signal<Screen | null>(null);
  const menu = () => (
    <View class="gap-1">
      {screens.map((name) => (
        <Text role="button" testID={`open-${name}`} onPress={() => active.set(name)}>
          {name}
        </Text>
      ))}
    </View>
  );
  return (
    <View class="flex-1 p-2">
      {active() === null ? menu() : <ActiveScreen name={active() as Screen} />}
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <DocsHarness />
  </QueryClientProvider>
));
