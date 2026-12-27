import { mount, Text, View } from "nsh";
import { createQuery, QueryClient, QueryClientProvider, useIsFetching } from "nsh-query";

const client = new QueryClient();

function User() {
  const query = createQuery<{ name: string }>(() => ({
    queryKey: ["user"],
    queryFn: async () => ({ name: "Ada" }),
  }));
  const fetching = useIsFetching();

  return (
    <View class="gap-2 p-4">
      <Text>{query.isPending ? "Loading..." : (query.data?.name ?? "No user")}</Text>
      <Text>{fetching() > 0 ? "Fetching" : "Idle"}</Text>
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <User />
  </QueryClientProvider>
));
