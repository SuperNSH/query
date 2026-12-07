#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

version=$(cargo metadata --no-deps --format-version 1 | jq -er '.packages[] | select(.name == "nsh-query") | .version')
package=$PWD/target/package/nsh-query-$version
if [ ! -d "$package" ]; then
  [ -f "$package.crate" ] || { echo "missing $package.crate; run scripts/publish-crates.sh verify first" >&2; exit 1; }
  tar xzf "$package.crate" -C target/package
fi

app=$(mktemp -d)
trap 'rm -rf "$app"' EXIT
cd "$app"
echo '{ "name": "consumer", "id": "dev.supernsh.consumer", "entry": "App.tsx" }' > nsh.json
cat > App.tsx <<'TSX'
import { mount, Text, View } from "nsh";
import { createMutation, createQuery, QueryClient, QueryClientProvider, useQuery } from "nsh-query";

const client = new QueryClient();

function Consumer() {
  const count = createQuery<number>(() => ({
    queryKey: ["count"],
    queryFn: async () => 1,
  }));
  const label = useQuery<number>(() => ({
    queryKey: ["label"],
    queryFn: async () => 2,
  }));
  const save = createMutation<number, Error, number>(() => ({
    mutationFn: async (value: number) => value,
  }));
  return (
    <View class="gap-2 p-4">
      <Text>{`count ${count.data ?? 0} label ${label.data ?? 0}`}</Text>
      <Text role="button" onPress={() => save.mutate(1)}>Save</Text>
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <Consumer />
  </QueryClientProvider>
));
TSX
nsh init .
nsh add --path "$package/tsx"
nsh check
nsh build
sed -i.bak 's/createMutation/createMutationn/g' App.tsx
if nsh check > check.log 2>&1; then echo "nsh check accepted a misspelled import" >&2; exit 1; fi
grep -q "createMutationn" check.log
