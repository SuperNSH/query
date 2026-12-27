import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join, relative, resolve } from "node:path";

const root = resolve(import.meta.dir, "..");
const docsRoot = join(root, "site-docs");
const CODE_LANGS = new Set(["tsx", "ts", "typescript", "rust", "rs"]);

function listMarkdown(dir: string): string[] {
  const out: string[] = [];
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const full = join(dir, entry.name);
    if (entry.isDirectory()) out.push(...listMarkdown(full));
    else if (entry.name.endsWith(".md")) out.push(full);
  }
  return out.sort();
}

function normalize(text: string): string {
  return text.replace(/\r\n/g, "\n").replace(/\n+$/, "");
}

function readSource(spec: string, errors: string[], where: string): string | null {
  const [relPath, region] = spec.split("#");
  const full = join(root, relPath.trim());
  if (!existsSync(full)) {
    errors.push(`${where}: missing source file "${relPath.trim()}"`);
    return null;
  }
  const raw = readFileSync(full, "utf8").replace(/\r\n/g, "\n");
  if (!region) return normalize(raw);
  const startRe = new RegExp(`^\\s*//\\s*#region\\s+${region}\\s*$`, "m");
  const endRe = new RegExp(`^\\s*//\\s*#endregion\\s+${region}\\s*$`, "m");
  const start = raw.search(startRe);
  const end = raw.search(endRe);
  if (start === -1 || end === -1 || end <= start) {
    errors.push(`${where}: missing region "${region}" in "${relPath.trim()}"`);
    return null;
  }
  const afterStart = raw.indexOf("\n", start) + 1;
  return normalize(raw.slice(afterStart, end));
}

const errors: string[] = [];
let checkedBlocks = 0;

for (const file of listMarkdown(docsRoot)) {
  const rel = relative(root, file);
  const lines = readFileSync(file, "utf8").replace(/\r\n/g, "\n").split("\n");
  let expectedQueue: string[] = [];

  for (let i = 0; i < lines.length; i += 1) {
    const line = lines[i];
    const pairMatch = line.match(/^<!--\s*sample-pair:\s*([^|]+?)\s*\|\s*([^>]+?)\s*-->\s*$/);
    if (pairMatch) {
      expectedQueue.push(pairMatch[1].trim(), pairMatch[2].trim());
      continue;
    }
    const singleMatch = line.match(/^<!--\s*sample:\s*([^>]+?)\s*-->\s*$/);
    if (singleMatch) {
      expectedQueue.push(singleMatch[1].trim());
      continue;
    }
    const fenceMatch = line.match(/^```([A-Za-z0-9_-]*)/);
    if (fenceMatch) {
      const lang = fenceMatch[1].toLowerCase();
      const startLine = i + 1;
      const bodyLines: string[] = [];
      i += 1;
      while (i < lines.length && !lines[i].startsWith("```")) {
        bodyLines.push(lines[i]);
        i += 1;
      }
      if (!CODE_LANGS.has(lang)) continue;
      if (expectedQueue.length === 0) {
        errors.push(`${rel}:${startLine}: ${lang} code block has no <!-- sample: ... --> or <!-- sample-pair: ... --> marker`);
        continue;
      }
      const spec = expectedQueue.shift()!;
      const expected = readSource(spec, errors, `${rel}:${startLine}`);
      if (expected === null) continue;
      const actual = normalize(bodyLines.join("\n"));
      checkedBlocks += 1;
      if (actual !== expected) {
        errors.push(`${rel}:${startLine}: code block differs from "${spec}"`);
      }
      continue;
    }
    if (line.trim() !== "" && expectedQueue.length > 0) {
      errors.push(`${rel}:${i + 1}: unused sample marker before non-code line: ${expectedQueue.join(", ")}`);
      expectedQueue = [];
    }
  }
  if (expectedQueue.length > 0) {
    errors.push(`${rel}: trailing unused sample marker(s): ${expectedQueue.join(", ")}`);
  }
}

const snippets: Array<[string, string]> = [
  ["site-docs/snippets/hero.tsx", "examples/docs-tsx/src/hero.tsx"],
  ["site-docs/snippets/hero.rs", "examples/docs-rust/src/hero.rs"],
];
for (const [docSnippet, sourceFile] of snippets) {
  const fullDoc = join(root, docSnippet);
  const fullSrc = join(root, sourceFile);
  if (!existsSync(fullSrc)) {
    errors.push(`${docSnippet}: missing source file "${sourceFile}"`);
  } else if (!existsSync(fullDoc)) {
    errors.push(`missing snippet "${docSnippet}"`);
  } else {
    const a = normalize(readFileSync(fullDoc, "utf8"));
    const b = normalize(readFileSync(fullSrc, "utf8"));
    checkedBlocks += 1;
    if (a !== b) errors.push(`${docSnippet}: differs from "${sourceFile}"`);
  }
}

if (errors.length > 0) {
  console.error(`Sample check failed (${errors.length} error(s)):`);
  for (const err of errors) console.error(`  - ${err}`);
  process.exit(1);
}

console.log(`OK ${checkedBlocks} code sample(s) match their source files`);
