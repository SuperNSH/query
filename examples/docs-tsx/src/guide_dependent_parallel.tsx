import { Text, View } from "nsh";
import { createQueries, createQuery, skipToken } from "nsh-query";

interface User {
  id: string;
  name: string;
}

export function UserProjects(props: { userId: string | null }) {
  const user = createQuery<User>(() => ({
    queryKey: ["user", props.userId],
    queryFn: props.userId
      ? ({ signal }) =>
          fetch(`https://api.example.com/users/${props.userId}`, { signal }).then((r) => {
            if (!r.ok) throw new Error(`HTTP ${r.status}`);
            return r.json() as Promise<User>;
          })
      : skipToken,
  }));

  const details = createQueries(() => ({
    queries: ["summary", "settings"].map((section) => ({
      queryKey: ["user", user.data?.id, section],
      queryFn: ({ signal }: { signal: AbortSignal }) =>
        fetch(`https://api.example.com/users/${user.data?.id}/${section}`, { signal }).then((r) => {
          if (!r.ok) throw new Error(`HTTP ${r.status}`);
          return r.json() as Promise<{ label: string }>;
        }),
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
