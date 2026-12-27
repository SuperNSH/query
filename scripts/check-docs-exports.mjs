import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

function parseRustExports() {
  const source = fs.readFileSync(path.join(root, "src/lib.rs"), "utf8");
  const names = new Set();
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

function parseDtsExports(relPath) {
  const source = fs.readFileSync(path.join(root, relPath), "utf8");
  const names = new Set();
  for (const match of source.matchAll(/export\s*\{([\s\S]*?)\}\s*;/g)) {
    for (const raw of match[1].split(",")) {
      let part = raw.trim().replace(/^type\s+/, "");
      if (!part) continue;
      const aliased = part.split(/\s+as\s+/);
      const name = (aliased[1] ?? aliased[0]).trim();
      if (/^[A-Za-z_$][A-Za-z0-9_$]*$/.test(name)) names.add(name);
    }
  }
  return [...names].sort();
}

function parseTsxAdapterExports() {
  const index = fs.readFileSync(path.join(root, "tsx/index.ts"), "utf8");
  const adapter = new Set();
  const vendor = {
    queryCore: [],
    persistCore: [],
    asyncStoragePersister: [],
  };

  for (const match of index.matchAll(/export\s*\{([\s\S]*?)\}\s*from\s*"([^"]+)"\s*;/g)) {
    const from = match[2];
    for (const raw of match[1].split(",")) {
      const part = raw.trim().replace(/^type\s+/, "");
      if (!part) continue;
      const aliased = part.split(/\s+as\s+/);
      const name = (aliased[1] ?? aliased[0]).trim();
      if (!/^[A-Za-z_$][A-Za-z0-9_$]*$/.test(name)) continue;
      if (from.includes("vendor/query-async-storage-persister")) {
        vendor.asyncStoragePersister.push(name);
      } else {
        adapter.add(name);
      }
    }
  }

  const typesSource = fs.readFileSync(path.join(root, "tsx/types.ts"), "utf8");
  for (const match of typesSource.matchAll(/export\s+(?:type|interface|class|const|function)\s+([A-Za-z_$][A-Za-z0-9_$]*)/g)) {
    adapter.add(match[1]);
  }

  vendor.queryCore = parseDtsExports("tsx/vendor/query-core/index.d.ts");
  vendor.persistCore = parseDtsExports("tsx/vendor/query-persist-client-core/index.d.ts");

  return {
    adapter: [...adapter].sort(),
    queryCore: vendor.queryCore,
    persistCore: [...new Set(vendor.persistCore)].sort(),
    asyncStoragePersister: [...new Set(vendor.asyncStoragePersister)].sort(),
  };
}

function readMarkdownDir(relDir) {
  const dir = path.join(root, relDir);
  if (!fs.existsSync(dir)) return [];
  const files = [];
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      files.push(...readMarkdownDir(path.relative(root, full)));
    } else if (entry.name.endsWith(".md")) {
      files.push({
        file: path.relative(root, full),
        content: fs.readFileSync(full, "utf8"),
      });
    }
  }
  return files;
}

function findDocumented(names, docs) {
  const missing = [];
  const locations = {};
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
const tsxExports = parseTsxAdapterExports();

if (process.argv.includes("--json")) {
  const rustDocs = readMarkdownDir("site-docs/api/rust");
  const tsxDocs = readMarkdownDir("site-docs/api/tsx");
  const rust = findDocumented(rustExports, rustDocs);
  const tsxAdapter = findDocumented(tsxExports.adapter, tsxDocs);
  const tsxCore = findDocumented(tsxExports.queryCore, tsxDocs);
  const tsxPersist = findDocumented(tsxExports.persistCore, tsxDocs);
  const tsxAsync = findDocumented(tsxExports.asyncStoragePersister, tsxDocs);
  console.log(JSON.stringify({ rustExports, tsxExports, rust, tsxAdapter, tsxCore, tsxPersist, tsxAsync }, null, 2));
  process.exit(0);
}

const rustDocs = readMarkdownDir("site-docs/api/rust");
const tsxDocs = readMarkdownDir("site-docs/api/tsx");

const checks = [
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
