import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

const root = resolve(import.meta.dir, "..");
const outRust = join(root, "site-docs/api/rust/reference.md");
const outTsx = join(root, "site-docs/api/tsx/reference.md");
const allowlistPath = join(root, "scripts/api-allowlist.json");
const TSX_EXAMPLES = "examples/tsx-app/tests/api_examples.tsx";
const RUST_EXAMPLES = "tests/api_examples.rs";

type UpstreamPackage = "queryCore" | "persistCore" | "asyncStoragePersister";

interface MemberDoc {
  summary: string;
  default?: string;
  type?: string;
}

interface MemberSource {
  package?: UpstreamPackage;
  declarations?: string[];
  hidden?: string[];
  members?: Record<string, MemberDoc>;
  groups?: Array<{ title: string; members: Record<string, MemberDoc> }>;
  substitute?: Record<string, string>;
  types?: Record<string, string>;
  note?: string;
}

interface TsxItem extends MemberSource {
  name: string;
  package: UpstreamPackage;
  summary: string;
  url: string;
  signature?: string;
  last?: boolean;
}

interface RustItem {
  name: string;
  crate: string;
  kind: string;
  signature: string;
  summary: string;
  url: string;
  details?: string;
  errors?: string;
  panics?: string;
  fields?: Array<{ name: string; type: string; summary: string }>;
  variants?: Array<{ signature: string; summary: string }>;
  methods?: Array<{ signature: string; summary: string }>;
}

interface ForeignType {
  name: string;
  path: string;
  summary: string;
}

interface ApiAllowlist {
  tsx: {
    adapterTypes: Record<string, MemberSource>;
    items: TsxItem[];
    more: Array<{ topic: string; url: string }>;
  };
  rust: { crates: Record<string, string>; items: RustItem[]; foreign: ForeignType[] };
}

interface Section {
  title: string;
  intro?: string;
  names: string[];
  extraTask?: { title: string; name: string };
}

interface Doc {
  summary: string;
  details: string[];
  errors: string;
  panics: string;
  throws: string[];
}

interface Member {
  name: string;
  optional: boolean;
  type: string;
  method: boolean;
}

const errors: string[] = [];

const TSX_SECTIONS: Section[] = [
  {
    title: "Load data",
    names: [
      "useQuery", "UseQueryOptions", "QueryObserverResult", "QueryFunctionContext", "useQueries", "UseQueriesOptions", "queryOptions",
      "skipToken", "keepPreviousData", "QueryKey", "QueryFunction", "StaleTime", "NetworkMode", "QueryStatus", "FetchStatus",
      "QueriesResults", "DefinedInitialDataOptions", "UndefinedInitialDataOptions",
    ],
  },
  {
    title: "Load lists page by page",
    names: ["useInfiniteQuery", "UseInfiniteQueryOptions", "InfiniteQueryObserverResult", "InfiniteData", "infiniteQueryOptions"],
  },
  {
    title: "Change data",
    names: [
      "useMutation", "UseMutationOptions", "UseMutationResult", "MutateOptions", "MutationFunctionContext", "mutationOptions",
      "MutationStatus", "UseMutateFunction",
    ],
  },
  {
    title: "Set up the client",
    names: ["QueryClientProvider", "QueryClientProviderProps", "useQueryClient", "QueryClientConfig", "DefaultOptions"],
  },
  {
    title: "Read and change the cache",
    names: [
      "QueryClient", "QueryFilters", "InvalidateQueryFilters", "MutationFilters", "RefetchOptions", "CancelOptions", "SetDataOptions",
      "QueryState", "QueryCache", "QueryCacheConfig", "MutationCache", "MutationCacheConfig",
    ],
    extraTask: { title: "React to every query and mutation", name: "QueryCache" },
  },
  { title: "Load data early", names: ["usePrefetchQuery", "usePrefetchInfiniteQuery"] },
  {
    title: "Watch activity",
    names: [
      "useIsFetching", "useIsMutating", "useMutationState", "MutationStateOptions", "MutationState", "useQueryDiagnostics",
      "QueryDiagnostics", "QueryDiagnosticEntry", "MutationDiagnosticEntry",
    ],
  },
  {
    title: "Handle errors",
    names: [
      "errorCodes", "NshQueryError", "QueryErrorResetBoundary", "QueryErrorResetBoundaryProps", "useQueryErrorResetBoundary",
      "QueryErrorResetValue", "isCancelledError", "CancelledError", "useSuspenseQuery", "useSuspenseInfiniteQuery", "useSuspenseQueries",
    ],
  },
  {
    title: "Keep data after a restart",
    names: [
      "createStoragePersister", "StoragePersisterOptions", "PersistQueryClientProvider", "PersistQueryClientProviderProps",
      "PersistQueryClientOptions", "useIsRestoring", "IsRestoringProvider", "HydrationBoundary", "HydrationBoundaryProps", "dehydrate",
      "hydrate", "DehydrateOptions", "HydrateOptions", "DehydratedState", "Persister", "PersistedClient", "removeOldestQuery",
      "createAsyncStoragePersister", "AsyncPersistRetryer",
    ],
  },
  { title: "Follow the connection and the app state", names: ["onlineManager", "focusManager", "environmentManager", "isServer"] },
];

const TSX_EXAMPLE_FOR: Record<string, string> = {
  useQuery: "use-query",
  useQueries: "use-queries",
  queryOptions: "query-options",
  useInfiniteQuery: "use-infinite-query",
  useMutation: "use-mutation",
  QueryClientProvider: "query-client-provider",
  QueryClient: "query-client",
  QueryCache: "cache-callbacks",
  createStoragePersister: "persist",
  errorCodes: "error-codes",
};

