import { mount, signal, Text, View } from "nsh";
import { createQuery, QueryClient, QueryClientProvider, useQueryClient } from "nsh-query";

class AuthError extends Error {
  constructor(readonly status: number) {
    super(`HTTP ${status}`);
  }
}

const API = "https://api.example.com";
const queryClient = new QueryClient();

let accessToken: string | null = "expired-token";
let sessionEpoch = 0;
let refreshInFlight: Promise<string | null> | null = null;

async function refreshToken(): Promise<string | null> {
  if (!refreshInFlight) {
    const epoch = sessionEpoch;
    refreshInFlight = fetch(`${API}/auth/refresh`, { method: "POST" })
      .then(async (res) => {
        if (!res.ok) return null;
        const body = (await res.json()) as { accessToken: string };
        if (epoch !== sessionEpoch) return null;
        accessToken = body.accessToken;
        return accessToken;
      })
      .finally(() => {
        refreshInFlight = null;
      });
  }
  return refreshInFlight;
}

async function fetchWithAuth<T>(path: string, signal: AbortSignal): Promise<T> {
  const send = () =>
    fetch(`${API}${path}`, {
      signal,
      headers: accessToken ? { authorization: `Bearer ${accessToken}` } : {},
    });

  let res = await send();
  if (res.status === 401) {
    const next = await refreshToken();
    if (!next) throw new AuthError(401);
    res = await send();
  }
  if (!res.ok) throw new AuthError(res.status);
  return res.json() as Promise<T>;
}

function AuthenticatedProfile() {
  const client = useQueryClient();
  const signedOut = signal(false);

  const profile = createQuery<{ name: string }, AuthError>(() => ({
    queryKey: ["me"],
    queryFn: ({ signal }) => fetchWithAuth<{ name: string }>("/me", signal),
    enabled: !signedOut(),
    retry: (failureCount, error) => error.status !== 401 && error.status !== 403 && failureCount < 2,
  }));

  const signOut = () => {
    sessionEpoch += 1;
    accessToken = null;
    signedOut.set(true);
    void client.cancelQueries();
    client.clear();
  };

  return (
    <View class="gap-2 p-4">
      <Text>
        {signedOut()
          ? "Signed out"
          : profile.isPending
            ? "Loading..."
            : profile.isError
              ? `Auth error: ${profile.error.message}`
              : profile.data.name}
      </Text>
      <Text role="button" testID="sign-out" onPress={signOut}>
        Sign out
      </Text>
      <Text role="button" testID="sign-in" onPress={() => signedOut.set(false)}>
        Sign in again
      </Text>
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={queryClient}>
    <AuthenticatedProfile />
  </QueryClientProvider>
));
