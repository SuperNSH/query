import { execFileSync } from "node:child_process";
import { cpSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, relative } from "node:path";

interface PackageSpec {
  version: string;
  dist: string;
}

interface ShimSpec {
  file: string;
  source: string;
}

const packages: Record<string, PackageSpec> = {
  "@tanstack/query-core": {
    version: "5.107.1",
    dist: "build/modern",
  },
  "@tanstack/query-persist-client-core": {
    version: "5.107.1",
    dist: "build/modern",
  },
  "@tanstack/query-async-storage-persister": {
    version: "5.107.1",
    dist: "build/modern",
  },
};

const shims: Record<string, ShimSpec> = {};

const root = join(import.meta.dir, "..");
const vendor = join(root, "tsx", "vendor");
const work = mkdtempSync(join(tmpdir(), "nsh-vendor-"));
const names = Object.keys(packages).map((name) => name.slice("@tanstack/".length));

function walk(dir: string): string[] {
  return readdirSync(dir).flatMap((entry) => {
    const full = join(dir, entry);
    return statSync(full).isDirectory() ? walk(full) : [full];
  });
}

function rewrite(file: string): void {
  const depth = relative(vendor, file).split("/").length - 1;
  const up = "../".repeat(depth);
  const text = readFileSync(file, "utf8").replace(
    /(\bfrom\s*|\bimport\s*\(?\s*)(["'])(@tanstack\/[a-z-]+(?:\/[a-z-]+)?)\2/g,
    (_match, lead: string, quote: string, specifier: string) => {
      if (shims[specifier]) {
        return `${lead}${quote}${up}${shims[specifier].file.replace(/\.d\.ts$/, ".js")}${quote}`;
      }
      const name = specifier.slice("@tanstack/".length);
      if (!names.includes(name)) {
        throw new Error(`${relative(root, file)} imports ${specifier}, which is not vendored`);
      }
      return `${lead}${quote}${up}${name}/index.js${quote}`;
    },
  );
  writeFileSync(file, text);
}

try {
  rmSync(vendor, { recursive: true, force: true });
  for (const [name, { version, dist }] of Object.entries(packages)) {
    const unpacked = join(work, name.slice("@tanstack/".length));
    execFileSync("npm", ["pack", "--silent", "--pack-destination", work, `${name}@${version}`], {
      stdio: ["ignore", "ignore", "inherit"],
    });
    const tarball = join(work, `${name.slice(1).replace("/", "-")}-${version}.tgz`);
    execFileSync("mkdir", ["-p", unpacked]);
    execFileSync("tar", ["xzf", tarball, "-C", unpacked, "--strip-components=1"]);
    const target = join(vendor, name.slice("@tanstack/".length));
    for (const file of walk(join(unpacked, dist))) {
      if (!file.endsWith(".js") && !file.endsWith(".d.ts")) continue;
      cpSync(file, join(target, relative(join(unpacked, dist), file)));
    }
    cpSync(join(unpacked, "LICENSE"), join(target, "LICENSE"));
  }
  for (const { file, source } of Object.values(shims)) {
    writeFileSync(join(vendor, file), source);
  }
  for (const file of walk(vendor)) {
    if (file.endsWith(".js") || file.endsWith(".d.ts")) rewrite(file);
  }
  const versions = Object.fromEntries(
    Object.entries(packages).map(([name, { version }]) => [name, version]),
  );
  writeFileSync(join(vendor, "versions.json"), `${JSON.stringify(versions, null, 2)}\n`);
} finally {
  rmSync(work, { recursive: true, force: true });
}
