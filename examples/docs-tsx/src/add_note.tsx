import { Text, View } from "nsh";
import { createMutation } from "nsh-query";
import { client } from "./cache";

client.setMutationDefaults(["add-note"], {
  mutationFn: async (title: string) => {
    const res = await fetch("https://api.example.com/notes", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ title }),
    });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
  },
});

export function AddNote() {
  const add = createMutation<void, Error, string>(() => ({ mutationKey: ["add-note"] }));

  return (
    <View class="gap-2">
      <Text role="button" onPress={() => add.mutate("Buy milk")}>
        Add note
      </Text>
      <Text>
        {add.isPaused
          ? "Waiting for the network..."
          : add.isError
            ? add.error.message
            : add.isSuccess
              ? "Saved"
              : ""}
      </Text>
    </View>
  );
}
