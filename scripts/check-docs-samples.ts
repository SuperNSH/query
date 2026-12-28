import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join, relative, resolve } from "node:path";

const root = resolve(import.meta.dir, "..");
const docsRoot = join(root, "site-docs");
const CODE_LANGS = new Set(["tsx", "ts", "typescript", "rust", "rs"]);
const checkTextCodeStrict = process.argv.includes("--check-text-code") || process.argv.includes("--strict");

const TREE_BRANCH_RE = /[├└│]/;
const DIVIDER_LINE_RE = /^\s*(?:\/\/\s*)?[─]+\s*$/;
const PLAIN_OUTPUT_PREFIX_RE = /^\s*(?:error|warning|note|help|caused by|at\s|\$\s|>\s)/i;
const SMUGGLED_CODE_RULES: Array<{ label: string; pattern: RegExp }> = [
  {
    label: "ES import statement",
    pattern: /^\s*import\s+(?:type\s+)?(?:\{[^}]*\}|\*\s+as\s+[A-Za-z_$][A-Za-z0-9_$]*|[A-Za-z_$][A-Za-z0-9_$]*)\s+from\s+["'][^"']+["']/,
  },
  {
    label: "TS/JS export default",
    pattern: /^\s*export\s+default\b/,
  },
  {
    label: "TS/JS export declaration",
    pattern: /^\s*export\s+(?:async\s+)?(?:function|const|class|type|interface)\s+[A-Za-z_$][A-Za-z0-9_$]*/,
  },
  {
    label: "Rust use import",
    pattern: /^\s*use\s+[a-z_][a-z0-9_]*::/,
  },
  {
    label: "Rust pub fn declaration",
    pattern: /^\s*pub\s+(?:async\s+)?fn\s+[a-z_][a-z0-9_]*\s*[<(]/,
  },
  {
    label: "Rust fn declaration",
    pattern: /^\s*fn\s+[a-z_][a-z0-9_]*\s*[<(]/,
  },
  {
    label: "Rust let mut binding",
    pattern: /^\s*let\s+mut\s+[a-z_][a-z0-9_]*/,
  },
  {
    label: "Rust struct declaration",
    pattern: /^\s*(?:pub(?:\([^)]*\))?\s+)?struct\s+[A-Z][A-Za-z0-9_]*/,
  },
  {
    label: "Rust impl block",
    pattern: /^\s*impl(?:<[^>]*>)?\s+[A-Z][A-Za-z0-9_]*/,
  },
  {
    label: "TS/JS function declaration",
    pattern: /^\s*function\s+[A-Za-z_$][A-Za-z0-9_$]*\s*[<(]/,
  },
  {
    label: "TS/JS const binding",
    pattern: /^\s*const\s+(?:\{[^}]+\}|\[[^\]]+\]|[A-Za-z_$][A-Za-z0-9_$]*(?:\s*:\s*[^=]+)?)\s*=/,
  },
  {
    label: "query hook call",
    pattern: /\b(?:createQuery|useQuery|createMutation|useMutation|createInfiniteQuery|useInfiniteQuery|useQueries|createQueries|use_query|use_mutation|use_infinite_query)\s*\(/,
  },
];

interface FenceInfo {
  char: "`" | "~";
  len: number;
  lang: string;
  quoteDepth: number;
}

interface ExpectedSample {
  spec: string;
  expectedLang?: "tsx" | "rust";
}

