import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

const root = resolve(import.meta.dir, "..");
const outRust = join(root, "site-docs/api/rust/reference.md");
const outTsx = join(root, "site-docs/api/tsx/reference.md");
const allowlistPath = join(root, "scripts/api-allowlist.json");

interface ApiAllowlist {
  rust?: Record<string, string[]>;
  tsx?: {
    queryCore?: string[];
    persistCore?: string[];
    asyncStoragePersister?: string[];
  };
}

interface RustGroup {
  module: string;
  names: string[];
  cfg?: string;
}

interface RustDecl {
  kind: string;
  signature: string;
  summary: string;
}

interface RustMethod {
  name: string;
  signature: string;
  summary: string;
  cfg?: string;
}

interface RustField {
  name: string;
  type: string;
  summary: string;
  cfg?: string;
}

interface RustVariant {
  signature: string;
  summary: string;
  cfg?: string;
}

interface TsxField {
  name: string;
  type: string;
  summary: string;
}

interface TsxConstEntry {
  key: string;
  value: string;
}

interface TsxGroup {
  source: string;
  names: string[];
  typeOnly: Set<string>;
}

interface TsxExportInfo {
  signature: string;
  summary: string;
}

function loadAllowlist(): ApiAllowlist | null {
  if (!existsSync(allowlistPath)) return null;
  return JSON.parse(readFileSync(allowlistPath, "utf8")) as ApiAllowlist;
}

function filterAllowed(
  names: string[],
  allow: string[] | undefined,
  label: string,
  driftErrors: string[],
): { items: string[]; filtered: boolean } {
  if (!allow) return { items: names, filtered: false };
  const available = new Set(names);
  for (const name of allow) {
    if (!available.has(name)) {
      driftErrors.push(`scripts/api-allowlist.json: "${name}" not found in ${label}`);
    }
  }
  const allowed = new Set(allow);
  return { items: names.filter((name) => allowed.has(name)), filtered: true };
}

function escapeRegExp(text: string): string {
  return text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

function compact(text: string): string {
  return text.replace(/\s+/g, " ").trim().replace(/\|/g, "\\|");
}

function tightenSignature(text: string): string {
  return text
    .replace(/\s+/g, " ")
    .trim()
    .replace(/\(\s+/g, "(")
    .replace(/\s+\)/g, ")")
    .replace(/,\s*\)/g, ")")
    .replace(/<\s+/g, "<")
    .replace(/\s+>/g, ">")
    .replace(/,\s*>/g, ">")
    .replace(/;\s*}/g, " }")
    .replace(/\s+:/g, ":");
}

function skipStringOrComment(src: string, i: number, allowSingleQuote = true): number {
  const ch = src[i];
  const next = src[i + 1];
  if (ch === "/" && next === "/") {
    const nl = src.indexOf("\n", i + 2);
    return nl === -1 ? src.length : nl;
  }
  if (ch === "/" && next === "*") {
    const end = src.indexOf("*/", i + 2);
    return end === -1 ? src.length : end + 1;
  }
  if (ch === '"' || ch === "`" || (allowSingleQuote && ch === "'")) {
    const quote = ch;
    for (let j = i + 1; j < src.length; j += 1) {
      if (src[j] === "\\") {
        j += 1;
        continue;
      }
      if (src[j] === quote) return j;
    }
    return src.length;
  }
  return -1;
}

