import { ErrorBoundary, Text, View } from "nsh";
import {
  createQuery,
  QueryErrorResetBoundary,
  useQueryErrorResetBoundary,
} from "nsh-query";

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

  return (
    <View>
      {user.isError ? (
        <View class="gap-2">
          <Text>{user.error.message}</Text>
          <Text role="button" onPress={() => void user.refetch()}>
            Retry
          </Text>
        </View>
      ) : (
        <Text>{user.data?.name ?? "Loading..."}</Text>
      )}
    </View>
  );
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

export function ProfileWithBoundary() {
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
