import { mount, Text, View } from "nsh";
import {
  createQuery,
  QueryClient,
  QueryClientProvider,
  useIsFetching,
  useIsMutating,
  useQueryDiagnostics,
} from "nsh-query";

const client = new QueryClient();

function QueryDebugPanel() {
  const diagnostics = useQueryDiagnostics();
  const fetching = useIsFetching();
  const mutating = useIsMutating();

  return (
    <View class="gap-1">
      <Text>{`Fetching: ${fetching()}, Mutating: ${mutating()}`}</Text>
      <Text>{`${diagnostics().queries.length} queries, ${diagnostics().mutations.length} mutations`}</Text>
      {diagnostics().queries.map((entry) => (
        <Text>{`${entry.queryHash}: ${entry.status}/${entry.fetchStatus} (obs=${entry.observers})`}</Text>
      ))}
    </View>
  );
}

function DiagnosticsScreen() {
  const greeting = createQuery(() => ({ queryKey: ["greeting"], queryFn: async () => "Hello" }));

  return (
    <View class="gap-2 p-4">
      <Text>{greeting.data ?? "..."}</Text>
      <QueryDebugPanel />
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <DiagnosticsScreen />
  </QueryClientProvider>
));
