import { mount, signal, Text, View } from "nsh";
import { QueryClient, QueryClientProvider } from "nsh-query";
import { AuthenticatedProfile } from "./src/auth_refresh";
import { DebouncedSearch } from "./src/debounced_search";
import { QueryDebugPanel } from "./src/guide_diagnostics";
import { UserProjects } from "./src/guide_dependent_parallel";
import { ProfileWithBoundary } from "./src/guide_error_boundary";
import { PagedFeed } from "./src/guide_infinite";
import { ArticleInitialDataView } from "./src/guide_initial_data";
import { AddAndPatchTodo } from "./src/guide_invalidation";
import { RenameUser } from "./src/guide_mutations";
import { OfflineBanner } from "./src/guide_offline";
import { ToggleTodo } from "./src/guide_optimistic";
import { PersistedRoot } from "./src/guide_persistence";
import { ArticleView } from "./src/guide_placeholder_initial";
import { ArticleListItem } from "./src/guide_prefetch";
import { AddTodoButton } from "./src/guide_queries_and_mutations";
import { UserProfile } from "./src/guide_query_fn";
import { OpenTodoCount } from "./src/guide_query_keys";
import { ResilientProfile } from "./src/guide_retries";
import { ProfileNameOnly } from "./src/guide_select_fine";
import { LiveMetrics } from "./src/guide_stale_refetch";
import { StatusScreen } from "./src/guide_status";
import { TodosScreen } from "./src/hero";
import { InfiniteFeed } from "./src/infinite_feed";
import { OfflineNotesApp } from "./src/offline_notes";
import { QuickStartApp } from "./src/quick_start";
import { QuickStartFetchApp } from "./src/quick_start_fetch";
import { TodoApp } from "./src/todo_app";

const client = new QueryClient();

const screens = [
  "quick-start",
  "quick-start-fetch",
  "todo-app",
  "infinite-feed",
  "debounced-search",
  "offline-notes",
  "auth-refresh",
  "hero",
  "guides",
] as const;

type Screen = (typeof screens)[number];

function GuideGallery() {
  return (
    <View>
      <OpenTodoCount />
      <UserProfile id="1" />
      <StatusScreen />
      <LiveMetrics />
      <ResilientProfile id="1" />
      <UserProjects userId="1" />
      <ProfileNameOnly id="1" />
      <ArticleView id="1" />
      <ArticleInitialDataView id="1" seededAt={Date.now()} />
      <PagedFeed />
      <RenameUser id="1" />
      <AddAndPatchTodo />
      <ToggleTodo todo={{ id: "1", title: "Demo", done: false }} />
      <ArticleListItem id="1" />
      <OfflineBanner />
      <PersistedRoot><Text>persisted</Text></PersistedRoot>
      <ProfileWithBoundary />
      <QueryDebugPanel />
      <AddTodoButton />
    </View>
  );
}

function DocsHarness() {
  const active = signal<Screen | null>(null);
  return (
    <View class="flex-1 p-2">
      {active() === null ? (
        <View class="gap-1">
          {screens.map((name) => (
            <Text role="button" testID={`open-${name}`} onPress={() => active.set(name)}>
              {name}
            </Text>
          ))}
        </View>
      ) : active() === "quick-start" ? (
        <QuickStartApp />
      ) : active() === "quick-start-fetch" ? (
        <QuickStartFetchApp />
      ) : active() === "todo-app" ? (
        <TodoApp />
      ) : active() === "infinite-feed" ? (
        <InfiniteFeed />
      ) : active() === "debounced-search" ? (
        <DebouncedSearch />
      ) : active() === "offline-notes" ? (
        <OfflineNotesApp />
      ) : active() === "auth-refresh" ? (
        <AuthenticatedProfile />
      ) : active() === "hero" ? (
        <TodosScreen />
      ) : (
        <GuideGallery />
      )}
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <DocsHarness />
  </QueryClientProvider>
));
