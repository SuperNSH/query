import { Text, View } from "nsh";
import { useQueryClient } from "nsh-query";
import { createFeed } from "./paged_feed";

export function FeedActions() {
  const client = useQueryClient();
  const feed = createFeed();
  return (
    <View class="gap-2">
      <Text role="button" onPress={() => void feed.refetch()}>
        Reload
      </Text>
      <Text role="button" onPress={() => void client.resetQueries({ queryKey: ["feed"] })}>
        Start over
      </Text>
      {feed.isFetchNextPageError ? (
        <Text role="button" onPress={() => void feed.fetchNextPage()}>
          Page failed. Try again
        </Text>
      ) : null}
    </View>
  );
}
