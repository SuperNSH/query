import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join, relative, resolve } from "node:path";

const root = resolve(import.meta.dir, "..");

interface DocFile {
  file: string;
  content: string;
}

interface CheckResult {
  missing: string[];
  locations: Record<string, string[]>;
}

function parseRustExports(): string[] {
  const source = readFileSync(join(root, "src/lib.rs"), "utf8");
  const names = new Set<string>();
  for (const match of source.matchAll(/pub\s+use\s+[^;]*?\{([\s\S]*?)\}\s*;/g)) {
    for (const raw of match[1].split(",")) {
      const part = raw.trim();
      if (!part) continue;
      const aliased = part.split(/\s+as\s+/);
      const name = (aliased[1] ?? aliased[0]).trim();
      if (/^[A-Za-z_][A-Za-z0-9_]*$/.test(name)) names.add(name);
    }
  }
  return [...names].sort();
}

function parseDtsExports(relPath: string): string[] {
  const source = readFileSync(join(root, relPath), "utf8");
  const names = new Set<string>();
  for (const match of source.matchAll(/export\s*\{([\s\S]*?)\}\s*;/g)) {
    for (const raw of match[1].split(",")) {
      const part = raw.trim().replace(/^type\s+/, "");
      if (!part) continue;
      const aliased = part.split(/\s+as\s+/);
      const name = (aliased[1] ?? aliased[0]).trim();
      if (/^[A-Za-z_$][A-Za-z0-9_$]*$/.test(name)) names.add(name);
    }
  }
  return [...names].sort();
}

function parseTsxExports() {
  const index = readFileSync(join(root, "tsx/index.ts"), "utf8");
  const adapter = new Set<string>();
  const asyncStoragePersister: string[] = [];

  for (const match of index.matchAll(/export\s*\{([\s\S]*?)\}\s*from\s*"([^"]+)"\s*;/g)) {
    const from = match[2];
    for (const raw of match[1].split(",")) {
      const part = raw.trim().replace(/^type\s+/, "");
      if (!part) continue;
      const aliased = part.split(/\s+as\s+/);
      const name = (aliased[1] ?? aliased[0]).trim();
      if (!/^[A-Za-z_$][A-Za-z0-9_$]*$/.test(name)) continue;
      if (from.includes("vendor/query-async-storage-persister")) {
        asyncStoragePersister.push(name);
      } else {
        adapter.add(name);
      }
    }
  }

  const typesSource = readFileSync(join(root, "tsx/types.ts"), "utf8");
  for (const match of typesSource.matchAll(/export\s+(?:type|interface|class|const|function)\s+([A-Za-z_$][A-Za-z0-9_$]*)/g)) {
    adapter.add(match[1]);
  }

  return {
    adapter: [...adapter].sort(),
    queryCore: parseDtsExports("tsx/vendor/query-core/index.d.ts"),
    persistCore: [...new Set(parseDtsExports("tsx/vendor/query-persist-client-core/index.d.ts"))].sort(),
    asyncStoragePersister: [...new Set(asyncStoragePersister)].sort(),
  };
}

function readMarkdownDir(relDir: string): DocFile[] {
  const dir = join(root, relDir);
  if (!existsSync(dir)) return [];
  const files: DocFile[] = [];
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const full = join(dir, entry.name);
    if (entry.isDirectory()) {
      files.push(...readMarkdownDir(relative(root, full)));
    } else if (entry.name.endsWith(".md")) {
      files.push({
        file: relative(root, full),
        content: readFileSync(full, "utf8"),
      });
    }
  }
  return files;
}

function findDocumented(names: string[], docs: DocFile[]): CheckResult {
  const missing: string[] = [];
  const locations: Record<string, string[]> = {};
  for (const name of names) {
    const pattern = new RegExp(`\`(?:type\\s+)?${name.replace(/\$/g, "\\$")}(?:\\b|[^A-Za-z0-9_$])`);
    const found = docs.filter((doc) => pattern.test(doc.content)).map((doc) => doc.file);
    if (found.length === 0) {
      missing.push(name);
    } else {
      locations[name] = found;
    }
  }
  return { missing, locations };
}

const rustExports = parseRustExports();
const tsxExports = parseTsxExports();
const rustDocs = readMarkdownDir("site-docs/api/rust");
const tsxDocs = readMarkdownDir("site-docs/api/tsx");

if (process.argv.includes("--json")) {
  console.log(
    JSON.stringify(
      {
        rustExports,
        tsxExports,
        rust: findDocumented(rustExports, rustDocs),
        tsxAdapter: findDocumented(tsxExports.adapter, tsxDocs),
        tsxCore: findDocumented(tsxExports.queryCore, tsxDocs),
        tsxPersist: findDocumented(tsxExports.persistCore, tsxDocs),
        tsxAsync: findDocumented(tsxExports.asyncStoragePersister, tsxDocs),
      },
      null,
      2,
    ),
  );
  process.exit(0);
}

const checks: Array<[string, CheckResult, number]> = [
  ["Rust (src/lib.rs)", findDocumented(rustExports, rustDocs), rustExports.length],
  ["TSX adapter (tsx/)", findDocumented(tsxExports.adapter, tsxDocs), tsxExports.adapter.length],
  ["TSX vendored @tanstack/query-core", findDocumented(tsxExports.queryCore, tsxDocs), tsxExports.queryCore.length],
  ["TSX vendored @tanstack/query-persist-client-core", findDocumented(tsxExports.persistCore, tsxDocs), tsxExports.persistCore.length],
  ["TSX vendored @tanstack/query-async-storage-persister", findDocumented(tsxExports.asyncStoragePersister, tsxDocs), tsxExports.asyncStoragePersister.length],
];

let failed = false;
for (const [label, result, total] of checks) {
  if (result.missing.length > 0) {
    failed = true;
    console.error(`MISSING ${result.missing.length}/${total} in ${label}:`);
    for (const name of result.missing) console.error(`  - ${name}`);
  } else {
    console.log(`OK ${total}/${total} in ${label}`);
  }
}

if (failed) process.exit(1);
