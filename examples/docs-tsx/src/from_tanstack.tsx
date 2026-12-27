import { mount, Text, View } from "nsh";
import { QueryClient, QueryClientProvider, useIsFetching, useIsRestoring, useQuery } from "nsh-query";

const client = new QueryClient();

function User() {
  const query = useQuery<{ name: string }>(() => ({
    queryKey: ["user"],
    queryFn: () => new Promise((resolve) => setTimeout(() => resolve({ name: "Ada" }), 500)),
  }));

  return (
    <View class="gap-2">
      {query.isPending ? <Text>Loading...</Text> : <Text>{query.data?.name ?? "No user"}</Text>}
    </View>
  );
}

function Banner() {
  const fetching = useIsFetching();
  const restoring = useIsRestoring();

  return (
    <View class="gap-2">
      <Text>{fetching() > 0 ? "Fetching" : "Idle"}</Text>
      <Text>{restoring() ? "Restoring..." : "Ready"}</Text>
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <View class="gap-2 p-4">
      <User />
      <Banner />
    </View>
  </QueryClientProvider>
));
