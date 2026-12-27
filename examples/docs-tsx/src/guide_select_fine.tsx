import { mount, Text, View } from "nsh";
import { createQuery, QueryClient, QueryClientProvider } from "nsh-query";

const client = new QueryClient();

interface Profile {
  id: string;
  name: string;
  bio: string;
}

function ProfileNameOnly(props: { id: string }) {
  const name = createQuery<Profile, Error, string>(() => ({
    queryKey: ["profile", props.id],
    queryFn: ({ signal }) =>
      fetch(`https://api.example.com/users/${props.id}`, { signal }).then(
        (r) => r.json() as Promise<Profile>,
      ),
    select: (profile) => profile.name,
  }));

  return (
    <View>
      <Text>{name.data ?? "Loading..."}</Text>
      <Text>{name.isFetching ? "Syncing..." : "Idle"}</Text>
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <ProfileNameOnly id="1" />
  </QueryClientProvider>
));
