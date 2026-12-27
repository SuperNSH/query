import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const docsRoot = path.join(root, "site-docs");
const CODE_LANGS = new Set(["tsx", "ts", "typescript", "rust", "rs"]);

function listMarkdown(dir) {
  const out = [];
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) out.push(...listMarkdown(full));
    else if (entry.name.endsWith(".md")) out.push(full);
  }
  return out.sort();
}

function normalize(text) {
  return text.replace(/\r\n/g, "\n").replace(/\n+$/, "");
}

function readSource(spec, errors, where) {
  const [relPath, region] = spec.split("#");
  const full = path.join(root, relPath.trim());
  if (!fs.existsSync(full)) {
    errors.push(`${where}: missing source file "${relPath.trim()}"`);
    return null;
  }
  const raw = fs.readFileSync(full, "utf8").replace(/\r\n/g, "\n");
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

const errors = [];
let checkedBlocks = 0;

for (const file of listMarkdown(docsRoot)) {
  const rel = path.relative(root, file);
  const lines = fs.readFileSync(file, "utf8").replace(/\r\n/g, "\n").split("\n");
  let expectedQueue = [];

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
      const bodyLines = [];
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
      const spec = expectedQueue.shift();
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

const snippets = [
  ["site-docs/snippets/hero.tsx", "examples/docs-tsx/src/hero.tsx"],
  ["site-docs/snippets/hero.rs", "examples/docs-rust/src/hero.rs"],
];
for (const [docSnippet, sourceFile] of snippets) {
  const fullDoc = path.join(root, docSnippet);
  const fullSrc = path.join(root, sourceFile);
  if (!fs.existsSync(fullSrc)) {
    errors.push(`${docSnippet}: missing source file "${sourceFile}"`);
  } else if (!fs.existsSync(fullDoc)) {
    errors.push(`missing snippet "${docSnippet}"`);
  } else {
    const a = normalize(fs.readFileSync(fullDoc, "utf8"));
    const b = normalize(fs.readFileSync(fullSrc, "utf8"));
    checkedBlocks += 1;
    if (a !== b) errors.push(`${docSnippet}: differs from "${sourceFile}"`);
  }
}

const MENU_LIMIT = 24;
function checkMenu(node) {
  if (Array.isArray(node)) return node.forEach(checkMenu);
  if (!node || typeof node !== "object") return;
  for (const [key, value] of Object.entries(node)) {
    if ((key === "title" || key === "label") && typeof value === "string" && value.length > MENU_LIMIT) {
      errors.push(`site-docs/docs.json: "${value}" is longer than ${MENU_LIMIT} characters`);
    } else checkMenu(value);
  }
}
checkMenu(JSON.parse(fs.readFileSync(path.join(docsRoot, "docs.json"), "utf8")));

if (errors.length > 0) {
  console.error(`Sample check failed (${errors.length} error(s)):`);
  for (const err of errors) console.error(`  - ${err}`);
  process.exit(1);
}

console.log(`OK ${checkedBlocks} code sample(s) match their source files`);
