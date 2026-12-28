import { Text } from "nsh";
import { createQuery } from "nsh-query";

export function LiveMetrics() {
  const metrics = createQuery<{ activeUsers: number }>(() => ({
    queryKey: ["metrics"],
    queryFn: ({ signal }) =>
      fetch("https://api.example.com/metrics", { signal }).then((r) => {
        if (!r.ok) throw new Error(`HTTP ${r.status}`);
        return r.json() as Promise<{ activeUsers: number }>;
      }),
    staleTime: 30_000,
    gcTime: 5 * 60_000,
    refetchOnWindowFocus: true,
    refetchOnReconnect: true,
    refetchInterval: 15_000,
    refetchIntervalInBackground: false,
  }));

  return (
    <Text>
      {metrics.isPending
        ? "Loading..."
        : metrics.isError
          ? `Error: ${metrics.error.message}`
          : `${metrics.data.activeUsers} active`}
    </Text>
  );
}
