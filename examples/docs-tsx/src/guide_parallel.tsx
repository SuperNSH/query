import { Text, View } from "nsh";
import { createQuery } from "nsh-query";

async function getCount(path: string, signal: AbortSignal): Promise<number> {
  const res = await fetch(`https://api.example.com/${path}`, { signal });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  const items = (await res.json()) as string[];
  return items.length;
}

export function Dashboard() {
  const messages = createQuery<number>(() => ({
    queryKey: ["messages"],
    queryFn: ({ signal }) => getCount("messages", signal),
  }));
  const alerts = createQuery<number>(() => ({
    queryKey: ["alerts"],
    queryFn: ({ signal }) => getCount("alerts", signal),
  }));

  return (
    <View>
      <Text>{messages.isSuccess ? `${messages.data} messages` : "..."}</Text>
      <Text>{alerts.isSuccess ? `${alerts.data} alerts` : "..."}</Text>
    </View>
  );
}
