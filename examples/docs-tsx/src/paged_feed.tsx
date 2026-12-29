import { Text, View } from "nsh";
import { createInfiniteQuery, type InfiniteData } from "nsh-query";

interface FeedPage {
  items: string[];
  nextCursor: number | null;
}

export function createFeed() {
  return createInfiniteQuery<FeedPage, Error, InfiniteData<FeedPage, number>, readonly string[], number>(() => ({
    queryKey: ["feed"],
    initialPageParam: 1,
    queryFn: async ({ pageParam, signal }) => {
      const res = await fetch(`https://api.example.com/feed?page=${pageParam}`, { signal });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      return res.json() as Promise<FeedPage>;
    },
    getNextPageParam: (lastPage) => lastPage.nextCursor ?? undefined,
    maxPages: 5,
  }));
}

export function PagedFeed() {
  const feed = createFeed();
  const loadMore = () => {
    if (feed.hasNextPage && !feed.isFetchingNextPage) void feed.fetchNextPage();
  };
  return (
    <View class="gap-2">
      {feed.data?.pages.flatMap((page) => page.items).map((item) => (
        <Text>{item}</Text>
      ))}
      <Text role="button" onPress={loadMore}>
        {feed.isFetchingNextPage ? "Loading more..." : feed.hasNextPage ? "Load more" : "End"}
      </Text>
    </View>
  );
}
