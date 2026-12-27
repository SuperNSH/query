import { cleanup, effect, mount, signal, Text, View } from "nsh";
import { Input } from "nsh/base";
import {
  createQuery,
  keepPreviousData,
  QueryClient,
  QueryClientProvider,
  skipToken,
} from "nsh-query";

interface SearchResult {
  id: string;
  title: string;
}

const API = "https://api.example.com";
const queryClient = new QueryClient();

export function DebouncedSearch() {
  const input = signal("");
  const debounced = signal("");

  effect(() => {
    const term = input().trim();
    const timer = setTimeout(() => debounced.set(term), 250);
    cleanup(() => clearTimeout(timer));
  });

  const results = createQuery<SearchResult[], Error>(() => ({
    queryKey: ["search", debounced()],
    queryFn: debounced()
      ? async ({ signal }) => {
          const url = `${API}/search?q=${encodeURIComponent(debounced())}`;
          const res = await fetch(url, { signal });
          if (!res.ok) throw new Error(`HTTP ${res.status}`);
          return res.json() as Promise<SearchResult[]>;
        }
      : skipToken,
    placeholderData: keepPreviousData,
    staleTime: 30_000,
  }));

  return (
    <View class="flex-1 gap-3 p-4">
      <Input
        accessibilityLabel="Search"
        placeholder="Search..."
        value={input()}
        onChange={(event) => input.set(event.value)}
      />
      <Text>
        {!debounced()
          ? "Type to search"
          : results.isPending
            ? "Searching..."
            : results.isError
              ? `Error: ${results.error.message}`
              : results.isPlaceholderData
                ? "Updating results..."
                : `${results.data.length} results`}
      </Text>
      {results.data?.map((item) => (
        <Text>{item.title}</Text>
      ))}
    </View>
  );
}

export function mountDebouncedSearch() {
  mount(() => (
    <QueryClientProvider client={queryClient}>
      <DebouncedSearch />
    </QueryClientProvider>
  ));
}