function escapeRegExp(text: string): string {
  return text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

function expectedLangForSpec(spec: string): "tsx" | "rust" | null {
  const filePart = spec.split("#")[0].trim().toLowerCase();
  if (filePart.endsWith(".tsx") || filePart.endsWith(".ts")) return "tsx";
  if (filePart.endsWith(".rs")) return "rust";
  return null;
}

function normalizeFenceLang(lang: string): "tsx" | "rust" | null {
  if (lang === "tsx" || lang === "ts" || lang === "typescript") return "tsx";
  if (lang === "rust" || lang === "rs") return "rust";
  return null;
}

function stripQuotePrefix(line: string, quoteDepth: number): string {
  let out = line;
  for (let i = 0; i < quoteDepth; i += 1) {
    const next = out.replace(/^\s*>\s?/, "");
    if (next === out) break;
    out = next;
  }
  return out;
}

function parseOpeningFence(line: string): FenceInfo | null {
  const match = line.match(/^(\s*(?:>\s*)*)(`{3,}|~{3,})([^\n]*)$/);
  if (!match) return null;
  const prefix = match[1];
  const marker = match[2];
  const rest = match[3];
  if (marker[0] === "`" && rest.includes("`")) return null;
  const langToken = rest.trim().split(/\s+/)[0] ?? "";
  return {
    char: marker[0] as "`" | "~",
    len: marker.length,
    lang: langToken.toLowerCase(),
    quoteDepth: (prefix.match(/>/g) ?? []).length,
  };
}

function isClosingFence(line: string, open: FenceInfo): boolean {
  const escapedChar = escapeRegExp(open.char);
  const candidate = open.quoteDepth > 0 ? stripQuotePrefix(line, open.quoteDepth) : line;
  return new RegExp(`^\\s*${escapedChar}{${open.len},}\\s*$`).test(candidate);
}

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
  const [relPath, rawRegion] = spec.split("#");
  const full = join(root, relPath.trim());
  if (!existsSync(full)) {
    errors.push(`${where}: missing source file "${relPath.trim()}"`);
    return null;
  }
  const raw = readFileSync(full, "utf8").replace(/\r\n/g, "\n");
  const region = rawRegion?.trim();
  if (!region) return normalize(raw);
  const escaped = escapeRegExp(region);
  const startRe = new RegExp(`^[ \\t]*//\\s*#region\\s+${escaped}\\s*$`, "m");
  const endRe = new RegExp(`^[ \\t]*//\\s*#endregion\\s+${escaped}\\s*$`, "m");
  const start = raw.search(startRe);
  if (start === -1) {
    errors.push(`${where}: missing region "${region}" in "${relPath.trim()}"`);
    return null;
  }
  const afterStart = raw.indexOf("\n", start) + 1;
  const endOffset = raw.slice(afterStart).search(endRe);
  if (afterStart === 0 || endOffset === -1) {
    errors.push(`${where}: missing endregion "${region}" in "${relPath.trim()}"`);
    return null;
  }
  return normalize(raw.slice(afterStart, afterStart + endOffset));
}

function detectSmuggledCode(bodyLines: string[]): string | null {
  if (bodyLines.some((line) => TREE_BRANCH_RE.test(line))) return null;
  for (const line of bodyLines) {
    const trimmed = line.trim();
    if (!trimmed || trimmed.startsWith("//") || DIVIDER_LINE_RE.test(line)) continue;
    if (PLAIN_OUTPUT_PREFIX_RE.test(line)) continue;
    for (const rule of SMUGGLED_CODE_RULES) {
      if (rule.pattern.test(line)) return rule.label;
    }
  }
  return null;
}

const errors: string[] = [];
const warnings: string[] = [];
let checkedBlocks = 0;

for (const file of listMarkdown(docsRoot)) {
  const rel = relative(root, file);
  const lines = readFileSync(file, "utf8").replace(/\r\n/g, "\n").split("\n");
  let expectedQueue: ExpectedSample[] = [];
  let antiPatternPending = false;

  for (let i = 0; i < lines.length; i += 1) {
    const line = lines[i];
    if (/^<!--\s*anti-pattern\s*-->\s*$/.test(line)) {
      if (expectedQueue.length > 0) {
        errors.push(`${rel}:${i + 1}: cannot combine <!-- anti-pattern --> with sample markers`);
        expectedQueue = [];
      }
      antiPatternPending = true;
      continue;
    }
    const pairMatch = line.match(/^<!--\s*sample-pair:\s*([^|]+?)\s*\|\s*([^>]+?)\s*-->\s*$/);
    if (pairMatch) {
      if (antiPatternPending) {
        errors.push(`${rel}:${i + 1}: cannot combine <!-- anti-pattern --> with sample-pair marker`);
        antiPatternPending = false;
      }
      const firstSpec = pairMatch[1].trim();
      const secondSpec = pairMatch[2].trim();
      const firstLang = expectedLangForSpec(firstSpec);
      const secondLang = expectedLangForSpec(secondSpec);
      if (!firstLang || !secondLang || firstLang === secondLang) {
        errors.push(
          `${rel}:${i + 1}: <!-- sample-pair --> must pair one .ts/.tsx file and one .rs file (got "${firstSpec}" | "${secondSpec}")`,
        );
      }
      expectedQueue.push(
        { spec: firstSpec, expectedLang: firstLang ?? undefined },
        { spec: secondSpec, expectedLang: secondLang ?? undefined },
      );
      continue;
    }
    const singleMatch = line.match(/^<!--\s*sample:\s*([^>]+?)\s*-->\s*$/);
    if (singleMatch) {
      if (antiPatternPending) {
        errors.push(`${rel}:${i + 1}: cannot combine <!-- anti-pattern --> with sample marker`);
        antiPatternPending = false;
      }
      expectedQueue.push({ spec: singleMatch[1].trim() });
      continue;
    }
    const openFence = parseOpeningFence(line);
    if (openFence) {
      const lang = openFence.lang;
      const startLine = i + 1;
      const bodyLines: string[] = [];
      i += 1;
      while (i < lines.length && !isClosingFence(lines[i], openFence)) {
        const bodyLine = openFence.quoteDepth > 0 ? stripQuotePrefix(lines[i], openFence.quoteDepth) : lines[i];
        bodyLines.push(bodyLine);
        i += 1;
      }
      if (antiPatternPending) {
        antiPatternPending = false;
        if (!lang || lang === "text") {
          errors.push(`${rel}:${startLine}: <!-- anti-pattern --> block requires a real language fence (got "${lang || "none"}")`);
        }
        continue;
      }
      if (!CODE_LANGS.has(lang)) {
        if (expectedQueue.length > 0) {
          errors.push(
            `${rel}:${startLine}: sample marker(s) followed by non-target ${lang || "plain"} fence: ${expectedQueue.map((e) => e.spec).join(", ")}`,
          );
          expectedQueue = [];
        }
        if (lang === "text") {
          const hit = detectSmuggledCode(bodyLines);
          if (hit) {
            const msg = `${rel}:${startLine}: \`\`\`text fence contains code (${hit}); use a real language fence with <!-- sample: ... --> or <!-- anti-pattern -->`;
            if (checkTextCodeStrict) errors.push(msg);
            else warnings.push(msg);
          }
        }
        continue;
      }
      if (expectedQueue.length === 0) {
        errors.push(`${rel}:${startLine}: ${lang} code block has no <!-- sample: ... --> or <!-- sample-pair: ... --> marker`);
        continue;
      }
      const entry = expectedQueue.shift()!;
      if (entry.expectedLang && normalizeFenceLang(lang) !== entry.expectedLang) {
        errors.push(
          `${rel}:${startLine}: sample-pair expected "${entry.expectedLang}" fence for "${entry.spec}", got "${lang}"`,
        );
      }
      const expected = readSource(entry.spec, errors, `${rel}:${startLine}`);
      if (expected === null) continue;
      const actual = normalize(bodyLines.join("\n"));
      checkedBlocks += 1;
      if (actual !== expected) {
        errors.push(`${rel}:${startLine}: code block differs from "${entry.spec}"`);
      }
      continue;
    }
    if (line.trim() !== "") {
      if (antiPatternPending) {
        errors.push(`${rel}:${i + 1}: unused <!-- anti-pattern --> marker before non-code line`);
        antiPatternPending = false;
      }
      if (expectedQueue.length > 0) {
        errors.push(
          `${rel}:${i + 1}: unused sample marker before non-code line: ${expectedQueue.map((e) => e.spec).join(", ")}`,
        );
        expectedQueue = [];
      }
    }
  }
  if (antiPatternPending) {
    errors.push(`${rel}: trailing unused <!-- anti-pattern --> marker`);
  }
  if (expectedQueue.length > 0) {
    errors.push(`${rel}: trailing unused sample marker(s): ${expectedQueue.map((e) => e.spec).join(", ")}`);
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

for (const warn of warnings) {
  console.log(`::warning::${warn}`);
}

if (errors.length > 0) {
  console.error(`Sample check failed (${errors.length} error(s)):`);
  for (const err of errors) console.error(`  - ${err}`);
  process.exit(1);
}

console.log(`OK ${checkedBlocks} code sample(s) match their source files`);
