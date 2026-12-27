import { ErrorBoundary, mount, Text, View } from "nsh";
import {
  createQuery,
  QueryClient,
  QueryClientProvider,
  QueryErrorResetBoundary,
  useQueryErrorResetBoundary,
} from "nsh-query";

const client = new QueryClient();

function UserPanel() {
  const user = createQuery<{ name: string }, Error>(() => ({
    queryKey: ["profile"],
    queryFn: async ({ signal }) => {
      const res = await fetch("https://api.example.com/profile", { signal });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      return res.json() as Promise<{ name: string }>;
    },
    retry: false,
    throwOnError: true,
  }));

  return <Text>{user.data?.name ?? "Loading..."}</Text>;
}

function RetryButton(props: { reset: () => void }) {
  const boundary = useQueryErrorResetBoundary();
  return (
    <Text
      role="button"
      onPress={() => {
        boundary.reset();
        props.reset();
      }}
    >
      Try again
    </Text>
  );
}

function ProfileWithBoundary() {
  return (
    <QueryErrorResetBoundary>
      <ErrorBoundary
        fallback={(error, reset) => (
          <View class="gap-2">
            <Text>{`Failed: ${(error as Error).message}`}</Text>
            <RetryButton reset={reset} />
          </View>
        )}
      >
        <UserPanel />
      </ErrorBoundary>
    </QueryErrorResetBoundary>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <ProfileWithBoundary />
  </QueryClientProvider>
));
