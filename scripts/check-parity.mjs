#!/usr/bin/env node
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.join(path.dirname(fileURLToPath(import.meta.url)), "..");
const read = (file) => fs.readFileSync(path.join(root, file), "utf8");
const list = (dir, ext) =>
  fs
    .readdirSync(path.join(root, dir), { withFileTypes: true })
    .flatMap((entry) =>
      entry.isDirectory()
        ? list(path.join(dir, entry.name), ext)
        : entry.name.endsWith(ext)
          ? [path.join(dir, entry.name)]
          : [],
    );

const errors = [];

const rustTests = new Set(
  [...list("tests", ".rs"), ...list("src", ".rs")].flatMap((file) =>
    [...read(file).matchAll(/fn ([a-z0-9_]+)/g)].map((match) => match[1]),
  ),
);
let rustCited = 0;
const rust = read("docs/parity-rust.md");
const citedIn = (line) => {
  const inline = [...line.matchAll(/\(`([a-z0-9]+(?:_[a-z0-9]+){2,})`\)/g)].map((match) => match[1]);
  if (!line.startsWith("|")) return inline;
  const cells = line.slice(1, -1).split(" | ");
  const test = cells.length >= 5 ? cells[3] : cells.length === 2 ? cells[1] : "";
  return [...inline, ...[...test.matchAll(/`([a-z0-9]+(?:_[a-z0-9]+)+)`/g)].map((match) => match[1])];
};
for (const name of rust.split("\n").flatMap(citedIn)) {
  rustCited += 1;
  if (!rustTests.has(name)) errors.push(`docs/parity-rust.md: no Rust test named ${name}`);
}

const typescript = read("docs/parity-typescript.md");
const refs = new Set();
for (const match of typescript.matchAll(/^\| (T\d+) \| `([^`]+)`: (.*) \|$/gm)) {
  const [, ref, file, title] = match;
  refs.add(ref);
  const source = path.join("examples/tsx-app/tests", file);
  if (!fs.existsSync(path.join(root, source)) || !read(source).includes(title)) {
    errors.push(`docs/parity-typescript.md: ${ref} names no test in ${file}: ${title}`);
  }
}
for (const match of typescript.matchAll(/\bT\d+\b/g)) {
  if (!refs.has(match[0])) errors.push(`docs/parity-typescript.md: ${match[0]} is cited but not defined`);
}

if (rustCited === 0 || refs.size === 0) errors.push("parity files: no test references found");
if (errors.length > 0) {
  console.error(errors.join("\n"));
  process.exit(1);
}
console.log(`OK ${rustCited} Rust and ${refs.size} TypeScript test references`);
