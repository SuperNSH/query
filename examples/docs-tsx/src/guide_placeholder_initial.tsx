import { Text, View } from "nsh";
import { createQuery, keepPreviousData } from "nsh-query";

interface Article {
  id: string;
  title: string;
}

export function ArticleView(props: { id: string }) {
  const article = createQuery<Article>(() => ({
    queryKey: ["article", props.id],
    queryFn: ({ signal }) =>
      fetch(`https://api.example.com/articles/${props.id}`, { signal }).then((r) => {
        if (!r.ok) throw new Error(`HTTP ${r.status}`);
        return r.json() as Promise<Article>;
      }),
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
