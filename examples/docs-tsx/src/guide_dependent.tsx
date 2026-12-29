import { Text } from "nsh";
import { createQuery } from "nsh-query";

async function getJson<T>(path: string, signal: AbortSignal): Promise<T> {
  const res = await fetch(`https://api.example.com/${path}`, { signal });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.json() as Promise<T>;
}

export function UserSummary(props: { id: string }) {
  const user = createQuery<{ id: string; name: string }>(() => ({
    queryKey: ["user", props.id],
    queryFn: ({ signal }) => getJson(`users/${props.id}`, signal),
  }));

  const summary = createQuery<{ label: string }>(() => ({
    queryKey: ["user-summary", user.data?.id],
    queryFn: ({ signal }) => getJson(`users/${user.data?.id}/summary`, signal),
    enabled: user.data !== undefined,
  }));

  return (
    <Text>
      {user.data
        ? `${user.data.name}: ${summary.data?.label ?? "loading summary..."}`
        : "Loading user..."}
    </Text>
  );
}
