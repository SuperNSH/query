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
import { createQuery, QueryClient, QueryClientProvider, useQueryClient } from "nsh-query";

const client = new QueryClient();

function Consumer() {
  const queryClient = useQueryClient();
  const count = createQuery<number>(() => ({
    queryKey: ["count"],
    queryFn: async () => 1,
  }));
  return (
    <View class="gap-2 p-4">
      <Text>{`${typeof queryClient.invalidateQueries}:${count.data ?? "pending"}`}</Text>
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={client}>
    <Consumer />
  </QueryClientProvider>
));
TSX
# The crate root has no #[native_module], so the TSX nshm is the tsx/ directory.
nsh init .
nsh add --path "$package/tsx"
nsh check
nsh build
sed -i.bak 's/createQuery/createQueryy/g' App.tsx
if nsh check > check.log 2>&1; then echo "nsh check accepted a misspelled import" >&2; exit 1; fi
grep -q "createQueryy" check.log
