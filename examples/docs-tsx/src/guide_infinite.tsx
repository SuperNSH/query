import { mount, Text, View } from "nsh";
import {
  createInfiniteQuery,
  type InfiniteData,
  QueryClient,
  QueryClientProvider,
} from "nsh-query";

const client = new QueryClient();

interface FeedPage {
  items: string[];
  nextCursor: number | null;
}

function PagedFeed() {
  const feed = createInfiniteQuery<FeedPage, Error, InfiniteData<FeedPage, number>, readonly string[], number>(() => ({
    queryKey: ["feed"],
    initialPageParam: 1,
    queryFn: ({ pageParam, signal }) =>
      fetch(`https://api.example.com/feed?page=${pageParam}`, { signal }).then(
        (r) => r.json() as Promise<FeedPage>,
      ),
    getNextPageParam: (lastPage) => lastPage.nextCursor ?? undefined,
    maxPages: 5,
  }));

  return (
    <View class="gap-2">
      {feed.data?.pages.flatMap((page) => page.items).map((item) => (
        <Text>{item}</Text>
      ))}
      <Text
        role="button"
        onPress={() => {
          if (feed.hasNextPage && !feed.isFetchingNextPage) {
            void feed.fetchNextPage();
          }
        }}
      >
        {feed.isFetchingNextPage ? "Loading more..." : feed.hasNextPage ? "Load more" : "End"}
      </Text>
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <PagedFeed />
  </QueryClientProvider>
));
