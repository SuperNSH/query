import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join, relative, resolve } from "node:path";

const root = resolve(import.meta.dir, "..");
const allowlistPath = join(root, "scripts/api-allowlist.json");

interface ApiAllowlist {
  rust?: Record<string, string[]>;
  tsx?: {
    queryCore?: string[];
    persistCore?: string[];
    asyncStoragePersister?: string[];
  };
}

interface DocFile {
  file: string;
  content: string;
}

interface CheckResult {
  missing: string[];
  locations: Record<string, string[]>;
}

const UPSTREAM_RUST_MODULES = new Set(["gpui_query", "gpui_query_http"]);

function loadAllowlist(): ApiAllowlist | null {
  if (!existsSync(allowlistPath)) return null;
  return JSON.parse(readFileSync(allowlistPath, "utf8")) as ApiAllowlist;
}

function applyAllowlist(
  names: string[],
  allow: string[] | undefined,
  label: string,
  driftErrors: string[],
): string[] {
  if (!allow) return names;
  const available = new Set(names);
  for (const name of allow) {
    if (!available.has(name)) {
      driftErrors.push(`scripts/api-allowlist.json: "${name}" not found in ${label}`);
    }
  }
  const allowed = new Set(allow);
  return names.filter((name) => allowed.has(name));
}

function parseRustExports(allowlist: ApiAllowlist | null, driftErrors: string[]): string[] {
  const source = readFileSync(join(root, "src/lib.rs"), "utf8");
  const names = new Set<string>();
  const moduleNames = new Map<string, string[]>();
  for (const match of source.matchAll(
    /pub\s+use\s+([a-z0-9_]+)::(?:\{([\s\S]*?)\}|([A-Za-z_][A-Za-z0-9_]*(?:\s+as\s+[A-Za-z_][A-Za-z0-9_]*)?))\s*;/g,
  )) {
    const mod = match[1];
    const items = moduleNames.get(mod) ?? [];
    const rawList = match[2] ?? match[3] ?? "";
    for (const raw of rawList.split(",")) {
      const part = raw.trim();
      if (!part) continue;
      const aliased = part.split(/\s+as\s+/);
      const name = (aliased[1] ?? aliased[0]).trim();
      if (!/^[A-Za-z_][A-Za-z0-9_]*$/.test(name)) continue;
      items.push(name);
    }
    moduleNames.set(mod, items);
  }
  for (const [mod, items] of moduleNames) {
    const filtered = UPSTREAM_RUST_MODULES.has(mod)
      ? applyAllowlist(items, allowlist?.rust?.[mod], `rust.${mod}`, driftErrors)
      : items;
    for (const name of filtered) names.add(name);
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

function parseTsxExports(allowlist: ApiAllowlist | null, driftErrors: string[]) {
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
    queryCore: applyAllowlist(
      parseDtsExports("tsx/vendor/query-core/index.d.ts"),
      allowlist?.tsx?.queryCore,
      "tsx.queryCore",
      driftErrors,
    ),
    persistCore: applyAllowlist(
      [...new Set(parseDtsExports("tsx/vendor/query-persist-client-core/index.d.ts"))].sort(),
      allowlist?.tsx?.persistCore,
      "tsx.persistCore",
      driftErrors,
    ),
    asyncStoragePersister: applyAllowlist(
      [...new Set(asyncStoragePersister)].sort(),
      allowlist?.tsx?.asyncStoragePersister,
      "tsx.asyncStoragePersister",
      driftErrors,
    ),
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

const driftErrors: string[] = [];
const allowlist = loadAllowlist();
const rustExports = parseRustExports(allowlist, driftErrors);
const tsxExports = parseTsxExports(allowlist, driftErrors);
const rustDocs = readMarkdownDir("site-docs/api/rust");
const tsxDocs = readMarkdownDir("site-docs/api/tsx");

if (driftErrors.length > 0) {
  console.error(`API allowlist drift (${driftErrors.length} error(s)):`);
  for (const err of driftErrors) console.error(`  - ${err}`);
  process.exit(1);
}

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
