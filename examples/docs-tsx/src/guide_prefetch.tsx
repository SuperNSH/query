import { Text } from "nsh";
import { createQuery, usePrefetchQuery, useQueryClient } from "nsh-query";

interface Article {
  id: string;
  title: string;
}

export function ArticleListItem(props: { id: string }) {
  const client = useQueryClient();

  const article = createQuery<Article>(() => ({
    queryKey: ["article", props.id],
    queryFn: async ({ signal }) => {
      const res = await fetch(`https://api.example.com/articles/${props.id}`, { signal });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      return res.json() as Promise<Article>;
    },
    staleTime: 60_000,
  }));

  usePrefetchQuery(() => ({
    queryKey: ["article-detail", props.id],
    queryFn: async ({ signal }) => {
      const res = await fetch(`https://api.example.com/articles/${props.id}/detail`, { signal });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      return res.json() as Promise<Article>;
    },
    staleTime: 60_000,
  }));

  return (
    <Text
      role="button"
      onPress={() =>
        void client
          .query({
            queryKey: ["article-comments", props.id],
            queryFn: async ({ signal }) => {
              const res = await fetch(`https://api.example.com/articles/${props.id}/comments`, {
                signal,
              });
              if (!res.ok) throw new Error(`HTTP ${res.status}`);
              return res.json();
            },
          })
          .catch(() => {})
      }
    >
      {article.data?.title ?? "Loading..."}
    </Text>
  );
}
