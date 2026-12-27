import { Text, View } from "nsh";
import { createQuery } from "nsh-query";

interface Profile {
  id: string;
  name: string;
  bio: string;
}

export function ProfileNameOnly(props: { id: string }) {
  const name = createQuery<Profile, Error, string>(() => ({
    queryKey: ["profile", props.id],
    queryFn: ({ signal }) =>
      fetch(`https://api.example.com/users/${props.id}`, { signal }).then((r) => {
        if (!r.ok) throw new Error(`HTTP ${r.status}`);
        return r.json() as Promise<Profile>;
      }),
    select: (profile) => profile.name,
  }));

  return (
    <View>
      <Text>{name.data ?? "Loading..."}</Text>
      <Text>{name.isFetching ? "Syncing..." : "Idle"}</Text>
    </View>
  );
}
