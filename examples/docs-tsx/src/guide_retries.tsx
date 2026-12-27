import { Text } from "nsh";
import { createQuery } from "nsh-query";

class HttpError extends Error {
  constructor(readonly status: number) {
    super(`HTTP ${status}`);
  }
}

export function ResilientProfile(props: { id: string }) {
  const profile = createQuery<{ name: string }, HttpError>(() => ({
    queryKey: ["profile", props.id],
    queryFn: async ({ signal }) => {
      const res = await fetch(`https://api.example.com/users/${props.id}`, { signal });
      if (!res.ok) throw new HttpError(res.status);
      return res.json() as Promise<{ name: string }>;
    },
    retry: (failureCount, error) => error.status !== 404 && failureCount < 3,
    retryDelay: (attempt) => Math.min(1000 * 2 ** attempt, 10_000),
  }));

  return (
    <Text>
      {profile.isError
        ? profile.error.message
        : profile.data?.name ?? `Attempt ${profile.failureCount + 1}`}
    </Text>
  );
}
