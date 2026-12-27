import { mount, Text, View } from "nsh";
import {
  createInfiniteQuery,
  type InfiniteData,
  QueryClient,
  QueryClientProvider,
  useQueryClient,
} from "nsh-query";

interface Post {
  id: string;
  title: string;
}

interface FeedPage {
  items: Post[];
  nextCursor: string | null;
}

const API = "https://api.example.com";
const queryClient = new QueryClient();

function InfiniteFeed() {
  const client = useQueryClient();
  const feed = createInfiniteQuery<
    FeedPage,
    Error,
    InfiniteData<FeedPage, string | null>,
    readonly string[],
    string | null
  >(() => ({
    queryKey: ["feed"],
    initialPageParam: null,
    queryFn: async ({ pageParam, signal }) => {
      const url = pageParam
        ? `${API}/feed?cursor=${encodeURIComponent(pageParam)}`
        : `${API}/feed`;
      const res = await fetch(url, { signal });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      return res.json() as Promise<FeedPage>;
    },
    getNextPageParam: (lastPage) => lastPage.nextCursor ?? undefined,
    maxPages: 5,
  }));

  const items = () => feed.data?.pages.flatMap((page) => page.items) ?? [];

  return (
    <View class="flex-1 gap-3 p-4">
      <View class="flex-row gap-3">
        <Text role="button" testID="refresh-feed" onPress={() => void client.resetQueries({ queryKey: ["feed"] })}>
          Refresh
        </Text>
        <Text>{feed.isRefetching ? "Refreshing..." : `${items().length} posts`}</Text>
      </View>
      <Text>
        {feed.isPending
          ? "Loading feed..."
          : feed.isError && items().length === 0
            ? `Failed: ${feed.error.message}`
            : ""}
      </Text>
      {items().map((post) => (
        <Text>{post.title}</Text>
      ))}
      <Text>{feed.isFetchNextPageError ? `Next page failed: ${feed.error?.message}` : ""}</Text>
      <Text
        role="button"
        testID="load-more"
        onPress={() => {
          if (feed.hasNextPage && !feed.isFetchingNextPage) {
            void feed.fetchNextPage();
          }
        }}
      >
        {feed.isFetchingNextPage
          ? "Loading more..."
          : feed.hasNextPage
            ? "Load more"
            : "End of feed"}
      </Text>
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={queryClient}>
    <InfiniteFeed />
  </QueryClientProvider>
));