function formatCodeSpan(text: string): string {
  const runs = text.match(/`+/g);
  const maxRun = runs ? Math.max(...runs.map((r) => r.length)) : 0;
  const fence = "`".repeat(maxRun + 1);
  const pad = text.startsWith("`") || text.endsWith("`") || text.includes("`") ? " " : "";
  return `${fence}${pad}${text}${pad}${fence}`;
}

function firstParagraph(lines: string[]): string {
  const paragraph: string[] = [];
  for (const raw of lines) {
    const line = raw.trim();
    if (!line) {
      if (paragraph.length > 0) break;
      continue;
    }
    paragraph.push(line);
  }
  return compact(paragraph.join(" ")).replace(/\[`([^`]+)`\]/g, "`$1`");
}

function bracketDelta(text: string): number {
  let delta = 0;
  for (let i = text.length - 1; i >= 0; i -= 1) {
    if (text[i] === "]") delta += 1;
    else if (text[i] === "[") delta -= 1;
  }
  return delta;
}

function extractRustDoc(src: string, index: number): string {
  const lines = src.slice(0, index).split("\n");
  lines.pop();
  const collected: string[] = [];
  let inAttr = false;
  let attrDepth = 0;

  for (let i = lines.length - 1; i >= 0; i -= 1) {
    const trimmed = lines[i].trim();
    if (inAttr) {
      if (!trimmed || trimmed.startsWith("//") || trimmed.endsWith(";")) break;
      attrDepth += bracketDelta(trimmed);
      if (attrDepth === 0) {
        if (trimmed.startsWith("#[")) inAttr = false;
        else break;
      } else if (attrDepth < 0) {
        break;
      }
      continue;
    }
    if (trimmed.startsWith("//")) {
      const docMatch = trimmed.match(/^\/\/\/(.*)$/);
      if (docMatch) {
        collected.push(docMatch[1].replace(/^ /, ""));
        continue;
      }
      break;
    }
    if (trimmed.startsWith("#[") && trimmed.endsWith("]") && bracketDelta(trimmed) === 0) {
      continue;
    }
    if (trimmed.endsWith("]")) {
      const delta = bracketDelta(trimmed);
      if (delta > 0) {
        inAttr = true;
        attrDepth = delta;
        continue;
      }
      break;
    }
    break;
  }

  collected.reverse();
  return firstParagraph(collected);
}

function extractRustCfg(src: string, index: number): string | undefined {
  const lines = src.slice(0, index).split("\n");
  lines.pop();
  for (let i = lines.length - 1; i >= 0; i -= 1) {
    const trimmed = lines[i].trim();
    if (!trimmed) break;
    if (trimmed.startsWith("///")) continue;
    const cfgMatch = trimmed.match(/^(#\[cfg\(feature\s*=\s*"[^"]+"\)\])$/);
    if (cfgMatch) return cfgMatch[1];
    if (trimmed.startsWith("#[") && trimmed.endsWith("]")) continue;
    break;
  }
  return undefined;
}

function extractTsDoc(src: string, index: number): string {
  const before = src.slice(0, index).replace(/[ \t]*(?:\n[ \t]*)?$/, "");
  if (!before.endsWith("*/")) return "";
  const start = before.lastIndexOf("/**");
  if (start === -1) return "";
  if (before.indexOf("*/", start) !== before.length - 2) return "";
  const body = before.slice(start + 3, before.length - 2);
  const lines: string[] = [];
  for (const raw of body.split("\n")) {
    const cleaned = raw.replace(/^\s*\*\s?/, "").trim();
    if (cleaned.startsWith("@")) break;
    lines.push(cleaned);
  }
  return firstParagraph(lines);
}

function scanAngleBlock(src: string, openIdx: number): number {
  let depth = 0;
  let i = openIdx;
  while (i < src.length) {
    const skipped = skipStringOrComment(src, i);
    if (skipped !== -1) {
      i = skipped + 1;
      continue;
    }
    const ch = src[i];
    if (ch === "<") depth += 1;
    else if (ch === ">" && src[i - 1] !== "=") {
      depth -= 1;
      if (depth === 0) return i;
    }
    i += 1;
  }
  return -1;
}

function parseRustGroups(): RustGroup[] {
  const source = readFileSync(join(root, "src/lib.rs"), "utf8").replace(/\r\n/g, "\n");
  const groups: RustGroup[] = [];
  const re = /(?:(#\[cfg\([^\]]+\)\])\s*)?pub\s+use\s+([a-z0-9_]+)::(?:\{([\s\S]*?)\}|([A-Za-z_][A-Za-z0-9_]*(?:\s+as\s+[A-Za-z_][A-Za-z0-9_]*)?))\s*;/g;
  for (const match of source.matchAll(re)) {
    const rawList = match[3] ?? match[4] ?? "";
    const names = rawList
      .split(",")
      .map((raw) => {
        const part = raw.trim();
        if (!part) return "";
        const aliased = part.split(/\s+as\s+/);
        return (aliased[1] ?? aliased[0]).trim();
      })
      .filter((name) => /^[A-Za-z_][A-Za-z0-9_]*$/.test(name))
      .sort();
    groups.push({ module: match[2], names, cfg: match[1] });
  }
  return groups;
}

function findRustFnEnd(src: string, start: number): number {
  let parens = 0;
  let brackets = 0;
  let angles = 0;
  for (let i = start; i < src.length; i += 1) {
    const skipped = skipStringOrComment(src, i, false);
    if (skipped !== -1) {
      i = skipped;
      continue;
    }
    const ch = src[i];
    if (ch === "(") parens += 1;
    else if (ch === ")") parens = Math.max(0, parens - 1);
    else if (ch === "[") brackets += 1;
    else if (ch === "]") brackets = Math.max(0, brackets - 1);
    else if (ch === "<") angles += 1;
    else if (ch === ">" && src[i - 1] !== "=") angles = Math.max(0, angles - 1);
    else if (parens === 0 && brackets === 0 && angles === 0 && (ch === "{" || ch === ";")) {
      return i;
    }
  }
  return src.length;
}

function stripCratePrefix(text: string): string {
  return text.replace(/\bcrate::(?:[a-z0-9_]+::)*/g, "");
}

function formatRustFnSignature(raw: string): string {
  const tightened = stripCratePrefix(tightenSignature(raw))
    .replace(/\|/g, "\\|")
    .replace(/,\s*$/, "")
    .replace(/\s+where$/, "")
    .trim();
  if (formatCodeSpan(tightened).length <= 300) return tightened;
  const whereIdx = tightened.search(/\s+where\s+/);
  if (whereIdx !== -1) return tightened.slice(0, whereIdx).trim();
  return tightened;
}

function findRustDecl(moduleName: string, name: string): RustDecl | null {
  const file = join(root, `src/${moduleName}.rs`);
  if (!existsSync(file)) return null;
  const src = readFileSync(file, "utf8").replace(/\r\n/g, "\n");
  const escaped = escapeRegExp(name);

  const fnRe = new RegExp(`^pub\\s+(?:async\\s+)?fn\\s+${escaped}\\b`, "m");
  const fnMatch = src.match(fnRe);
  if (fnMatch && fnMatch.index !== undefined) {
    const end = findRustFnEnd(src, fnMatch.index);
    return {
      kind: "fn",
      signature: formatRustFnSignature(src.slice(fnMatch.index, end)),
      summary: extractRustDoc(src, fnMatch.index),
    };
  }

  for (const kw of ["struct", "enum", "type", "trait", "const"]) {
    const itemRe = new RegExp(`^pub\\s+${kw}\\s+${escaped}\\b[^;{\n]*`, "m");
    const itemMatch = src.match(itemRe);
    if (itemMatch && itemMatch.index !== undefined) {
      let sig = stripCratePrefix(compact(itemMatch[0]));
      if (kw === "struct" && /\(\s*pub\(crate\)/.test(sig)) {
        sig = sig.slice(0, sig.indexOf("(")).trim();
      }
      return {
        kind: kw,
        signature: sig,
        summary: extractRustDoc(src, itemMatch.index),
      };
    }
  }
  return null;
}

function findMatchingBrace(src: string, openIdx: number, allowSingleQuote = true): number {
  let depth = 0;
  for (let i = openIdx; i < src.length; i += 1) {
    const skipped = skipStringOrComment(src, i, allowSingleQuote);
    if (skipped !== -1) {
      i = skipped;
      continue;
    }
    const ch = src[i];
    if (ch === "{") depth += 1;
    else if (ch === "}") {
      depth -= 1;
      if (depth === 0) return i;
    }
  }
  return -1;
}

function splitTopLevelRanges(
  src: string,
  start: number,
  end: number,
  separators: Set<string>,
  allowSingleQuote = true,
): Array<{ start: number; end: number }> {
  const ranges: Array<{ start: number; end: number }> = [];
  let parens = 0;
  let braces = 0;
  let brackets = 0;
  let angles = 0;
  let segStart = start;

  for (let i = start; i < end; i += 1) {
    const skipped = skipStringOrComment(src, i, allowSingleQuote);
    if (skipped !== -1) {
      i = Math.min(skipped, end - 1);
      continue;
    }
    const ch = src[i];
    if (ch === "(") parens += 1;
    else if (ch === ")") parens = Math.max(0, parens - 1);
    else if (ch === "{") braces += 1;
    else if (ch === "}") braces = Math.max(0, braces - 1);
    else if (ch === "[") brackets += 1;
    else if (ch === "]") brackets = Math.max(0, brackets - 1);
    else if (ch === "<") angles += 1;
    else if (ch === ">" && src[i - 1] !== "=") angles = Math.max(0, angles - 1);
    else if (parens === 0 && braces === 0 && brackets === 0 && angles === 0 && separators.has(ch)) {
      ranges.push({ start: segStart, end: i });
      segStart = i + 1;
    }
  }
  if (segStart < end) ranges.push({ start: segStart, end });
  return ranges;
}

function skipLeadingTrivia(src: string, start: number, end: number, isRust: boolean): number {
  let i = start;
  while (i < end) {
    if (/\s/.test(src[i])) {
      i += 1;
      continue;
    }
    if (src[i] === "/" && (src[i + 1] === "/" || src[i + 1] === "*")) {
      i = Math.min(skipStringOrComment(src, i, !isRust), end - 1) + 1;
      continue;
    }
    if (isRust && src[i] === "#" && src[i + 1] === "[") {
      let depth = 1;
      let j = i + 2;
      while (j < end && depth > 0) {
        const skipped = skipStringOrComment(src, j, false);
        if (skipped !== -1) {
          j = skipped + 1;
          continue;
        }
        if (src[j] === "[") depth += 1;
        else if (src[j] === "]") depth -= 1;
        j += 1;
      }
      i = j;
      continue;
    }
    break;
  }
  return i;
}

function findRustStructFields(moduleName: string, typeName: string): RustField[] {
  const file = join(root, `src/${moduleName}.rs`);
  if (!existsSync(file)) return [];
  const src = readFileSync(file, "utf8").replace(/\r\n/g, "\n");
  const escaped = escapeRegExp(typeName);
  const structMatch = src.match(new RegExp(`^pub\\s+struct\\s+${escaped}\\b`, "m"));
  if (!structMatch || structMatch.index === undefined) return [];

  let openIdx = structMatch.index + structMatch[0].length;
  while (openIdx < src.length) {
    const skipped = skipStringOrComment(src, openIdx, false);
    if (skipped !== -1) {
      openIdx = skipped + 1;
      continue;
    }
    const ch = src[openIdx];
    if (ch === "{") break;
    if (ch === ";" || ch === "(") return [];
    openIdx += 1;
  }
  if (src[openIdx] !== "{") return [];
  const closeIdx = findMatchingBrace(src, openIdx, false);
  if (closeIdx === -1) return [];

  const fields: RustField[] = [];
  for (const range of splitTopLevelRanges(src, openIdx + 1, closeIdx, new Set([","]), false)) {
    const declStart = skipLeadingTrivia(src, range.start, range.end, true);
    if (declStart >= range.end) continue;
    const raw = src.slice(declStart, range.end).trim();
    const match = raw.match(/^pub\s+([a-z_][a-z0-9_]*)\s*:\s*([\s\S]+)$/);
    if (!match) continue;
    fields.push({
      name: match[1],
      type: stripCratePrefix(compact(tightenSignature(match[2]))),
      summary: extractRustDoc(src, declStart),
      cfg: extractRustCfg(src, declStart),
    });
  }
  return fields;
}

function findRustEnumVariants(moduleName: string, typeName: string): RustVariant[] {
  const file = join(root, `src/${moduleName}.rs`);
  if (!existsSync(file)) return [];
  const src = readFileSync(file, "utf8").replace(/\r\n/g, "\n");
  const escaped = escapeRegExp(typeName);
  const enumMatch = src.match(new RegExp(`^pub\\s+enum\\s+${escaped}\\b`, "m"));
  if (!enumMatch || enumMatch.index === undefined) return [];

  let openIdx = enumMatch.index + enumMatch[0].length;
  while (openIdx < src.length) {
    const skipped = skipStringOrComment(src, openIdx, false);
    if (skipped !== -1) {
      openIdx = skipped + 1;
      continue;
    }
    const ch = src[openIdx];
    if (ch === "{") break;
    if (ch === ";") return [];
    openIdx += 1;
  }
  if (src[openIdx] !== "{") return [];
  const closeIdx = findMatchingBrace(src, openIdx, false);
  if (closeIdx === -1) return [];

  const variants: RustVariant[] = [];
  for (const range of splitTopLevelRanges(src, openIdx + 1, closeIdx, new Set([","]), false)) {
    const declStart = skipLeadingTrivia(src, range.start, range.end, true);
    if (declStart >= range.end) continue;
    const raw = src.slice(declStart, range.end).trim();
    if (!raw || !/^[A-Za-z_][A-Za-z0-9_]*/.test(raw)) continue;
    variants.push({
      signature: stripCratePrefix(compact(tightenSignature(raw))),
      summary: extractRustDoc(src, declStart),
      cfg: extractRustCfg(src, declStart),
    });
  }
  return variants;
}

function findRustMethods(moduleName: string, typeName: string): RustMethod[] {
  const file = join(root, `src/${moduleName}.rs`);
  if (!existsSync(file)) return [];
  const src = readFileSync(file, "utf8").replace(/\r\n/g, "\n");
  const escaped = escapeRegExp(typeName);
  const methods: RustMethod[] = [];
  const seen = new Set<string>();
  const implRe = new RegExp(`^impl(?:<[^>]*>)?\\s+${escaped}\\b[^{]*\\{`, "gm");

  for (const match of src.matchAll(implRe)) {
    const blockStart = match.index! + match[0].length;
    let i = blockStart;
    let depth = 1;
    while (i < src.length && depth > 0) {
      if (src[i] === "{") depth += 1;
      else if (src[i] === "}") depth -= 1;
      i += 1;
    }
    const block = src.slice(blockStart, i - 1);
    const fnRe = /^ {4}pub\s+(?:async\s+)?fn\s+([a-z_][a-z0-9_]*)\b/gm;
    for (const m of block.matchAll(fnRe)) {
      const name = m[1];
      if (seen.has(name)) continue;
      seen.add(name);
      const absIndex = blockStart + (m.index ?? 0);
      const end = findRustFnEnd(src, absIndex);
      methods.push({
        name,
        signature: formatRustFnSignature(src.slice(absIndex, end)),
        summary: extractRustDoc(src, absIndex),
        cfg: extractRustCfg(src, absIndex),
      });
    }
  }
  return methods;
}

function findRustMethodsAcrossSrc(typeName: string, ownModule: string): RustMethod[] {
  const byName = new Map<string, RustMethod>();
  const modules =
    typeName === "QueryClient"
      ? ["client", "cache", "diagnostics", "infinite", "mutation", "query"]
      : [ownModule];

  for (const mod of modules) {
    for (const method of findRustMethods(mod, typeName)) {
      const existing = byName.get(method.name);
      if (!existing || (!existing.summary && method.summary)) {
        byName.set(method.name, method);
      } else if (!existing.cfg && method.cfg) {
        existing.cfg = method.cfg;
      }
    }
  }
  return [...byName.values()].sort((a, b) => a.name.localeCompare(b.name));
}

function renderRustApi(allowlist: ApiAllowlist | null, driftErrors: string[]): string {
  const groups = parseRustGroups();
  const lines: string[] = [
    "---",
    "title: Rust API",
    "summary: Reference of public exports in the nsh-query Rust crate.",
    "kind: api",
    "---",
    "",
  ];

  const titles: Record<string, string> = {
    cache: "Cache & subscriptions",
    client: "Client & filters",
    diagnostics: "Diagnostics",
    gpui_query: "Re-exported from `gpui-query` (upstream)",
    gpui_query_http: "Re-exported from `gpui-query-http` (upstream)",
    hooks: "Query hooks & boundaries",
    infinite: "Infinite queries",
    managers: "Focus & online managers",
    mutation: "Mutations",
    options: "Options & context",
    persist: "Persistence",
    query: "Queries",
    status: "Status types",
  };

  for (const group of groups) {
    const label = titles[group.module] ?? group.module;
    const featureNote = group.cfg ? ` (${group.cfg.replace(/#/g, "")})` : "";
    lines.push(`## ${label}${featureNote}`);
    lines.push("");

    if (group.module === "gpui_query" || group.module === "gpui_query_http") {
      const crateName = group.module.replace(/_/g, "-");
      const { items, filtered } = filterAllowed(
        group.names,
        allowlist?.rust?.[group.module],
        `rust.${group.module}`,
        driftErrors,
      );
      const subsetNote = filtered ? " Allowlisted subset; see" : " See";
      lines.push(`Upstream re-exports from \`${crateName}\`.${subsetNote} its [docs.rs](https://docs.rs/${crateName}) page for full signatures and defaults.`);
      lines.push("");
      if (items.length > 0) {
        lines.push(items.map((n) => `- \`${n}\``).join("\n"));
        lines.push("");
      }
      continue;
    }

    const detailSections: Array<{
      typeName: string;
      fields: RustField[];
      variants: RustVariant[];
      methods: RustMethod[];
    }> = [];
    lines.push("| Export | Kind | Signature | Summary |");
    lines.push("|---|---|---|---|");
    for (const name of group.names) {
      const decl = findRustDecl(group.module, name);
      if (!decl) {
        lines.push(`| \`${name}\` | re-export | | |`);
        continue;
      }
      lines.push(`| \`${name}\` | ${decl.kind} | ${formatCodeSpan(decl.signature)} | ${decl.summary} |`);
      if (decl.kind === "struct" || decl.kind === "enum") {
        const fields = decl.kind === "struct" ? findRustStructFields(group.module, name) : [];
        const variants = decl.kind === "enum" ? findRustEnumVariants(group.module, name) : [];
        const methods = findRustMethodsAcrossSrc(name, group.module);
        if (fields.length > 0 || variants.length > 0 || methods.length > 0) {
          detailSections.push({ typeName: name, fields, variants, methods });
        }
      }
    }
    lines.push("");

    for (const section of detailSections) {
      if (section.fields.length > 0) {
        const hasSummary = section.fields.some((f) => f.summary || f.cfg);
        lines.push(`### \`${section.typeName}\` fields`);
        lines.push("");
        if (hasSummary) {
          lines.push("| Field | Type | Summary |");
          lines.push("|---|---|---|");
          for (const field of section.fields) {
            const featureNote = field.cfg ? ` (${field.cfg.replace(/#/g, "")})` : "";
            lines.push(`| \`${field.name}\` | ${formatCodeSpan(field.type)} | ${field.summary}${featureNote} |`);
          }
        } else {
          lines.push("| Field | Type |");
          lines.push("|---|---|");
          for (const field of section.fields) {
            lines.push(`| \`${field.name}\` | ${formatCodeSpan(field.type)} |`);
          }
        }
        lines.push("");
      }
      if (section.variants.length > 0) {
        const hasSummary = section.variants.some((v) => v.summary || v.cfg);
        lines.push(`### \`${section.typeName}\` variants`);
        lines.push("");
        if (hasSummary) {
          lines.push("| Variant | Summary |");
          lines.push("|---|---|");
          for (const variant of section.variants) {
            const featureNote = variant.cfg ? ` (${variant.cfg.replace(/#/g, "")})` : "";
            lines.push(`| ${formatCodeSpan(variant.signature)} | ${variant.summary}${featureNote} |`);
          }
        } else {
          lines.push("| Variant |");
          lines.push("|---|");
          for (const variant of section.variants) {
            lines.push(`| ${formatCodeSpan(variant.signature)} |`);
          }
        }
        lines.push("");
      }
      if (section.methods.length > 0) {
        lines.push(`### \`${section.typeName}\` methods`);
        lines.push("");
        lines.push("| Method | Signature | Summary |");
        lines.push("|---|---|---|");
        for (const method of section.methods) {
          const featureNote = method.cfg ? ` (${method.cfg.replace(/#/g, "")})` : "";
          lines.push(`| \`${method.name}\` | ${formatCodeSpan(method.signature)} | ${method.summary}${featureNote} |`);
        }
        lines.push("");
      }
    }
  }

  return `${lines.join("\n").trimEnd()}\n`;
}

function parseTsxAdapterGroups(): TsxGroup[] {
  const index = readFileSync(join(root, "tsx/index.ts"), "utf8").replace(/\r\n/g, "\n");
  const groups: TsxGroup[] = [];

  for (const match of index.matchAll(/export\s*\{([\s\S]*?)\}\s*from\s*"([^"]+)"\s*;/g)) {
    const source = match[2];
    if (source.includes("vendor/query-async-storage-persister")) continue;
    const names: string[] = [];
    const typeOnly = new Set<string>();
    for (const raw of match[1].split(",")) {
      const trimmed = raw.trim();
      if (!trimmed) continue;
      const isType = trimmed.startsWith("type ");
      const cleaned = trimmed.replace(/^type\s+/, "");
      const aliased = cleaned.split(/\s+as\s+/);
      const name = (aliased[1] ?? aliased[0]).trim();
      if (!/^[A-Za-z_$][A-Za-z0-9_$]*$/.test(name)) continue;
      names.push(name);
      if (isType) typeOnly.add(name);
    }
    groups.push({ source, names: names.sort(), typeOnly });
  }

  const typesSrc = readFileSync(join(root, "tsx/types.ts"), "utf8").replace(/\r\n/g, "\n");
  const typeNames: string[] = [];
  const typeOnly = new Set<string>();
  for (const match of typesSrc.matchAll(/export\s+(type|interface|class|const|function)\s+([A-Za-z_$][A-Za-z0-9_$]*)/g)) {
    typeNames.push(match[2]);
    if (match[1] === "type" || match[1] === "interface") typeOnly.add(match[2]);
  }
  groups.push({ source: "./types", names: typeNames.sort(), typeOnly });
  return groups;
}

const TYPE_PREFIX_KEYWORDS = new Set([
  "is",
  "asserts",
  "extends",
  "readonly",
  "keyof",
  "typeof",
  "infer",
  "in",
  "new",
]);

function scanReturnTypeEnd(src: string, start: number): { end: number; terminator: string } {
  let parens = 0;
  let braces = 0;
  let brackets = 0;
  let angles = 0;
  let expectsType = true;
  for (let i = start; i < src.length; i += 1) {
    const skipped = skipStringOrComment(src, i);
    if (skipped !== -1) {
      i = skipped;
      expectsType = false;
      continue;
    }
    const ch = src[i];
    if (/\s/.test(ch)) continue;
    if (ch === "(") {
      parens += 1;
      expectsType = true;
    } else if (ch === ")") {
      parens = Math.max(0, parens - 1);
      expectsType = false;
    } else if (ch === "[") {
      brackets += 1;
      expectsType = true;
    } else if (ch === "]") {
      brackets = Math.max(0, brackets - 1);
      expectsType = false;
    } else if (ch === "<") {
      angles += 1;
      expectsType = true;
    } else if (ch === ">" && src[i - 1] !== "=") {
      angles = Math.max(0, angles - 1);
      expectsType = false;
    } else if (ch === "{") {
      if (parens === 0 && braces === 0 && brackets === 0 && angles === 0 && !expectsType) {
        return { end: i, terminator: "{" };
      }
      braces += 1;
      expectsType = true;
    } else if (ch === "}") {
      braces = Math.max(0, braces - 1);
      expectsType = false;
    } else if (parens === 0 && braces === 0 && brackets === 0 && angles === 0) {
      if (ch === ";") return { end: i, terminator: ";" };
      if (ch === "=" && src[i + 1] !== ">") return { end: i, terminator: "=" };
      if (ch === "=" && src[i + 1] === ">") {
        i += 1;
        expectsType = true;
      } else if (ch === "|" || ch === "&" || ch === "," || ch === ":" || ch === "?") {
        expectsType = true;
      } else if (/[A-Za-z_$]/.test(ch)) {
        let k = i + 1;
        while (k < src.length && /[A-Za-z0-9_$]/.test(src[k])) k += 1;
        const word = src.slice(i, k);
        expectsType = TYPE_PREFIX_KEYWORDS.has(word);
        i = k - 1;
      } else {
        expectsType = false;
      }
    }
  }
  return { end: src.length, terminator: "" };
}

function scanParenBlock(src: string, openIdx: number): number {
  let depth = 0;
  for (let i = openIdx; i < src.length; i += 1) {
    const skipped = skipStringOrComment(src, i);
    if (skipped !== -1) {
      i = skipped;
      continue;
    }
    const ch = src[i];
    if (ch === "(") depth += 1;
    else if (ch === ")") {
      depth -= 1;
      if (depth === 0) return i;
    }
  }
  return -1;
}

function readFunctionSignature(src: string, start: number, afterName: number): { signature: string; isOverload: boolean } {
  let i = afterName;
  while (i < src.length && /\s/.test(src[i])) i += 1;
  if (src[i] === "<") {
    const closeIdx = scanAngleBlock(src, i);
    if (closeIdx !== -1) i = closeIdx + 1;
  }
  while (i < src.length && /\s/.test(src[i])) i += 1;
  if (src[i] === "(") {
    const closeIdx = scanParenBlock(src, i);
    if (closeIdx !== -1) i = closeIdx + 1;
  }
  let j = i;
  while (j < src.length && /\s/.test(src[j])) j += 1;
  const head = src.slice(start, i).replace(/^export\s+(?:declare\s+)?/, "");
  if (src[j] === ":") {
    const { end, terminator } = scanReturnTypeEnd(src, j + 1);
    return {
      signature: tightenSignature(`${head}: ${src.slice(j + 1, end)}`),
      isOverload: terminator === ";",
    };
  }
  return {
    signature: tightenSignature(head),
    isOverload: src[j] === ";",
  };
}

function replaceBalanced(text: string, open: string, close: string, replacer: (inner: string) => string): string {
  let out = "";
  let i = 0;
  while (i < text.length) {
    if (text[i] === open) {
      let depth = 1;
      let j = i + 1;
      while (j < text.length && depth > 0) {
        if (text[j] === open) depth += 1;
        else if (text[j] === close && (close !== ">" || text[j - 1] !== "=")) depth -= 1;
        j += 1;
      }
      if (depth === 0) {
        out += replacer(text.slice(i + 1, j - 1));
        i = j;
        continue;
      }
    }
    out += text[i];
    i += 1;
  }
  return out;
}

function splitFnSignature(sig: string): { prefix: string; generics: string; params: string; ret: string } | null {
  const match = sig.match(/^(function\s+[A-Za-z_$][A-Za-z0-9_$]*)/);
  if (!match) return null;
  const prefix = match[1];
  let i = prefix.length;
  let generics = "";
  if (sig[i] === "<") {
    const end = scanAngleBlock(sig, i);
    if (end !== -1) {
      generics = sig.slice(i + 1, end);
      i = end + 1;
    }
  }
  if (sig[i] !== "(") return null;
  const pEnd = scanParenBlock(sig, i);
  if (pEnd === -1) return null;
  const params = sig.slice(i + 1, pEnd);
  const ret = sig.slice(pEnd + 1);
  return { prefix, generics, params, ret };
}

function collapseAngleArgs(typeText: string): string {
  return replaceBalanced(typeText, "<", ">", () => "<...>");
}

function collapseObjectTypes(typeText: string): string {
  return replaceBalanced(typeText, "{", "}", () => "{ ... }");
}

function fitTsSignature(raw: string, maxFormattedLen: number): string {
  const render = (text: string) => formatCodeSpan(text.replace(/\|/g, "\\|"));
  if (render(raw).length <= maxFormattedLen) return render(raw);

  const parts = splitFnSignature(raw);
  if (!parts) return render(raw);

  let generics = parts.generics ? `<${splitTypeParams(parts.generics).join(", ")}>` : "";
  let params = parts.params;
  let ret = parts.ret;
  const build = () => `${parts.prefix}${generics}(${params})${ret}`;

  if (render(build()).length <= maxFormattedLen) return render(build());

  params = collapseObjectTypes(params);
  if (render(build()).length <= maxFormattedLen) return render(build());

  if (generics) {
    generics = "<...>";
    if (render(build()).length <= maxFormattedLen) return render(build());
  }

  params = collapseAngleArgs(params);
  if (render(build()).length <= maxFormattedLen) return render(build());

  ret = collapseAngleArgs(ret);
  if (render(build()).length <= maxFormattedLen) return render(build());

  params = params.replace(
    /(\bqueryClient\?:\s*)QueryClient\s*\|\s*Accessor<[^>]*>/,
    "$1QueryClient | Accessor<...>",
  );
  if (render(build()).length <= maxFormattedLen) return render(build());

  params = params.replace(
    /(\b[A-Za-z_$][A-Za-z0-9_$]*\??)\s*:\s*[^,]+/g,
    "$1",
  );
  return render(build());
}

function stripTypeParamDefault(segment: string): string {
  let parens = 0;
  let braces = 0;
  let brackets = 0;
  let angles = 0;
  for (let i = 0; i < segment.length; i += 1) {
    const ch = segment[i];
    if (ch === "(") parens += 1;
    else if (ch === ")") parens = Math.max(0, parens - 1);
    else if (ch === "{") braces += 1;
    else if (ch === "}") braces = Math.max(0, braces - 1);
    else if (ch === "[") brackets += 1;
    else if (ch === "]") brackets = Math.max(0, brackets - 1);
    else if (ch === "<") angles += 1;
    else if (ch === ">" && segment[i - 1] !== "=") angles = Math.max(0, angles - 1);
    else if (ch === "=" && segment[i + 1] !== ">" && parens === 0 && braces === 0 && brackets === 0 && angles === 0) {
      return segment.slice(0, i).trim();
    }
  }
  return segment.trim();
}

function splitTypeParams(rawParams: string): string[] {
  const parts: string[] = [];
  let parens = 0;
  let braces = 0;
  let brackets = 0;
  let angles = 0;
  let seg = "";
  for (let i = 0; i < rawParams.length; i += 1) {
    const ch = rawParams[i];
    if (ch === "(") parens += 1;
    else if (ch === ")") parens = Math.max(0, parens - 1);
    else if (ch === "{") braces += 1;
    else if (ch === "}") braces = Math.max(0, braces - 1);
    else if (ch === "[") brackets += 1;
    else if (ch === "]") brackets = Math.max(0, brackets - 1);
    else if (ch === "<") angles += 1;
    else if (ch === ">" && rawParams[i - 1] !== "=") angles = Math.max(0, angles - 1);
    if (ch === "," && parens === 0 && braces === 0 && brackets === 0 && angles === 0) {
      const clean = stripTypeParamDefault(seg);
      if (clean) parts.push(clean);
      seg = "";
    } else {
      seg += ch;
    }
  }
  const last = stripTypeParamDefault(seg);
  if (last) parts.push(last);
  return parts;
}

function resolveTsxModuleFile(relModule: string): string {
  const base = relModule.replace(/^\.\//, "");
  return join(root, "tsx", base.endsWith(".ts") ? base : `${base}.ts`);
}

function findTsxTypeFields(relModule: string, name: string): TsxField[] {
  const file = resolveTsxModuleFile(relModule);
  if (!existsSync(file)) return [];
  const src = readFileSync(file, "utf8").replace(/\r\n/g, "\n");
  const escaped = escapeRegExp(name);

  let openIdx = -1;
  const ifaceMatch = src.match(new RegExp(`^export\\s+(?:declare\\s+)?interface\\s+${escaped}\\b`, "m"));
  if (ifaceMatch && ifaceMatch.index !== undefined) {
    let i = ifaceMatch.index + ifaceMatch[0].length;
    while (i < src.length && /\s/.test(src[i])) i += 1;
    if (src[i] === "<") {
      const closeAngle = scanAngleBlock(src, i);
      if (closeAngle !== -1) i = closeAngle + 1;
    }
    while (i < src.length) {
      const skipped = skipStringOrComment(src, i);
      if (skipped !== -1) {
        i = skipped + 1;
        continue;
      }
      if (src[i] === "{") {
        openIdx = i;
        break;
      }
      if (src[i] === ";") return [];
      i += 1;
    }
  } else {
    const typeMatch = src.match(new RegExp(`^export\\s+(?:declare\\s+)?type\\s+${escaped}\\b`, "m"));
    if (!typeMatch || typeMatch.index === undefined) return [];
    let i = typeMatch.index + typeMatch[0].length;
    while (i < src.length && /\s/.test(src[i])) i += 1;
    if (src[i] === "<") {
      const closeAngle = scanAngleBlock(src, i);
      if (closeAngle !== -1) i = closeAngle + 1;
    }
    while (i < src.length && /\s/.test(src[i])) i += 1;
    if (src[i] !== "=") return [];
    i += 1;
    while (i < src.length && /\s/.test(src[i])) i += 1;
    if (src[i] !== "{") return [];
    openIdx = i;
  }

  if (openIdx === -1) return [];
  const closeIdx = findMatchingBrace(src, openIdx);
  if (closeIdx === -1) return [];

  const fields: TsxField[] = [];
  for (const range of splitTopLevelRanges(src, openIdx + 1, closeIdx, new Set([";", ","]))) {
    const declStart = skipLeadingTrivia(src, range.start, range.end, false);
    if (declStart >= range.end) continue;
    const raw = src.slice(declStart, range.end).trim();
    if (!raw || raw.startsWith("[")) continue;
    const methodMatch = raw.match(/^(?:readonly\s+)?([A-Za-z_$][A-Za-z0-9_$]*\??)\s*((?:<[^>]*>)?\s*\([\s\S]*\)\s*:\s*[\s\S]+)$/);
    if (methodMatch) {
      fields.push({
        name: methodMatch[1],
        type: compact(tightenSignature(methodMatch[2])),
        summary: extractTsDoc(src, declStart),
      });
      continue;
    }
    const propMatch = raw.match(/^(?:readonly\s+)?([A-Za-z_$][A-Za-z0-9_$]*\??)\s*:\s*([\s\S]+)$/);
    if (propMatch) {
      fields.push({
        name: propMatch[1],
        type: compact(tightenSignature(propMatch[2])),
        summary: extractTsDoc(src, declStart),
      });
    }
  }
  return fields;
}

function findTsxConstObjectEntries(relModule: string, name: string): TsxConstEntry[] {
  const file = resolveTsxModuleFile(relModule);
  if (!existsSync(file)) return [];
  const src = readFileSync(file, "utf8").replace(/\r\n/g, "\n");
  const escaped = escapeRegExp(name);
  const constMatch = src.match(new RegExp(`^export\\s+(?:declare\\s+)?const\\s+${escaped}\\s*=\\s*\\{`, "m"));
  if (!constMatch || constMatch.index === undefined) return [];
  const openIdx = constMatch.index + constMatch[0].length - 1;
  const closeIdx = findMatchingBrace(src, openIdx);
  if (closeIdx === -1) return [];

  const entries: TsxConstEntry[] = [];
  for (const range of splitTopLevelRanges(src, openIdx + 1, closeIdx, new Set([","]))) {
    const declStart = skipLeadingTrivia(src, range.start, range.end, false);
    if (declStart >= range.end) continue;
    const raw = src.slice(declStart, range.end).trim();
    const match = raw.match(/^([A-Za-z_$][A-Za-z0-9_$]*)\s*:\s*["'`]([^"'`]+)["'`]/);
    if (match) entries.push({ key: match[1], value: match[2] });
  }
  return entries;
}

function findTsxExportInfo(relModule: string, name: string): TsxExportInfo {
  const file = resolveTsxModuleFile(relModule);
  if (!existsSync(file)) return { signature: "", summary: "" };
  const src = readFileSync(file, "utf8").replace(/\r\n/g, "\n");
  const escaped = escapeRegExp(name);

  const fnRe = new RegExp(`^export\\s+(?:declare\\s+)?function\\s+${escaped}\\b`, "gm");
  const fnMatches = [...src.matchAll(fnRe)];
  if (fnMatches.length > 0) {
    const overloads: string[] = [];
    let implSig = "";
    for (const m of fnMatches) {
      const start = m.index!;
      const parsed = readFunctionSignature(src, start, start + m[0].length);
      if (parsed.isOverload) overloads.push(parsed.signature);
      else if (!implSig) implSig = parsed.signature;
    }
    const rawSigs = overloads.length > 0 ? overloads : [implSig];
    const perSigBudget = Math.floor((300 - (rawSigs.length - 1) * 4) / rawSigs.length);
    return {
      signature: rawSigs.map((s) => fitTsSignature(s, perSigBudget)).join("<br>"),
      summary: extractTsDoc(src, fnMatches[0].index!),
    };
  }

  const classRe = new RegExp(`^export\\s+(?:declare\\s+)?class\\s+${escaped}\\b[^\\n{]*`, "m");
  const classMatch = src.match(classRe);
  if (classMatch && classMatch.index !== undefined) {
    return {
      signature: formatCodeSpan(compact(classMatch[0].replace(/^export\s+(?:declare\s+)?/, ""))),
      summary: extractTsDoc(src, classMatch.index),
    };
  }

  const ifaceRe = new RegExp(`^export\\s+(?:declare\\s+)?interface\\s+${escaped}\\b[^\\n{]*`, "m");
  const ifaceMatch = src.match(ifaceRe);
  if (ifaceMatch && ifaceMatch.index !== undefined) {
    return {
      signature: formatCodeSpan(compact(ifaceMatch[0].replace(/^export\s+(?:declare\s+)?/, ""))),
      summary: extractTsDoc(src, ifaceMatch.index),
    };
  }

  const typeRe = new RegExp(`^export\\s+(?:declare\\s+)?type\\s+${escaped}\\b`, "m");
  const typeMatch = src.match(typeRe);
  if (typeMatch && typeMatch.index !== undefined) {
    let i = typeMatch.index + typeMatch[0].length;
    while (i < src.length && /\s/.test(src[i])) i += 1;
    let params = "";
    if (src[i] === "<") {
      const closeIdx = scanAngleBlock(src, i);
      if (closeIdx !== -1) {
        const parts = splitTypeParams(src.slice(i + 1, closeIdx));
        params = `<${parts.join(", ")}>`;
      }
    }
    return {
      signature: formatCodeSpan(compact(`type ${name}${params}`)),
      summary: extractTsDoc(src, typeMatch.index),
    };
  }

  const constRe = new RegExp(`^export\\s+(?:declare\\s+)?const\\s+${escaped}\\b[^={\\n]*(?:=\\s*([A-Za-z_$][A-Za-z0-9_$.]*))?`, "m");
  const constMatch = src.match(constRe);
  if (constMatch && constMatch.index !== undefined) {
    return {
      signature: formatCodeSpan(compact(constMatch[0].replace(/^export\s+(?:declare\s+)?/, ""))),
      summary: extractTsDoc(src, constMatch.index),
    };
  }

  return { signature: "", summary: "" };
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

function renderUpstreamTsxSection(
  lines: string[],
  heading: string,
  description: string,
  names: string[],
  allow: string[] | undefined,
  label: string,
  driftErrors: string[],
  exclude?: Set<string>,
): void {
  const { items, filtered } = filterAllowed(names, allow, label, driftErrors);
  const visible = exclude ? items.filter((n) => !exclude.has(n)) : items;
  lines.push(heading);
  lines.push("");
  lines.push(filtered ? `${description} Allowlisted subset shown below.` : description);
  lines.push("");
  if (visible.length > 0) {
    lines.push(visible.map((n) => `- \`${n}\``).join("\n"));
    lines.push("");
  }
}

function renderTsxApi(allowlist: ApiAllowlist | null, driftErrors: string[]): string {
  const versions = JSON.parse(readFileSync(join(root, "tsx/vendor/versions.json"), "utf8")) as Record<string, string>;
  const groups = parseTsxAdapterGroups();
  const queryCore = parseDtsExports("tsx/vendor/query-core/index.d.ts");
  const persistCore = parseDtsExports("tsx/vendor/query-persist-client-core/index.d.ts");

  const asyncNames: string[] = [];
  const index = readFileSync(join(root, "tsx/index.ts"), "utf8");
  for (const match of index.matchAll(/export\s*\{([\s\S]*?)\}\s*from\s*"([^"]+)"\s*;/g)) {
    if (!match[2].includes("vendor/query-async-storage-persister")) continue;
    for (const raw of match[1].split(",")) {
      const part = raw.trim().replace(/^type\s+/, "");
      if (!part) continue;
      const aliased = part.split(/\s+as\s+/);
      const name = (aliased[1] ?? aliased[0]).trim();
      if (/^[A-Za-z_$][A-Za-z0-9_$]*$/.test(name)) asyncNames.push(name);
    }
  }

  const lines: string[] = [
    "---",
    "title: TSX API",
    "summary: Reference of public exports in the nsh-query TSX adapter and vendored TanStack packages.",
    "kind: api",
    "---",
    "",
    "## Adapter exports",
    "",
    "| Export | Kind | Signature | Summary |",
    "|---|---|---|---|",
  ];

  const entries: Array<{ name: string; source: string; kind: string; row: string }> = [];
  for (const group of groups) {
    for (const name of group.names) {
      const kind = group.typeOnly.has(name) ? "type" : "value";
      const info = findTsxExportInfo(group.source, name);
      entries.push({
        name,
        source: group.source,
        kind,
        row: `| \`${name}\` | ${kind} | ${info.signature} | ${info.summary} |`,
      });
    }
  }
  entries.sort((a, b) => (a.name < b.name ? -1 : a.name > b.name ? 1 : 0));
  const adapterNames = new Set(entries.map((e) => e.name));
  lines.push(...entries.map((e) => e.row));
  lines.push("");

  for (const entry of entries) {
    if (entry.kind === "type") {
      const fields = findTsxTypeFields(entry.source, entry.name);
      if (fields.length > 0) {
        const hasSummary = fields.some((f) => f.summary);
        lines.push(`### \`${entry.name}\` fields`);
        lines.push("");
        if (hasSummary) {
          lines.push("| Field | Type | Summary |");
          lines.push("|---|---|---|");
          for (const field of fields) {
            lines.push(`| \`${field.name}\` | ${formatCodeSpan(field.type)} | ${field.summary} |`);
          }
        } else {
          lines.push("| Field | Type |");
          lines.push("|---|---|");
          for (const field of fields) {
            lines.push(`| \`${field.name}\` | ${formatCodeSpan(field.type)} |`);
          }
        }
        lines.push("");
      }
    } else if (entry.name === "errorCodes") {
      const codes = findTsxConstObjectEntries(entry.source, entry.name);
      if (codes.length > 0) {
        lines.push("### `errorCodes` values");
        lines.push("");
        lines.push("| Key | Value |");
        lines.push("|---|---|");
        for (const code of codes) {
          lines.push(`| \`${code.key}\` | ${formatCodeSpan(`"${code.value}"`)} |`);
        }
        lines.push("");
      }
    }
  }

  renderUpstreamTsxSection(
    lines,
    "## Vendored `@tanstack/query-core` (upstream)",
    `Upstream re-exports from \`@tanstack/query-core\` ${versions["@tanstack/query-core"]}. See [TanStack Query core docs](https://tanstack.com/query/latest/docs/reference/QueryClient).`,
    queryCore,
    allowlist?.tsx?.queryCore,
    "tsx.queryCore",
    driftErrors,
    adapterNames,
  );

  renderUpstreamTsxSection(
    lines,
    "## Vendored `@tanstack/query-persist-client-core` (upstream)",
    `Upstream re-exports from \`@tanstack/query-persist-client-core\` ${versions["@tanstack/query-persist-client-core"]}. See [TanStack persist client docs](https://tanstack.com/query/latest/docs/framework/react/plugins/persistQueryClient).`,
    persistCore,
    allowlist?.tsx?.persistCore,
    "tsx.persistCore",
    driftErrors,
    adapterNames,
  );

  renderUpstreamTsxSection(
    lines,
    "## Vendored `@tanstack/query-async-storage-persister` (upstream)",
    `Upstream re-exports from \`@tanstack/query-async-storage-persister\` ${versions["@tanstack/query-async-storage-persister"]}. See [TanStack async storage persister docs](https://tanstack.com/query/latest/docs/framework/react/plugins/createAsyncStoragePersister).`,
    [...new Set(asyncNames)].sort(),
    allowlist?.tsx?.asyncStoragePersister,
    "tsx.asyncStoragePersister",
    driftErrors,
    adapterNames,
  );

  return `${lines.join("\n").trimEnd()}\n`;
}

function validateSignatureCells(markdown: string, label: string): string[] {
  const errors: string[] = [];
  for (const line of markdown.split("\n")) {
    if (!line.startsWith("| `")) continue;
    const cols = line.split(/(?<!\\)\|/);
    const name = (cols[1] ?? "").trim();
    const sig = (cols.length >= 6 ? cols[3] : cols[2] ?? "").trim();
    if (!sig) continue;
    if (sig.includes("\n")) {
      errors.push(`${label} ${name}: signature contains newline`);
    }
    if (sig.length > 300) {
      errors.push(`${label} ${name}: signature length ${sig.length} exceeds 300 chars`);
    }
    if (/\{\s*(?:return|const|let|var|if)\b/.test(sig) || /=>\s*\{/.test(sig) || /\breturn\s+/.test(sig) || /\bif\s*\(/.test(sig)) {
      errors.push(`${label} ${name}: signature appears to contain a function body`);
    }
  }
  return errors;
}

const driftErrors: string[] = [];
const allowlist = loadAllowlist();
const rustMd = renderRustApi(allowlist, driftErrors);
const tsxMd = renderTsxApi(allowlist, driftErrors);

if (driftErrors.length > 0) {
  console.error(`API allowlist drift (${driftErrors.length} error(s)):`);
  for (const err of driftErrors) console.error(`  - ${err}`);
  process.exit(1);
}

const signatureErrors = [
  ...validateSignatureCells(rustMd, "rust"),
  ...validateSignatureCells(tsxMd, "tsx"),
];
if (signatureErrors.length > 0) {
  console.error(`Signature validation failed (${signatureErrors.length} error(s)):`);
  for (const err of signatureErrors) console.error(`  - ${err}`);
  process.exit(1);
}

const checkOnly = process.argv.includes("--check");

if (checkOnly) {
  let stale = false;
  for (const [file, want] of [
    [outRust, rustMd],
    [outTsx, tsxMd],
  ] as const) {
    const have = existsSync(file) ? readFileSync(file, "utf8").replace(/\r\n/g, "\n") : "";
    if (have !== want) {
      stale = true;
      console.error(`STALE generated API doc: ${file.slice(root.length + 1)} (run: bun scripts/gen-api-docs.ts)`);
    }
  }
  if (stale) process.exit(1);
  console.log("OK generated API docs are up to date");
} else {
  writeFileSync(outRust, rustMd, "utf8");
  writeFileSync(outTsx, tsxMd, "utf8");
  console.log("Generated site-docs/api/rust/reference.md and site-docs/api/tsx/reference.md");
}
