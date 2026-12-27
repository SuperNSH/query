import { mount, signal, Text, View } from "nsh";
import { createQuery, keepPreviousData, QueryClient, QueryClientProvider } from "nsh-query";

const client = new QueryClient();

interface Article {
  id: string;
  title: string;
}

function ArticleView(props: { id: string }) {
  const article = createQuery<Article>(() => ({
    queryKey: ["article", props.id],
    queryFn: ({ signal }) =>
      fetch(`https://api.example.com/articles/${props.id}`, { signal }).then(
        (r) => r.json() as Promise<Article>,
      ),
    staleTime: 60_000,
    placeholderData: keepPreviousData,
  }));

  return (
    <View>
      <Text>{article.data?.title ?? "Loading..."}</Text>
      <Text>{article.isPlaceholderData ? "Previous page" : "Current"}</Text>
    </View>
  );
}

function ArticleScreen() {
  const id = signal("1");

  return (
    <View class="gap-2 p-4">
      <ArticleView id={id()} />
      <Text role="button" onPress={() => id.set("2")}>
        Next article
      </Text>
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <ArticleScreen />
  </QueryClientProvider>
));
