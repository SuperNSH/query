import { mount, Text } from "nsh";
import { createQuery, QueryClient, QueryClientProvider } from "nsh-query";

const client = new QueryClient();

function LiveMetrics() {
  const metrics = createQuery<{ activeUsers: number }>(() => ({
    queryKey: ["metrics"],
    queryFn: ({ signal }) =>
      fetch("https://api.example.com/metrics", { signal }).then(
        (r) => r.json() as Promise<{ activeUsers: number }>,
      ),
    staleTime: 30_000,
    gcTime: 5 * 60_000,
    refetchOnWindowFocus: true,
    refetchOnReconnect: true,
    refetchInterval: 15_000,
    refetchIntervalInBackground: false,
  }));

  return <Text>{`${metrics.data?.activeUsers ?? 0} active`}</Text>;
}

mount(() => (
  <QueryClientProvider client={client}>
    <LiveMetrics />
  </QueryClientProvider>
));
