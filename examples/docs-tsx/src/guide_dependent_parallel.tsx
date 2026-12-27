import { mount, signal, Text, View } from "nsh";
import { createQueries, createQuery, QueryClient, QueryClientProvider, skipToken } from "nsh-query";

const client = new QueryClient();

interface User {
  id: string;
  name: string;
}

function UserProjects(props: { userId: string | null }) {
  const user = createQuery<User>(() => ({
    queryKey: ["user", props.userId],
    queryFn: props.userId
      ? ({ signal }) =>
          fetch(`https://api.example.com/users/${props.userId}`, { signal }).then(
            (r) => r.json() as Promise<User>,
          )
      : skipToken,
  }));

  const details = createQueries(() => ({
    queries: ["summary", "settings"].map((section) => ({
      queryKey: ["user", user.data?.id, section],
      queryFn: ({ signal }: { signal: AbortSignal }) =>
        fetch(`https://api.example.com/users/${user.data?.id}/${section}`, { signal }).then(
          (r) => r.json() as Promise<{ label: string }>,
        ),
      select: (data: { label: string }) => data.label,
      enabled: Boolean(user.data?.id),
    })),
  }));

  return (
    <View>
      <Text>{user.data?.name ?? "No user"}</Text>
      <Text>{details[0]?.data ?? "..."}</Text>
      <Text>{details[1]?.data ?? "..."}</Text>
    </View>
  );
}

function ProjectsScreen() {
  const userId = signal<string | null>(null);

  return (
    <View class="gap-2 p-4">
      <Text role="button" onPress={() => userId.set("1")}>
        Load user
      </Text>
      <UserProjects userId={userId()} />
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <ProjectsScreen />
  </QueryClientProvider>
));
