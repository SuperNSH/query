import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

const root = resolve(import.meta.dir, "..");
const manifestPath = join(root, "site-docs/.doc-hashes.json");

const docSources: Record<string, string[]> = {
  "site-docs/overview.md": ["Cargo.toml", "nsh.json", "tsx/nsh.json"],
  "site-docs/get-started/quick-start.md": ["Cargo.toml", "nsh.json", "tsx/nsh.json", "examples/docs-tsx/quick_start_app.tsx", "examples/docs-tsx/src/todos.tsx", "examples/docs-tsx/src/todos_fetch.tsx", "examples/docs-rust/Cargo.toml", "examples/docs-rust/src/main.rs", "examples/docs-rust/src/todos.rs", "examples/docs-rust/src/todos_fetch.rs"],
  "site-docs/guides/fetching-data.md": ["src/query.rs", "src/client.rs", "src/status.rs", "tsx/useBaseQuery.ts", "tsx/useQuery.ts", "tsx/nsh.ts"],
  "site-docs/guides/errors.md": ["src/options.rs", "src/query.rs", "tsx/QueryErrorResetBoundary.ts", "tsx/errors.ts", "tsx/useBaseQuery.ts"],
  "site-docs/guides/keep-data-fresh.md": ["src/options.rs", "src/query.rs", "src/managers.rs", "tsx/focus.ts", "tsx/useBaseQuery.ts"],
  "site-docs/guides/related-data.md": ["src/hooks.rs", "src/query.rs", "tsx/useQueries.ts", "tsx/useBaseQuery.ts"],
  "site-docs/guides/lists.md": ["src/infinite.rs", "tsx/useInfiniteQuery.ts"],
  "site-docs/guides/mutations.md": ["src/mutation.rs", "src/client.rs", "tsx/useMutation.ts"],
  "site-docs/guides/persistence.md": ["src/persist.rs", "src/managers.rs", "tsx/persist.ts"],
  "site-docs/guides/http-caching.md": ["src/lib.rs", "src/query.rs", "Cargo.toml"],
  "site-docs/guides/troubleshooting.md": ["src/diagnostics.rs", "src/status.rs", "tsx/errors.ts", "tsx/useQueryDiagnostics.ts", "tsx/useSuspense.ts"],
  "site-docs/examples/basic.md": ["examples/docs-tsx/src/todo_app.tsx", "examples/docs-rust/src/todo_app.rs"],
};

function hashFile(relPath: string): string {
  const full = join(root, relPath);
  const content = readFileSync(full, "utf8").replace(/\r\n/g, "\n");
  const hasher = new Bun.CryptoHasher("sha256");
  hasher.update(content);
  return hasher.digest("hex");
}

function computeHashes(): Record<string, Record<string, string>> {
  const out: Record<string, Record<string, string>> = {};
  for (const [doc, sources] of Object.entries(docSources)) {
    const entries: Record<string, string> = {};
    for (const src of sources) {
      if (!existsSync(join(root, src))) {
        throw new Error(`Missing watched source "${src}" for "${doc}"`);
      }
      entries[src] = hashFile(src);
    }
    out[doc] = entries;
  }
  return out;
}

const current = computeHashes();

if (process.argv.includes("--update")) {
  writeFileSync(manifestPath, `${JSON.stringify(current, null, 2)}\n`, "utf8");
  console.log(`Updated ${manifestPath.slice(root.length + 1)} (${Object.keys(current).length} page(s))`);
  process.exit(0);
}

if (!existsSync(manifestPath)) {
  console.error("Missing site-docs/.doc-hashes.json (run: bun scripts/check-docs-freshness.ts --update)");
  process.exit(1);
}

const saved = JSON.parse(readFileSync(manifestPath, "utf8")) as Record<string, Record<string, string>>;
const stale: Array<{ doc: string; source: string; reason: string }> = [];

for (const [doc, sources] of Object.entries(current)) {
  const savedDoc = saved[doc];
  if (!savedDoc) {
    stale.push({ doc, source: "(page)", reason: "not recorded in .doc-hashes.json" });
    continue;
  }
  for (const [src, digest] of Object.entries(sources)) {
    if (!(src in savedDoc)) {
      stale.push({ doc, source: src, reason: "newly watched source" });
    } else if (savedDoc[src] !== digest) {
      stale.push({ doc, source: src, reason: "content hash changed" });
    }
  }
}

if (stale.length === 0) {
  console.log(`OK ${Object.keys(current).length} doc page(s) match their source hashes`);
  process.exit(0);
}

const strict = process.argv.includes("--strict");
for (const item of stale) {
  console.log(`::warning file=${item.doc}::Doc may be stale because ${item.source} (${item.reason})`);
}
console.log(`${stale.length} source hash change(s) detected. Review the page(s) above, then run: bun scripts/check-docs-freshness.ts --update`);
if (strict) process.exit(1);
