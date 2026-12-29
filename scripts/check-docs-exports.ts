import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";

const root = resolve(import.meta.dir, "..");
const allowlistPath = join(root, "scripts/api-allowlist.json");

interface AllowedItem {
  name: string;
  signature?: string;
}

interface ApiAllowlist {
  tsx: { items: AllowedItem[] };
  rust: { items: AllowedItem[] };
}

interface Entry {
  summary: string;
  signatures: string[];
  rows: string[][];
}

interface Export {
  name: string;
  runtime: boolean;
  signature?: string;
  source: boolean;
}

function read(relPath: string): string {
  return readFileSync(join(root, relPath), "utf8").replace(/\r\n/g, "\n");
}

function squash(text: string): string {
  return text
    .replace(/\/\*[\s\S]*?\*\//g, "")
    .replace(/(^|\s)\/\/[^\n]*/g, "$1")
    .replace(/\bcrate::(?:[a-z0-9_]+::)*/g, "")
    .replace(/\bmut self\b/g, "self")
    .replace(/'([^'"\n]*)'/g, (whole, inner: string) => (/^[\w-]+$/.test(inner) ? `"${inner}"` : whole))
    .replace(/\s+/g, "")
    .replace(/[,;]([)>}\]])/g, "$1")
    .replace(/,\{/g, "{");
}

function codeSpans(text: string): string[] {
  return [...text.matchAll(/(?<!`)(`+)(?!`)([\s\S]*?[^`])\1(?!`)/g)].map((match) => match[2].trim().replace(/\\\|/g, "|"));
}

function cells(line: string): string[] {
  return line.split(/(?<!\\)\|/).slice(1, -1).map((part) => part.trim());
}

function parseEntries(markdown: string): Map<string, Entry> {
  const entries = new Map<string, Entry>();
  let current: Entry | null = null;
  let header: string[] = [];
  let listing = false;
  let fenced = false;
  for (const line of markdown.split("\n")) {
    if (line.startsWith("```")) fenced = !fenced;
    if (fenced) continue;
    const heading = line.match(/^### `([^`]+)`/);
    if (heading) {
      current = { summary: "", signatures: [], rows: [] };
      entries.set(heading[1], current);
      header = [];
      listing = false;
      continue;
    }
    if (line.startsWith("## ")) current = null;
    if (line.startsWith("|")) {
      const row = cells(line);
      if (row.every((part) => /^-+$/.test(part))) continue;
      if (header.length === 0) header = row;
      else if (header[0] === "Type") {
        entries.set(codeSpans(row[0])[0], { summary: row[2], signatures: row[1].split("<br>").flatMap(codeSpans), rows: [] });
      } else current?.rows.push(row);
      continue;
    }
    header = [];
    if (!current || !line.trim()) continue;
    const alias = line.match(/^`(\w+)` is the same function under/);
    if (alias) {
      entries.set(alias[1], { summary: line, signatures: codeSpans(line).slice(1), rows: [] });
      continue;
    }
    if (line.startsWith("**Signature:**")) current.signatures.push(...codeSpans(line));
    else if (line.startsWith("**Signatures:**")) listing = true;
    else if (listing && line.startsWith("- ")) current.signatures.push(...codeSpans(line));
    else {
      listing = false;
      if (!current.summary && current.signatures.length === 0 && !line.startsWith("**")) current.summary = line.trim();
    }
  }
  return entries;
}

function rustExports(allowlist: ApiAllowlist): Export[] {
  const allowed = new Map(allowlist.rust.items.map((item) => [item.name, item]));
  const out: Export[] = [];
  for (const match of read("src/lib.rs").matchAll(/pub use (\w+)::(?:\{([^}]*)\}|(\w+));/g)) {
    const own = existsSync(join(root, `src/${match[1]}.rs`));
    for (const raw of (match[2] ?? match[3]).split(",")) {
      const name = raw.trim().split(/\s+as\s+/).pop()!;
      if (!name) continue;
      if (!own && !allowed.has(name)) problems.push(`Rust: "${name}" is re-exported but is not in scripts/api-allowlist.json`);
      out.push({ name, runtime: /^[a-z]/.test(name), source: own, signature: own ? undefined : allowed.get(name)?.signature });
    }
  }
  return out;
}

function exportNames(list: string): Array<{ name: string; typeOnly: boolean }> {
  return list
    .split(",")
    .map((raw) => raw.trim())
    .filter(Boolean)
    .map((raw) => ({ name: raw.replace(/^type\s+/, "").split(/\s+as\s+/).pop()!, typeOnly: raw.startsWith("type ") }));
}

function tsxExports(allowlist: ApiAllowlist): { listed: Export[]; linked: number } {
  const index = read("tsx/index.ts");
  const listed: Export[] = [];
  const upstream = new Set<string>();
  for (const match of index.matchAll(/export \{([^}]*)\} from "([^"]+)";/g)) {
    for (const { name, typeOnly } of exportNames(match[1])) {
      if (match[2].includes("/vendor/")) upstream.add(name);
      else listed.push({ name, runtime: !typeOnly, source: true });
    }
  }
  for (const match of read("tsx/types.ts").matchAll(/^export (?:type|interface) (\w+)/gm)) {
    listed.push({ name: match[1], runtime: false, source: true });
  }
  for (const match of index.matchAll(/export \* from "\.\/(vendor\/[^"]+)\.js";/g)) {
    for (const block of read(`tsx/${match[1]}.d.ts`).matchAll(/export \{([^}]*)\};/g)) {
      for (const { name } of exportNames(block[1])) upstream.add(name);
    }
  }
  const own = new Set(listed.map((entry) => entry.name));
  for (const item of allowlist.tsx.items) {
    if (!upstream.has(item.name)) problems.push(`TSX: scripts/api-allowlist.json lists "${item.name}", which tsx/index.ts does not export`);
    else if (!own.has(item.name)) listed.push({ name: item.name, runtime: false, source: true, signature: item.signature });
  }
  return { listed, linked: [...upstream].filter((name) => !own.has(name)).length - allowlist.tsx.items.length };
}

