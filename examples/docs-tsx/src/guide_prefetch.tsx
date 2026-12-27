import { mount, Text } from "nsh";
import {
  createQuery,
  QueryClient,
  QueryClientProvider,
  usePrefetchQuery,
  useQueryClient,
} from "nsh-query";

const client = new QueryClient();

interface Article {
  id: string;
  title: string;
}

function ArticleListItem(props: { id: string }) {
  const client = useQueryClient();

  usePrefetchQuery(() => ({
    queryKey: ["article", props.id],
    queryFn: ({ signal }) =>
      fetch(`https://api.example.com/articles/${props.id}`, { signal }).then(
        (r) => r.json() as Promise<Article>,
      ),
    staleTime: 60_000,
  }));

  const article = createQuery<Article>(() => ({
    queryKey: ["article", props.id],
    queryFn: ({ signal }) =>
      fetch(`https://api.example.com/articles/${props.id}`, { signal }).then(
        (r) => r.json() as Promise<Article>,
      ),
    staleTime: 60_000,
  }));

  return (
    <Text
      role="button"
      onPress={() =>
        void client.prefetchQuery({
          queryKey: ["article-comments", props.id],
          queryFn: ({ signal }) =>
            fetch(`https://api.example.com/articles/${props.id}/comments`, { signal }).then((r) =>
              r.json(),
            ),
        })
      }
    >
      {article.data?.title ?? "Loading..."}
    </Text>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <ArticleListItem id="1" />
  </QueryClientProvider>
));
