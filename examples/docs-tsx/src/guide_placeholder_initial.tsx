import { Text, View } from "nsh";
import { createQuery, keepPreviousData } from "nsh-query";

interface Article {
  id: string;
  title: string;
}

export function ArticleView(props: { id: string; seededAt: number }) {
  const article = createQuery<Article>(() => ({
    queryKey: ["article", props.id],
    queryFn: ({ signal }) =>
      fetch(`https://api.example.com/articles/${props.id}`, { signal }).then(
        (r) => r.json() as Promise<Article>,
      ),
    initialData: { id: props.id, title: "Draft title" },
    initialDataUpdatedAt: props.seededAt,
    staleTime: 60_000,
    placeholderData: keepPreviousData,
  }));

  return (
    <View>
      <Text>{article.data.title}</Text>
      <Text>{article.isPlaceholderData ? "Previous page" : "Current"}</Text>
    </View>
  );
}
