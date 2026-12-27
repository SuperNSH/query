import { Text, View } from "nsh";
import { useIsFetching, useIsMutating, useQueryDiagnostics } from "nsh-query";

export function QueryDebugPanel() {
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
