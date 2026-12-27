import { mount, Text, View } from "nsh";
import { createMutation, QueryClient, QueryClientProvider } from "nsh-query";

const client = new QueryClient();

function RenameUser(props: { id: string }) {
  const rename = createMutation<{ name: string }, Error, string>(() => ({
    mutationFn: (name) =>
      fetch(`https://api.example.com/users/${props.id}`, {
        method: "PATCH",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ name }),
      }).then((r) => {
        if (!r.ok) throw new Error(`HTTP ${r.status}`);
        return r.json() as Promise<{ name: string }>;
      }),
    scope: { id: `user-${props.id}` },
  }));

  return (
    <View class="gap-2">
      <Text role="button" onPress={() => rename.mutate("Ada")}>
        {rename.isPending ? "Saving..." : "Rename"}
      </Text>
      <Text>{rename.isError ? rename.error.message : (rename.data?.name ?? "")}</Text>
      <Text role="button" onPress={() => rename.reset()}>
        Reset
      </Text>
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <RenameUser id="1" />
  </QueryClientProvider>
));
