import { Text } from "nsh";
import { createQuery, useQueryClient } from "nsh-query";

interface Article {
  title: string;
}

async function fetchArticle(id: string, signal: AbortSignal): Promise<Article> {
  const res = await fetch(`https://api.example.com/articles/${id}`, { signal });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.json() as Promise<Article>;
}

function articleOptions(id: string) {
  return {
    queryKey: ["article", id],
    queryFn: ({ signal }: { signal: AbortSignal }) => fetchArticle(id, signal),
    staleTime: 60_000,
  };
}

export function ArticleRow(props: { id: string }) {
  const client = useQueryClient();
  const prefetch = () => void client.query(articleOptions(props.id)).catch(() => {});
  return (
    <Text role="button" onPress={prefetch}>
      Read the article
    </Text>
  );
}

export function ArticleScreen(props: { id: string }) {
  const article = createQuery<Article>(() => articleOptions(props.id));
  return <Text>{article.data?.title ?? "Loading..."}</Text>;
}