const RUST_SECTIONS: Section[] = [
  {
    title: "Load data",
    names: [
      "use_query", "use_query_with", "use_query_config", "use_query_by", "use_query_by_config", "use_query_with_policy",
      "use_query_manual", "use_query_manual_opts", "use_query_unsignalled", "use_query_unsignalled_opts", "use_query_select",
      "use_queries", "use_queries_combined", "Query", "QueryContext", "QueryKey", "QuerySignal", "Fetched", "Status", "FetchStatus",
      "QueryStatus",
    ],
  },
  {
    title: "Set query options",
    names: ["QueryOptions", "QueryConfig", "CachePolicy", "RetryPolicy", "RefetchTrigger", "RequestPolicy", "NetworkMode"],
  },
  {
    title: "Load lists page by page",
    names: ["use_infinite_query", "InfiniteQueryOptions", "InfiniteQuery", "PageDirection"],
  },
  {
    title: "Change data",
    names: [
      "use_mutation", "use_mutation_with", "use_mutation_with_context", "MutationOptions", "Mutation", "MutateOptions",
      "MutationDefaults", "MutationStatus",
    ],
  },
  {
    title: "Read and change the cache",
    names: [
      "query_client", "QueryClient", "QueryFilters", "QueryType", "KeyPredicate", "MutationFilters", "QueryState", "MutationState",
      "match_query", "match_mutation", "hash_key",
    ],
  },
  { title: "Load data early", names: ["use_prefetch_query", "use_prefetch_infinite_query"] },
  {
    title: "Handle errors",
    names: ["FetchQueryError", "QueryError", "QueryErrorKind", "use_query_error_reset_boundary", "QueryErrorResetBoundary"],
  },
  {
    title: "Watch activity",
    names: [
      "use_is_fetching", "use_is_mutating", "use_mutation_state", "use_diagnostics", "ClientDiagnostic", "QueryDiagnostic",
      "MutationDiagnostic",
    ],
  },
  {
    title: "React to every query and mutation",
    names: [
      "QueryClientConfig", "QueryCacheCallbacks", "MutationCacheCallbacks", "QueryCache", "MutationCache", "CacheSubscription",
      "CacheEvent", "MutationCacheEvent",
    ],
  },
  { title: "Follow the connection and the app state", names: ["online_manager", "OnlineManager", "focus_manager", "FocusManager"] },
  {
    title: "Keep data after a restart",
    intro: "This section needs the `persist` feature.",
    names: [
      "persist_to_storage", "persist_to_storage_with", "restore_from_storage", "restore_from_storage_with", "PersistOptions",
      "dehydrate", "dehydrate_with", "DehydrateOptions", "hydrate", "hydrate_with", "HydrateOptions", "DehydratedState",
      "DehydratedQuery", "DehydratedMutation", "use_is_restoring",
    ],
  },
  { title: "Follow HTTP cache headers", intro: "This section needs the `http-cache` feature.", names: ["HttpCache", "HttpBackend"] },
];

const RUST_EXAMPLE_FOR: Record<string, string> = {
  use_query: "use-query",
  use_query_with: "use-query-with",
  use_queries: "use-queries",
  use_infinite_query: "use-infinite-query",
  use_mutation_with: "use-mutation-with",
  Mutation: "mutate-async",
  query_client: "query-client",
  FetchQueryError: "fetch-query",
  persist_to_storage: "persist",
};

const RUST_METHOD_GROUPS: Record<string, Array<{ title: string; names: string[] }>> = {
  QueryClient: [
    {
      title: "Read and write data",
      names: [
        "data", "data_of", "get_query_data", "get_queries_data", "with_query_data", "set_data", "set_data_of", "set_query_data",
        "update_query_data", "set_queries_data", "get_query_state", "query_states", "mutation_states", "all_infinite_queries",
      ],
    },
    {
      title: "Reload and remove data",
      names: [
        "invalidate", "invalidate_queries", "refetch_queries", "cancel", "cancel_queries", "reset_queries", "remove", "remove_queries",
        "clear",
      ],
    },
    {
      title: "Load data outside a view",
      names: [
        "fetch_query", "fetch_query_with_policy", "query", "query_selected", "ensure_query_data", "prefetch", "fetch_infinite_query",
        "infinite_query", "ensure_infinite_query_data", "prefetch_infinite_query",
      ],
    },
    {
      title: "Set defaults",
      names: [
        "set_default_options", "get_default_options", "set_query_defaults", "get_query_defaults", "set_mutation_defaults",
        "get_mutation_defaults", "set_config",
      ],
    },
    {
      title: "Other",
      names: ["is_fetching", "is_mutating", "resume_paused_mutations", "get_query_cache", "get_mutation_cache", "diagnostics"],
    },
  ],
  Query: [
    { title: "Read the data", names: ["data", "with", "select", "error", "key"] },
    {
      title: "Check the state",
      names: [
        "status_v5", "fetch_status", "is_pending", "is_success", "is_error", "is_failure", "is_loading", "is_initial_loading",
        "is_fetching", "is_refetching", "is_paused", "is_stale", "is_placeholder_data", "is_enabled", "is_loading_error",
        "is_refetch_error", "is_fetched", "is_fetched_after_mount", "status",
      ],
    },
    { title: "Change or reload the data", names: ["refetch", "set_data", "rollback"] },
    {
      title: "Times and counts",
      names: [
        "data_updated_at", "last_updated_at_ms", "error_updated_at", "error_update_count", "failure_count", "failure_reason", "retry_count",
      ],
    },
  ],
};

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

