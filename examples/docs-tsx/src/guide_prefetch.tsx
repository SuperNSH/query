import { Text } from "nsh";
import { createQuery, usePrefetchQuery, useQueryClient } from "nsh-query";

interface Article {
  id: string;
  title: string;
}

export function ArticleListItem(props: { id: string }) {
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