function sourceText(dirs: string[], extension: string): string {
  return dirs
    .flatMap((dir) => readdirSync(join(root, dir)).filter((file) => file.endsWith(extension)).map((file) => squash(read(`${dir}/${file}`))))
    .join("\n");
}

function isBalanced(signature: string): boolean {
  const text = signature.replace(/[-=]>/g, "");
  return ["()", "[]", "{}", "<>"].every(([open, close]) => text.split(open).length === text.split(close).length);
}

function isWhole(signature: string, source: string, hasRows: boolean): boolean {
  const wanted = squash(signature);
  const ends = /^(?:pub)?(?:struct|enum|trait|interface|class)/.test(wanted) ? "{;(" : hasRows && wanted.startsWith("type") ? "{;=" : "{;";
  for (let at = source.indexOf(wanted); at !== -1; at = source.indexOf(wanted, at + 1)) {
    const next = source[at + wanted.length];
    if (next === undefined || next === "\n" || ends.includes(next)) return true;
  }
  return false;
}

function checkEntries(label: string, exports: Export[], entries: Map<string, Entry>, source: string): void {
  for (const item of exports) {
    const entry = entries.get(item.name);
    const fail = (reason: string) => problems.push(`${label}: "${item.name}" ${reason}`);
    if (!entry) {
      fail("is not documented");
      continue;
    }
    if (!/[a-z].*\.(?: \[[^\]]+\]\([^)]+\)\.)?$/i.test(entry.summary)) fail("has no summary sentence");
    if (entry.signatures.length === 0) fail("has no signature");
    for (const signature of entry.signatures) {
      if (!isBalanced(signature) || /\.\.\.(?![\w[])|…/.test(signature)) fail(`has a shortened signature: ${signature}`);
      else if (item.signature) {
        if (squash(signature) !== squash(item.signature)) fail(`has a signature that differs from the allowlist: ${signature}`);
      } else if (item.source && !signature.startsWith("new ") && !isWhole(signature, source, entry.rows.length > 0)) {
        fail(`has a signature that is cut off or not in the source: ${signature}`);
      }
    }
    for (const row of entry.rows) if (!row[row.length - 1]) fail(`has a row without a summary: ${row[0]}`);
  }
  const known = new Set(exports.map((item) => item.name));
  for (const name of entries.keys()) if (!known.has(name)) problems.push(`${label}: "${name}" is documented but is not exported or allowlisted`);
}

const problems: string[] = [];

if (!existsSync(allowlistPath)) {
  console.error("Missing scripts/api-allowlist.json. The API reference needs it to pick the re-exported items it describes.");
  process.exit(1);
}

const allowlist = JSON.parse(readFileSync(allowlistPath, "utf8")) as ApiAllowlist;
const rust = rustExports(allowlist);
const tsx = tsxExports(allowlist);
const rustPage = read("site-docs/api/rust/reference.md");
const tsxPage = read("site-docs/api/tsx/reference.md");

checkEntries("Rust", rust, parseEntries(rustPage), sourceText(["src"], ".rs"));
checkEntries(
  "TSX",
  tsx.listed,
  parseEntries(tsxPage),
  sourceText(
    ["tsx", "tsx/vendor/query-core", "tsx/vendor/query-persist-client-core", "tsx/vendor/query-async-storage-persister"],
    ".ts",
  ),
);
if (!tsxPage.includes("](https://tanstack.com/query/")) problems.push("TSX: the page does not link to the TanStack documentation");
if (!rustPage.includes("](https://docs.rs/")) problems.push("Rust: the page does not link to docs.rs");

if (process.argv.includes("--json")) {
  console.log(JSON.stringify({ rust, tsx: tsx.listed, tsxLinkedOnly: tsx.linked, problems }, null, 2));
  process.exit(problems.length > 0 ? 1 : 0);
}

if (problems.length > 0) {
  console.error(`API reference check failed (${problems.length} problem(s)):`);
  for (const problem of problems) console.error(`  - ${problem}`);
  process.exit(1);
}

console.log(`OK ${rust.length} Rust export(s) documented with a summary and a full signature`);
console.log(`OK ${tsx.listed.length} TSX export(s) documented with a summary and a full signature`);
console.log(`OK ${tsx.linked} more TanStack export(s) are covered by a link`);