function escapeRegExp(text: string): string {
  return text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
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

function bracketDelta(text: string): number {
  let delta = 0;
  for (let i = text.length - 1; i >= 0; i -= 1) {
    if (text[i] === "]") delta += 1;
    else if (text[i] === "[") delta -= 1;
  }
  return delta;
}

function scanAngleBlock(src: string, openIdx: number, allowSingleQuote = true): number {
  let depth = 0;
  let i = openIdx;
  while (i < src.length) {
    const skipped = skipStringOrComment(src, i, allowSingleQuote);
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

const sources = new Map<string, string>();

function readSource(relPath: string): string {
  let text = sources.get(relPath);
  if (text === undefined) {
    const full = join(root, relPath);
    text = existsSync(full) ? readFileSync(full, "utf8").replace(/\r\n/g, "\n") : "";
    sources.set(relPath, text);
  }
  return text;
}

function loadAllowlist(): ApiAllowlist {
  if (!existsSync(allowlistPath)) {
    console.error("Missing scripts/api-allowlist.json");
    process.exit(1);
  }
  return JSON.parse(readFileSync(allowlistPath, "utf8")) as ApiAllowlist;
}

function slugOf(name: string): string {
  return name.toLowerCase().replace(/[^a-z0-9\s-]/g, "");
}

function code(text: string): string {
  return formatCodeSpan(tightenSignature(text).replace(/,\s*}/g, " }"));
}

function cell(text: string): string {
  return text.replace(/\s+/g, " ").trim().replace(/(?<!\\)\|/g, "\\|");
}

function table(header: string[], rows: string[][]): string[] {
  if (rows.length === 0) return [];
  const used = header.map((_, index) => rows.some((row) => row[index] !== ""));
  const line = (cells: string[]) => `| ${cells.filter((_, index) => used[index]).map(cell).join(" | ")} |`;
  return [line(header), `|${header.filter((_, index) => used[index]).map(() => "---|").join("")}`, ...rows.map(line), ""];
}

function splitDefault(summary: string): { text: string; value: string } {
  const match = summary.match(/^([\s\S]*?)\s*Default: ([\s\S]+)\.$/);
  return match ? { text: match[1], value: match[2] } : { text: summary, value: "" };
}

function exampleLines(path: string, region: string): string[] {
  const lines = readSource(path).split("\n");
  const start = lines.findIndex((line) => line.trim() === `// #region ${region}`);
  const end = lines.findIndex((line) => line.trim() === `// #endregion ${region}`);
  if (start === -1 || end < start) {
    errors.push(`${path}: no region "${region}"`);
    return [];
  }
  const lang = path.endsWith(".rs") ? "rust" : "tsx";
  return ["**Example**", "", `<!-- sample: ${path}#${region} -->`, `\`\`\`${lang}`, ...lines.slice(start + 1, end), "```", ""];
}

function indexTable(sections: Section[]): string[] {
  return [
    "## Find what you need",
    "",
    ...table(
      ["Task", "Start with"],
      sections.flatMap((section) => [
        [`[${section.title}](#${slugOf(section.title).replace(/\s+/g, "-")})`, `\`${section.names[0]}\``],
        ...(section.extraTask ? [[`[${section.extraTask.title}](#${slugOf(section.extraTask.name)})`, `\`${section.extraTask.name}\``]] : []),
      ]),
    ),
  ];
}

function checkSections(label: string, sections: Section[], names: string[]): void {
  const placed = sections.flatMap((section) => section.names);
  for (const name of names) {
    if (!placed.includes(name)) errors.push(`${label}: "${name}" is exported but has no section in scripts/gen-api-docs.ts`);
  }
  for (const [index, name] of placed.entries()) {
    if (!names.includes(name)) errors.push(`${label}: "${name}" has a section but is not an adapter export or an allowlisted item`);
    if (placed.indexOf(name) !== index) errors.push(`${label}: "${name}" is placed twice`);
  }
}

function expandAliases(text: string, aliases: Map<string, { params: string[]; body: string }>): string {
  let out = text;
  for (let pass = 0; pass < 6; pass += 1) {
    const before = out;
    for (const [name, alias] of aliases) {
      const match = new RegExp(`(?<![\\w$.])${escapeRegExp(name)}(?![\\w$])`).exec(out);
      if (!match) continue;
      let end = match.index + name.length;
      let args: string[] = [];
      if (out[end] === "<") {
        const close = scanAngleBlock(out, end);
        args = splitTopLevelRanges(out, end + 1, close, new Set([","]), false).map((range) => out.slice(range.start, range.end).trim());
        end = close + 1;
      }
      let body = alias.body;
      for (const [index, raw] of alias.params.entries()) {
        const [param, fallback] = raw.split(/\s*=\s*(?!>)/);
        const paramName = param.split(/\s+extends\s+/)[0].trim();
        const value = args[index] ?? fallback ?? paramName;
        body = body.replace(new RegExp(`(?<![\\w$])${escapeRegExp(paramName)}(?![\\w$])`, "g"), () => value);
      }
      const whole = match.index === 0 && end === out.length;
      if (!whole && body.startsWith("(") && /^\s*=>/.test(body.slice(scanParenBlock(body, 0) + 1))) body = `(${body})`;
      out = out.slice(0, match.index) + body + out.slice(end);
    }
    if (out === before) break;
  }
  return out;
}

function emptyDoc(): Doc {
  return { summary: "", details: [], errors: "", panics: "", throws: [] };
}

function paragraphs(lines: string[]): string[] {
  return lines
    .join("\n")
    .split(/\n\s*\n/)
    .map((part) => part.replace(/\s+/g, " ").trim().replace(/\[(`[^`]+`)\]/g, "$1"))
    .filter(Boolean);
}

function rustDoc(src: string, index: number): Doc & { feature: string } {
  const lines = src.slice(0, index).split("\n");
  lines.pop();
  const collected: string[] = [];
  let feature = "";
  for (let i = lines.length - 1; i >= 0; i -= 1) {
    const trimmed = lines[i].trim();
    const doc = trimmed.match(/^\/\/\/ ?(.*)$/);
    if (doc) collected.push(doc[1]);
    else if (trimmed.startsWith("#[") && bracketDelta(trimmed) === 0) feature = trimmed.match(/cfg\(feature\s*=\s*"([^"]+)"\)/)?.[1] ?? feature;
    else break;
  }
  const parts: Record<string, string[]> = { "": [] };
  let current = "";
  for (const line of collected.reverse()) {
    const heading = line.match(/^# (\w+)/);
    if (heading) {
      current = heading[1];
      parts[current] = [];
    } else parts[current].push(line);
  }
  const [summary = "", ...details] = paragraphs(parts[""]);
  return {
    ...emptyDoc(),
    summary,
    details,
    errors: paragraphs(parts.Errors ?? []).join(" "),
    panics: paragraphs(parts.Panics ?? []).join(" "),
    feature,
  };
}

function tsDoc(src: string, index: number): Doc {
  const before = src.slice(0, index).trimEnd();
  if (!before.endsWith("*/")) return emptyDoc();
  const start = before.lastIndexOf("/**");
  const text: string[] = [];
  const throws: string[] = [];
  let inTag = false;
  for (const raw of before.slice(start + 3, -2).split("\n")) {
    const line = raw.replace(/^\s*\*\s?/, "").trim();
    if (line.startsWith("@")) {
      inTag = true;
      if (line.startsWith("@throws ")) throws.push(line.slice(8));
    } else if (!inTag) text.push(line);
  }
  const [summary = "", ...details] = paragraphs(text);
  return { ...emptyDoc(), summary, details, throws };
}

function statementEnd(src: string, start: number): number {
  return splitTopLevelRanges(src, start, src.length, new Set([";"]))[0].end;
}

function bodyOpen(src: string, start: number): number {
  let i = start;
  while (i < src.length && src[i] !== "{") {
    if (src[i] === "<") i = scanAngleBlock(src, i);
    i += 1;
  }
  return i;
}

const RUST_MODULES = [...readSource("src/lib.rs").matchAll(/^mod (\w+);/gm)].map((match) => match[1]);

function rustAliases(): Map<string, { params: string[]; body: string }> {
  const aliases = new Map<string, { params: string[]; body: string }>();
  for (const module of RUST_MODULES) {
    for (const match of readSource(`src/${module}.rs`).matchAll(/^(?:pub\(crate\) )?type (\w+)(?:<([^=]*)>)? =\s*([^;]+);/gm)) {
      aliases.set(match[1], { params: (match[2] ?? "").split(",").map((param) => param.trim()).filter(Boolean), body: match[3].replace(/\s+/g, " ") });
    }
  }
  return aliases;
}

const RUST_ALIASES = rustAliases();

function rustSignature(raw: string): string {
  const tidy = tightenSignature(raw.replace(/\bcrate::(?:[a-z0-9_]+::)*/g, ""))
    .replace(/,\s*$/, "")
    .replace(/\s+where$/, "")
    .replace(/\bmut self\b/g, "self");
  return expandAliases(tidy, RUST_ALIASES);
}

function rustExports(): Array<{ name: string; module: string }> {
  const out: Array<{ name: string; module: string }> = [];
  for (const match of readSource("src/lib.rs").matchAll(/pub use (\w+)::\{([^}]*)\};|pub use (\w+)::(\w+);/g)) {
    for (const raw of (match[2] ?? match[4]).split(",")) {
      const name = raw.trim().split(/\s+as\s+/).pop()!;
      if (name) out.push({ name, module: match[1] ?? match[3] });
    }
  }
  return out;
}

interface RustEntry {
  name: string;
  kind: string;
  signature: string;
  doc: Doc;
  url: string;
  rows: { fields: RustRow[]; variants: RustRow[]; methods: RustRow[] };
}

interface RustRow {
  name: string;
  signature: string;
  doc: Doc;
}

function rustBlockRows(src: string, open: number, pattern: RegExp, owner: string): RustRow[] {
  const rows: RustRow[] = [];
  for (const range of splitTopLevelRanges(src, open + 1, findMatchingBrace(src, open, false), new Set([","]), false)) {
    const start = skipLeadingTrivia(src, range.start, range.end, true);
    const match = src.slice(start, range.end).trim().match(pattern);
    if (!match) continue;
    const doc = rustDoc(src, start);
    if (!doc.summary) errors.push(`${owner}: "${match[1]}" has no doc comment`);
    rows.push({ name: match[1], signature: rustSignature(match[2] ?? match[0]), doc });
  }
  return rows;
}

function rustMethods(name: string): RustRow[] {
  const rows: RustRow[] = [];
  for (const module of RUST_MODULES) {
    const src = readSource(`src/${module}.rs`);
    for (const block of src.matchAll(new RegExp(`^impl(?:<[^>]*>)?\\s+${escapeRegExp(name)}\\b[^{]*\\{`, "gm"))) {
      const open = block.index! + block[0].length - 1;
      const close = findMatchingBrace(src, open, false);
      for (const match of src.slice(open, close).matchAll(/^ {4}pub (?:const |async )*fn (\w+)/gm)) {
        const start = open + match.index!;
        if (rows.some((row) => row.name === match[1])) continue;
        const doc = rustDoc(src, start);
        if (!doc.summary) errors.push(`${name}::${match[1]} has no doc comment`);
        if (doc.feature) doc.summary = doc.summary.replace(/(\s*Default: |$)/, (tail) => ` Needs the \`${doc.feature}\` feature.${tail}`);
        rows.push({
          name: match[1],
          signature: rustSignature(src.slice(start, findRustFnEnd(src, start))).trim().replace(/^pub /, ""),
          doc,
        });
      }
    }
  }
  return rows;
}

function rustEntry(module: string, name: string): RustEntry | null {
  const src = readSource(`src/${module}.rs`);
  const match = new RegExp(`^pub (async fn|fn|struct|enum|type|trait|const) ${escapeRegExp(name)}\\b`, "m").exec(src);
  if (!match) {
    errors.push(`src/${module}.rs: "${name}" not found`);
    return null;
  }
  const kind = match[1];
  const doc = rustDoc(src, match.index);
  const rows: RustEntry["rows"] = { fields: [], variants: [], methods: [] };
  const end = findRustFnEnd(src, match.index);
  let signature = src.slice(match.index, end);
  if (kind === "struct" || kind === "enum") {
    if (kind === "struct" && src[end] === ";") {
      const first = signature.search(/[<(]/);
      const tuple = signature[first] === "<" ? signature.indexOf("(", scanAngleBlock(signature, first, false)) : first;
      if (tuple !== -1) signature = signature.slice(0, tuple);
    }
    if (src[end] === "{") {
      if (kind === "struct") rows.fields = rustBlockRows(src, end, /^pub (\w+)\s*:\s*([\s\S]+)$/, name);
      else rows.variants = rustBlockRows(src, end, /^(\w+)[\s\S]*$/, name);
    }
    rows.methods = rustMethods(name);
  }
  if (!doc.summary) errors.push(`Rust export "${name}" has no doc comment`);
  return { name, kind, signature: rustSignature(signature), doc, url: "", rows };
}

function rustUpstreamEntry(item: RustItem): RustEntry {
  const row = (name: string, signature: string, summary: string): RustRow => ({ name, signature, doc: { ...emptyDoc(), summary } });
  return {
    name: item.name,
    kind: item.kind,
    signature: item.signature,
    url: item.url,
    doc: { ...emptyDoc(), summary: item.summary, details: item.details ? [item.details] : [], errors: item.errors ?? "", panics: item.panics ?? "" },
    rows: {
      fields: (item.fields ?? []).map((field) => row(field.name, field.type, field.summary)),
      variants: (item.variants ?? []).map((variant) => row(variant.signature.match(/^\w+/)![0], variant.signature, variant.summary)),
      methods: (item.methods ?? []).map((method) => row(method.signature.match(/(?:fn|type) (\w+)/)![1], method.signature, method.summary)),
    },
  };
}

function rustRowNotes(rows: RustRow[], key: "errors" | "panics", label: string): string[] {
  const byText = new Map<string, string[]>();
  for (const row of rows) {
    if (row.doc[key]) byText.set(row.doc[key], [...(byText.get(row.doc[key]) ?? []), `\`${row.name}\``]);
  }
  return [...byText].flatMap(([text, names]) => [`${label} (${names.join(", ")}): ${text}`, ""]);
}

function rustRowTable(first: string, second: string, rows: RustRow[]): string[] {
  return [
    ...table(
      [first, second, "Default", "Summary"],
      rows.map((row) => {
        const { text, value } = splitDefault([row.doc.summary, ...row.doc.details].join(" "));
        return [`\`${row.name}\``, second ? code(row.signature) : "", value, text];
      }),
    ),
    ...rustRowNotes(rows, "errors", "**Errors**"),
    ...rustRowNotes(rows, "panics", "**Panics**"),
  ];
}

function renderRustEntry(entry: RustEntry, heading: string): string[] {
  const { doc, rows } = entry;
  const lines = [`### ${heading}`, "", doc.summary, ""];
  for (const detail of doc.details) lines.push(detail, "");
  lines.push(`**Signature:** ${code(entry.signature)}`, "");
  if (doc.errors) lines.push(`**Errors:** ${doc.errors}`, "");
  if (doc.panics) lines.push(`**Panics:** ${doc.panics}`, "");
  if (entry.name in RUST_EXAMPLE_FOR) lines.push(...exampleLines(RUST_EXAMPLES, RUST_EXAMPLE_FOR[entry.name]));
  if (rows.variants.length > 0) {
    const plain = rows.variants.every((row) => row.signature === row.name);
    lines.push(...rustRowTable("Variant", plain ? "" : "Shape", rows.variants));
  }
  if (rows.fields.length > 0) lines.push(...rustRowTable("Field", "Type", rows.fields));
  const groups = RUST_METHOD_GROUPS[entry.name];
  if (groups) {
    for (const row of rows.methods) {
      if (!groups.some((group) => group.names.includes(row.name))) errors.push(`${entry.name}::${row.name} has no method group`);
    }
    for (const group of groups) {
      const picked = group.names.flatMap((name) => rows.methods.find((row) => row.name === name) ?? []);
      if (picked.length !== group.names.length) errors.push(`${entry.name}: group "${group.title}" lists a missing method`);
      lines.push(`**${group.title}**`, "", ...rustRowTable("Method", "Signature", picked));
    }
  } else if (rows.methods.length > 0) lines.push(...rustRowTable(entry.kind === "trait" ? "Item" : "Method", "Signature", rows.methods));
  if (entry.url) lines.push(`Full details: [docs.rs](${entry.url}).`, "");
  return lines;
}

function renderRustApi(allowlist: ApiAllowlist): string {
  const lock = readSource("Cargo.lock");
  for (const [crate, version] of Object.entries(allowlist.rust.crates)) {
    const locked = lock.match(new RegExp(`name = "${escapeRegExp(crate)}"\\nversion = "([^"]+)"`))?.[1];
    if (locked !== version) errors.push(`scripts/api-allowlist.json describes ${crate} ${version}, but Cargo.lock has ${locked}. Review its items and update the version.`);
  }
  const exported = rustExports();
  const entries = new Map<string, RustEntry>();
  for (const { name, module } of exported) {
    if (RUST_MODULES.includes(module)) {
      const entry = rustEntry(module, name);
      if (entry) entries.set(name, entry);
    }
  }
  for (const item of allowlist.rust.items) {
    if (!exported.some((entry) => entry.name === item.name)) errors.push(`scripts/api-allowlist.json: "${item.name}" is not exported by src/lib.rs`);
    entries.set(item.name, rustUpstreamEntry(item));
  }
  checkSections("Rust", RUST_SECTIONS, [...entries.keys()]);

  const lines = [
    "---",
    "title: Rust API",
    "summary: Every hook, method, option, and type that Rust apps use from the nsh_query crate.",
    "kind: api",
    "---",
    "",
    "Import every item with its own heading from `nsh_query`. Some signatures also use [types from other crates](#types-from-other-crates). For TSX, see the [TSX API](/query/latest/docs/api/tsx/).",
    "",
    "The examples leave out imports. In them, `fetch_todos`, `fetch_todo`, `fetch_page`, and `save_todo` are your own async functions. `TodoPage` is your own type with the fields `items` and `next`.",
    "",
    "A hook is *mounted* while the component that called it is on screen. A *fetcher* is your async function that loads the data.",
    "",
    "Call hooks, the client, and the managers only from components, event handlers, and `spawn` tasks. On another thread, they panic. A value from a hook, such as `Query`, can also panic after its component is gone.",
    "",
    "In signatures, `T` is your data type and `E` is your error type. Method tables leave out the word `pub`.",
    "",
    ...indexTable(RUST_SECTIONS),
  ];
  const slugs = [...entries.keys()].map(slugOf);
  for (const section of RUST_SECTIONS) {
    lines.push(`## ${section.title}`, "");
    if (section.intro) lines.push(section.intro, "");
    for (const name of section.names) {
      const entry = entries.get(name);
      if (!entry) continue;
      const twin = entry.kind === "fn" && slugs.filter((slug) => slug === slugOf(name)).length > 1;
      lines.push(...renderRustEntry(entry, `\`${name}\`${twin ? " function" : ""}`));
    }
  }
  const body = lines.join("\n");
  for (const type of allowlist.rust.foreign) {
    if (!new RegExp(`(?<!\\w)${escapeRegExp(type.name)}(?!\\w)`).test(body)) errors.push(`scripts/api-allowlist.json: rust.foreign lists "${type.name}", which the page does not use`);
  }
  const more = Object.keys(allowlist.rust.crates).map((crate) => `[${crate}](https://docs.rs/${crate}/${allowlist.rust.crates[crate]})`);
  lines.push("## Types from other crates", "", `Some types on this page come from the crates ${more.join(" and ")}. nsh-query exports only the ones with a heading above.`, "", "Signatures also use the types below. Import them from the path shown. All other types come from the Rust standard library.", "");
  lines.push(...table(["Name", "Import", "Summary"], allowlist.rust.foreign.map((type) => [`\`${type.name}\``, `\`${type.path}\``, type.summary])));
  return `${lines.join("\n").trimEnd()}\n`;
}

const DTS_FILES: Record<UpstreamPackage, string[]> = {
  queryCore: readdirSync(join(root, "tsx/vendor/query-core")).sort().filter((file) => file.endsWith(".d.ts")).map((file) => `tsx/vendor/query-core/${file}`),
  persistCore: ["persist", "retryStrategies", "createPersister"].map((file) => `tsx/vendor/query-persist-client-core/${file}.d.ts`),
  asyncStoragePersister: ["tsx/vendor/query-async-storage-persister/index.d.ts"],
};

const EXPANDED_TYPES = [
  "RetryValue", "ShouldRetryFunction", "RetryDelayValue", "RetryDelayFunction", "StaleTimeFunction", "StaleTime", "QueryBooleanOption",
  "ThrowOnError", "NetworkMode", "PlaceholderDataFunction", "InitialDataFunction", "GetNextPageParamFunction",
  "GetPreviousPageParamFunction", "QueryTypeFilter", "FetchStatus", "MutationStatus", "QueryStatus", "MutationFunction", "MutationScope",
  "QueryKeyHashFunction", "TransformerFn", "Promisable", "MaybePromise", "FetchDirection",
];

function dtsText(path: string): string {
  const key = `${path}#code`;
  let text = sources.get(key);
  if (text === undefined) {
    text = readSource(path).replace(/\/\*[\s\S]*?\*\//g, "").replace(/^\/\/.*$/gm, "");
    sources.set(key, text);
  }
  return text;
}

function publicSource(name: string): string | undefined {
  for (const match of dtsText("tsx/vendor/query-core/index.d.ts").matchAll(/^import \{([^}]*)\} from "\.\/([^"]+)\.js";/gm)) {
    const names = match[1].split(",").map((raw) => raw.trim().replace(/^type\s+/, "").split(/\s+as\s+/).pop());
    if (names.includes(name)) return `tsx/vendor/query-core/${match[2]}.d.ts`;
  }
  return undefined;
}

function dtsDeclaration(name: string, pkg?: UpstreamPackage): { src: string; kind: string; start: number; afterName: number } | null {
  const exported = pkg && pkg !== "queryCore" ? undefined : publicSource(name);
  const paths = [...(exported ? [exported] : []), ...(pkg ? DTS_FILES[pkg] : Object.values(DTS_FILES).flat())];
  const re = new RegExp(`^(?:export )?(?:declare )?(class|interface|type|function|const) ${escapeRegExp(name)}(?![\\w$])`, "m");
  for (const path of paths) {
    const src = dtsText(path);
    const match = re.exec(src);
    if (match) return { src, kind: match[1], start: match.index, afterName: match.index + match[0].length };
  }
  return null;
}

function typeParams(src: string, afterName: number): { params: string[]; end: number } {
  if (src[afterName] !== "<") return { params: [], end: afterName };
  const close = scanAngleBlock(src, afterName);
  const params = splitTopLevelRanges(src, afterName + 1, close, new Set([","])).map((range) => src.slice(range.start, range.end).trim());
  return { params: params.filter(Boolean), end: close + 1 };
}

function tsAliases(): Map<string, { params: string[]; body: string }> {
  const aliases = new Map<string, { params: string[]; body: string }>();
  for (const name of EXPANDED_TYPES) {
    const found = dtsDeclaration(name);
    if (!found || found.kind !== "type") {
      errors.push(`type "${name}" not found in tsx/vendor`);
      continue;
    }
    const { params, end } = typeParams(found.src, found.afterName);
    const body = found.src.slice(end, statementEnd(found.src, end)).replace(/^\s*=\s*/, "");
    aliases.set(name, { params, body: tightenSignature(body) });
  }
  aliases.set("NonFunctionGuard", { params: ["T"], body: "T" });
  aliases.set("NoInfer", { params: ["T"], body: "T" });
  aliases.set("TuplePrefixes", { params: ["T"], body: "T" });
  aliases.set("QueryMeta", { params: [], body: "Record<string, unknown>" });
  aliases.set("MutationMeta", { params: [], body: "Record<string, unknown>" });
  aliases.set("MutationKey", { params: [], body: "ReadonlyArray<unknown>" });
  aliases.set("SkipToken", { params: [], body: "typeof skipToken" });
  return aliases;
}

const TS_ALIASES = tsAliases();

function doubleQuotes(text: string): string {
  return text.replace(/'([^'"\n]*)'/g, '"$1"');
}

function substituteNames(text: string, names: Record<string, string> = {}): string {
  return Object.entries(names).reduce(
    (out, [from, to]) => out.replace(new RegExp(`(?<![\\w$])${escapeRegExp(from)}(?![\\w$])`, "g"), () => to),
    text,
  );
}

function readableType(type: string): string {
  let out = expandAliases(tightenSignature(type), TS_ALIASES);
  for (let match = /(?<![\w$])Query</.exec(out); match; match = /(?<![\w$])Query</.exec(out)) {
    const open = match.index + 5;
    out = out.slice(0, open) + out.slice(scanAngleBlock(out, open) + 1);
  }
  return out;
}

function parseMembers(src: string, open: number): Member[] {
  const members: Member[] = [];
  for (const range of splitTopLevelRanges(src, open + 1, findMatchingBrace(src, open), new Set([";"]))) {
    const start = skipLeadingTrivia(src, range.start, range.end, false);
    const raw = src.slice(start, range.end).trim().replace(/^(?:readonly|get) /, "");
    if (!raw || /^(?:#|\[|(?:constructor|protected|private|static|set)\b)/.test(raw)) continue;
    const match = raw.match(/^([A-Za-z_$][\w$]*)(\?)?\s*([\s\S]*)$/);
    if (!match) continue;
    const method = match[3].startsWith("(") || match[3].startsWith("<");
    members.push({ name: match[1], optional: match[2] === "?", method, type: method ? match[3] : match[3].replace(/^:\s*/, "") });
  }
  return members;
}

function declaredMembers(source: MemberSource, owner: string, pkg: UpstreamPackage): Map<string, Member> {
  const found = new Map<string, Member>();
  for (const name of source.declarations ?? []) {
    const declaration = dtsDeclaration(name, source.package ?? pkg);
    if (!declaration) {
      errors.push(`scripts/api-allowlist.json: ${owner} lists unknown declaration "${name}"`);
      continue;
    }
    const { src, afterName, kind } = declaration;
    let open = bodyOpen(src, afterName);
    if (kind === "type" && (source as TsxItem).last) {
      const end = statementEnd(src, afterName);
      for (let next = open; next < end; next = bodyOpen(src, findMatchingBrace(src, open) + 1)) open = next;
    }
    for (const member of parseMembers(src, open)) if (!found.has(member.name)) found.set(member.name, member);
  }
  return found;
}

function memberTables(source: MemberSource, owner: string, pkg: UpstreamPackage): string[] {
  const declared = declaredMembers(source, owner, pkg);
  const groups = source.groups ?? (source.members ? [{ title: "", members: source.members }] : []);
  const documented = new Set(groups.flatMap((group) => Object.keys(group.members)));
  for (const name of declared.keys()) {
    if (!documented.has(name) && !source.hidden?.includes(name)) errors.push(`scripts/api-allowlist.json: ${owner}.${name} is not documented or hidden`);
  }
  const lines: string[] = [];
  for (const group of groups) {
    const rows: string[][] = [];
    let methods = 0;
    for (const [name, doc] of Object.entries(group.members)) {
      const member = declared.get(name) ?? (source.types?.[name] ? { name, optional: false, method: false, type: source.types[name] } : undefined);
      if (!member) {
        errors.push(`scripts/api-allowlist.json: ${owner}.${name} does not exist`);
        continue;
      }
      if (member.method) methods += 1;
      const type = substituteNames(source.types?.[name] ?? member.type, source.substitute);
      const optional = member.optional && !doc.default?.startsWith("required");
      rows.push([
        `\`${name}${optional ? "?" : ""}\``,
        member.method ? code(doubleQuotes(`${name}${tightenSignature(type)}`)) : code(doubleQuotes(readableType(type))),
        doc.default ?? "",
        doc.summary,
      ]);
    }
    if (group.title) lines.push(`**${group.title}**`, "");
    lines.push(...table(methods === rows.length ? ["Method", "Signature", "Default", "Summary"] : ["Name", "Type", "Default", "Summary"], rows));
  }
  if (source.note) lines.unshift(source.note, "");
  return lines;
}

interface TsxEntry {
  name: string;
  signatures: string[];
  doc: Doc;
  body: string[];
  aliases: string[];
  url: string;
  value: boolean;
}

function tsxAdapterExports(): Array<{ name: string; file: string; typeOnly: boolean }> {
  const out: Array<{ name: string; file: string; typeOnly: boolean }> = [];
  for (const match of readSource("tsx/index.ts").matchAll(/export \{([^}]*)\} from "\.\/(?!vendor)([^"]+)";/g)) {
    for (const raw of match[1].split(",")) {
      const name = raw.trim().replace(/^type\s+/, "");
      if (name) out.push({ name, file: `tsx/${match[2]}.ts`, typeOnly: raw.trim().startsWith("type ") });
    }
  }
  for (const match of readSource("tsx/types.ts").matchAll(/^export (?:type|interface) (\w+)/gm)) {
    out.push({ name: match[1], file: "tsx/types.ts", typeOnly: true });
  }
  return out;
}

function propsTable(src: string, open: number, owner: string): string[] {
  const rows: string[][] = [];
  for (const range of splitTopLevelRanges(src, open + 1, findMatchingBrace(src, open), new Set([";"]))) {
    const start = skipLeadingTrivia(src, range.start, range.end, false);
    const match = src.slice(start, range.end).trim().match(/^(?:readonly )?(\w+\??)\s*(?::\s*)?([\s\S]+)$/);
    if (!match || match[1] === "constructor") continue;
    const { summary } = tsDoc(src, start);
    if (!summary) errors.push(`${owner}.${match[1]} has no doc comment`);
    const { text, value } = splitDefault(summary);
    rows.push([`\`${match[1]}\``, code(doubleQuotes(match[2])), value, text]);
  }
  return table(["Name", "Type", "Default", "Summary"], rows);
}

function tsxAdapterEntry(name: string, file: string, allowlist: ApiAllowlist): TsxEntry | null {
  const src = readSource(file);
  const matches = [...src.matchAll(new RegExp(`^export (function|class|interface|type|const) ${escapeRegExp(name)}(?![\\w$])`, "gm"))];
  if (matches.length === 0) {
    errors.push(`${file}: "${name}" not found`);
    return null;
  }
  const [first] = matches;
  const kind = first[1];
  const start = first.index! + "export ".length;
  const afterName = first.index! + first[0].length;
  const entry: TsxEntry = { name, signatures: [], doc: tsDoc(src, first.index!), body: [], aliases: [], url: "", value: !["interface", "type"].includes(kind) };
  if (!entry.doc.summary) errors.push(`TSX export "${name}" has no doc comment`);
  if (kind === "function") {
    const parsed = matches.map((match) => readFunctionSignature(src, match.index!, match.index! + match[0].length));
    const overloads = parsed.filter((signature) => signature.isOverload);
    entry.signatures = (overloads.length > 0 ? overloads : parsed).map((signature) => signature.signature);
  } else if (kind === "class" || kind === "interface") {
    const open = bodyOpen(src, afterName);
    entry.signatures = [src.slice(start, open)];
    if (kind === "class") {
      const constructor = src.slice(open).match(/^ {2}(constructor\([^)]*\))/m);
      if (constructor) entry.signatures.push(constructor[1].replace("constructor", `new ${name}`));
    }
    entry.body = propsTable(src, open, name);
  } else if (kind === "const") {
    const text = src.slice(start, statementEnd(src, start));
    const open = text.indexOf("{");
    if (open === -1) entry.signatures = [text];
    else {
      const rows: string[][] = [];
      for (const range of splitTopLevelRanges(src, start + open + 1, start + text.lastIndexOf("}"), new Set([","]))) {
        const at = skipLeadingTrivia(src, range.start, range.end, false);
        const match = src.slice(at, range.end).trim().match(/^(\w+): ("[^"]+")$/);
        if (match) rows.push([`\`${match[1]}\``, code(match[2]), tsDoc(src, at).summary]);
      }
      entry.signatures = [text.replace(/\/\*[\s\S]*?\*\//g, "")];
      entry.body = table(["Key", "Value", "When it happens"], rows);
    }
  } else {
    entry.signatures = [src.slice(start, statementEnd(src, start))];
    const { end } = typeParams(src, afterName);
    const bodyStart = end + src.slice(end).match(/^\s*=\s*/)![0].length;
    if (src[bodyStart] === "{" && !/^\{\s*(?:-?readonly )?\[/.test(src.slice(bodyStart))) entry.body = propsTable(src, bodyStart, name);
  }
  const members = allowlist.tsx.adapterTypes[name];
  if (members) entry.body = memberTables(members, name, "queryCore");
  return entry;
}

function tsxUpstreamEntry(item: TsxItem): TsxEntry | null {
  const declaration = dtsDeclaration(item.name, item.package);
  if (!declaration) {
    errors.push(`scripts/api-allowlist.json: "${item.name}" not found in tsx/vendor`);
    return null;
  }
  const { src, kind, start, afterName } = declaration;
  const from = start + src.slice(start).match(/^(?:export )?(?:declare )?/)![0].length;
  let signatures: string[];
  if (item.signature) signatures = [item.signature];
  else if (kind === "class" || kind === "interface" || item.declarations) {
    const whole = src.slice(from, statementEnd(src, from));
    const header = kind !== "type" ? src.slice(from, bodyOpen(src, afterName)) : whole.includes("{") ? src.slice(from, typeParams(src, afterName).end) : whole;
    signatures = [kind === "const" ? whole : header];
    const constructor = kind === "class" && src.slice(afterName).match(/^ {2}(constructor\([^)]*\));/m);
    if (constructor) signatures.push(constructor[1].replace("constructor", `new ${item.name}`));
  } else signatures = [src.slice(from, statementEnd(src, from))];
  return {
    name: item.name,
    signatures: signatures.map(doubleQuotes),
    doc: { ...emptyDoc(), summary: item.summary },
    body: item.declarations ? memberTables(item, item.name, item.package) : [],
    aliases: [],
    url: item.url,
    value: ["class", "function", "const"].includes(kind),
  };
}

function renderTsxEntry(entry: TsxEntry): string[] {
  const { doc } = entry;
  const lines = [`### \`${entry.name}\``, "", doc.summary, ""];
  for (const detail of doc.details) lines.push(detail, "");
  for (const alias of entry.aliases) lines.push(`\`${alias}\` is the same function under the name the guides use: ${code(`const ${alias} = ${entry.name}`)}.`, "");
  const signatures = entry.signatures.map(code);
  if (signatures.length === 1) lines.push(`**Signature:** ${signatures[0]}`, "");
  else lines.push("**Signatures:**", "", ...signatures.map((signature) => `- ${signature}`), "");
  if (doc.throws.length === 1) lines.push(`**Throws:** ${doc.throws[0]}`, "");
  else if (doc.throws.length > 1) lines.push("**Throws:**", "", ...doc.throws.map((text) => `- ${text}`), "");
  if (entry.name in TSX_EXAMPLE_FOR) lines.push(...exampleLines(TSX_EXAMPLES, TSX_EXAMPLE_FOR[entry.name]));
  lines.push(...entry.body);
  if (entry.url) lines.push(`Full details: [TanStack docs](${entry.url}).`, "");
  return lines;
}

function renderTsxApi(allowlist: ApiAllowlist): string {
  const entries = new Map<string, TsxEntry>();
  for (const { name, file } of tsxAdapterExports()) {
    const alias = readSource(file).match(new RegExp(`^export const ${escapeRegExp(name)} = (\\w+);`, "m"));
    if (alias) entries.get(alias[1])!.aliases.push(name);
    else {
      const entry = tsxAdapterEntry(name, file, allowlist);
      if (entry) entries.set(name, entry);
    }
  }
  const upstream = new Set([
    ...parseDtsExports("tsx/vendor/query-core/index.d.ts"),
    ...parseDtsExports("tsx/vendor/query-persist-client-core/index.d.ts"),
    ...[...readSource("tsx/index.ts").matchAll(/export \{([^}]*)\} from "\.\/vendor[^"]*";/g)].flatMap((match) =>
      match[1].split(",").map((raw) => raw.trim().replace(/^type\s+/, "")),
    ),
  ]);
  for (const item of allowlist.tsx.items) {
    if (!upstream.has(item.name)) errors.push(`scripts/api-allowlist.json: "${item.name}" is not exported by tsx/index.ts`);
    const entry = tsxUpstreamEntry(item);
    if (entry) entries.set(item.name, entry);
  }
  checkSections("TSX", TSX_SECTIONS, [...entries.keys()]);

  const version = JSON.parse(readSource("tsx/vendor/versions.json"))["@tanstack/query-core"] as string;
  const lines = [
    "---",
    "title: TSX API",
    "summary: Every hook, component, function, and type that TSX apps use from nsh-query.",
    "kind: api",
    "---",
    "",
    "Import every item on this page from `nsh-query`. For Rust, see the [Rust API](/query/latest/docs/api/rust/).",
    "",
    "The examples leave out imports. In them, `fetchTodos`, `fetchTodo`, `fetchPage`, and `saveTodo` are your own async functions. `Todo` is your own type with the fields `id` and `title`. `TodoPage` is your own type with the fields `items` and `next`.",
    "",
    "A hook is *mounted* while the component that called it is on screen.",
    "",
    "The guides use the names `createQuery`, `createQueries`, `createInfiniteQuery`, and `createMutation`. They are the same functions as the `use` names here.",
    "",
    "Every hook takes options, or a function that returns options. Use a function when an option reads a signal or a prop, so the hook follows its changes. Signatures call such a function `Accessor`. That type comes from `nsh`.",
    "",
    "A `?` after a name means you can leave it out. In option tables, `Query` is the cached query, and `TError` and `DefaultError` are `Error` unless you change them.",
    "",
    ...indexTable(TSX_SECTIONS),
  ];
  for (const section of TSX_SECTIONS) {
    lines.push(`## ${section.title}`, "");
    if (section.intro) lines.push(section.intro, "");
    const present = section.names.flatMap((name) => entries.get(name) ?? []);
    const small = present.filter((entry) => !entry.value && entry.body.length === 0);
    for (const entry of present) if (!small.includes(entry)) lines.push(...renderTsxEntry(entry));
    if (small.length > 0) {
      lines.push(
        "Other types in this section:",
        "",
        ...table(
          ["Type", "Signature", "Summary"],
          small.map((entry) => [
            `\`${entry.name}\``,
            entry.signatures.map(code).join("<br>"),
            entry.doc.summary + (entry.url ? ` [Read more](${entry.url}).` : ""),
          ]),
        ),
      );
    }
  }
  lines.push(
    "## More from TanStack",
    "",
    `nsh-query includes TanStack Query ${version} and exports everything from it. This page covers the parts that most apps use. For the rest, read the TanStack pages.`,
    "",
    ...table(["Topic", "TanStack page"], allowlist.tsx.more.map((item) => [item.topic, `[${item.url.split("/").pop()}](${item.url})`])),
  );
  return `${lines.join("\n").trimEnd()}\n`;
}

const allowlist = loadAllowlist();
const rustMd = renderRustApi(allowlist);
const tsxMd = renderTsxApi(allowlist);

if (errors.length > 0) {
  console.error(`API reference problems (${errors.length}):`);
  for (const error of errors) console.error(`  - ${error}`);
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
