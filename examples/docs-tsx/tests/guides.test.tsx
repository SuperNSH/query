import { expect, open, test } from "nsh/test";
import type { App, OpenOptions } from "nsh/test";

const API = "https://api.example.com";

function start(sample: string, options: Pick<OpenOptions, "network" | "storage"> = {}): Promise<App> {
  return open(`../src/guide_${sample}.tsx`, { height: 3000, ...options, clock: {} });
}

const count = (app: App, method: string) => app.requests().filter((req) => req.method === method).length;

test("dependent queries wait for the user id, then load two details", async () => {
  const app = await start("dependent_parallel", {
    network: {
      [`GET ${API}/users/1`]: { body: { id: "1", name: "Ada" } },
      [`GET ${API}/users/1/summary`]: { body: { label: "Summary ready" } },
      [`GET ${API}/users/1/settings`]: { body: { label: "Settings ready" } },
    },
  });
  await app.waitFor("text:No user");
  expect(app.requests().length).toBe(0);
  await app.press("text:Load user");
  await app.waitFor("text:Summary ready");
  await app.waitFor("text:Settings ready");
});

test("diagnostics lists the cached query", async () => {
  const app = await start("diagnostics");
  await app.waitFor("text:Hello");
  await app.waitFor("text:1 queries, 0 mutations");
  await app.waitFor("text:Fetching: 0, Mutating: 0");
  expect(app.texts().some((line) => line.includes("greeting") && line.includes("success/idle (obs=1)"))).toBe(true);
});

test("the error boundary retries twice, then shows the profile", async () => {
  let calls = 0;
  const app = await start("error_boundary", {
    network: {
      [`GET ${API}/profile`]: () => (++calls < 3 ? { status: 500 } : { body: { name: "Ada" } }),
    },
  });
  await app.waitFor("text:Failed: HTTP 500");
  await app.press("text:Try again");
  await app.waitUntil(() => app.requests().length === 2);
  await app.waitFor("text:Failed: HTTP 500");
  await app.press("text:Try again");
  await app.waitFor("text:Ada");
  expect(app.requests().length).toBe(3);
});

test("the infinite guide loads the next page", async () => {
  const app = await start("infinite", {
    network: {
      [`GET ${API}/feed?page=1`]: { body: { items: ["One"], nextCursor: 2 } },
      [`GET ${API}/feed?page=2`]: { body: { items: ["Two"], nextCursor: null } },
    },
  });
  await app.waitFor("text:One");
  await app.press("text:Load more");
  await app.waitFor("text:Two");
  await app.waitFor("text:End");
});

test("initial data shows without a request", async () => {
  const app = await start("initial_data");
  await app.waitFor("text:Draft title");
  await app.waitFor("text:Fresh");
  expect(app.requests().length).toBe(0);
});

test("adding a todo writes it to the list and refetches", async () => {
  let todos: { id: string; title: string }[] = [{ id: "1", title: "Existing" }];
  const app = await start("invalidation", {
    network: {
      [`GET ${API}/todos`]: () => ({ body: todos }),
      [`POST ${API}/todos`]: () => {
        const created = { id: "2", title: "Write docs" };
        todos = [created, ...todos];
        return { body: created };
      },
    },
  });
  await app.waitFor("text:Existing");
  await app.press("text:Add");
  await app.waitFor("text:Write docs");
  await app.waitUntil(() => count(app, "GET") === 2);
});

test("the mutation guide renames and resets", async () => {
  const app = await start("mutations", {
    network: { [`PATCH ${API}/users/1`]: { body: { name: "Ada" } } },
  });
  await app.press("text:Rename");
  await app.waitFor("text:Ada");
  await app.press("text:Reset");
  expect(app.shows("text:Ada")).toBe(false);
});

test("the mutation guide shows the server error", async () => {
  const app = await start("mutations", { network: { [`PATCH ${API}/users/1`]: { status: 500 } } });
  await app.press("text:Rename");
  await app.waitFor("text:HTTP 500");
});

test("the offline guide follows the device network and sends the paused note", async () => {
  const app = await start("offline", {
    network: {
      [`GET ${API}/notes`]: { body: ["First"] },
      [`POST ${API}/notes`]: { body: {} },
    },
  });
  await app.waitFor("text:1 notes");
  await app.setNetworkState({ kind: "none" });
  await app.waitFor("text:Offline");
  await app.press("text:Add note");
  await app.waitFor("text:Will be sent when back online");
  expect(count(app, "POST")).toBe(0);
  await app.setNetworkState({ kind: "wifi" });
  await app.waitUntil(() => count(app, "POST") === 1);
  await app.waitFor("text:Online");
});

test("an optimistic toggle rolls back when the server refuses", async () => {
  let loads = 0;
  const app = await start("optimistic", {
    network: {
      [`GET ${API}/todos`]: () =>
        ++loads === 1 ? { body: [{ id: "1", title: "First", done: false }] } : { status: 500 },
      [`PATCH ${API}/todos/1`]: { status: 500, delay: 500 },
    },
  });
  await app.waitFor("text:Open");
  await app.press("text:Open");
  await app.waitFor("text:Done");
  await app.clock!.runFor(600);
  await app.waitFor("text:Open");
});

test("persisted data is shown after a restart without a request", async () => {
  const first = await start("persistence", { network: { [`GET ${API}/todos`]: { body: ["Cached todo"] } } });
  await first.waitFor("text:Cached todo");
  await first.waitUntil(() => (first.storage()["app-query-cache"] ?? "").includes("Cached todo"));
  const stored = first.storage();
  first.dispose();

  const restarted = await start("persistence", { storage: stored });
  await restarted.waitFor("text:Cached todo");
  expect(restarted.requests().length).toBe(0);
});

test("the previous article stays visible while the next one loads", async () => {
  const app = await start("placeholder_initial", {
    network: {
      [`GET ${API}/articles/1`]: { body: { id: "1", title: "First article" } },
      [`GET ${API}/articles/2`]: { body: { id: "2", title: "Second article" }, delay: 1_000 },
    },
  });
  await app.waitFor("text:First article");
  await app.waitFor("text:Current");
  await app.press("text:Next article");
  await app.waitFor("text:Previous page");
  expect(app.shows("text:First article")).toBe(true);
  await app.clock!.runFor(1_100);
  await app.waitFor("text:Second article");
  await app.waitFor("text:Current");
});

test("prefetching shares one request with the query and fetches comments on press", async () => {
  const app = await start("prefetch", {
    network: {
      [`GET ${API}/articles/1`]: { body: { id: "1", title: "Prefetched" } },
      [`GET ${API}/articles/1/comments`]: { body: [] },
    },
  });
  await app.waitFor("text:Prefetched");
  expect(app.requests().length).toBe(1);
  await app.press("text:Prefetched");
  await app.waitUntil(() => app.requests().some((req) => req.url === `${API}/articles/1/comments`));
});

test("a successful mutation invalidates the list", async () => {
  let todos = ["Existing"];
  const app = await start("queries_and_mutations", {
    network: {
      [`GET ${API}/todos`]: () => ({ body: todos }),
      [`POST ${API}/todos`]: () => {
        todos = [...todos, "Ship docs"];
        return { body: {} };
      },
    },
  });
  await app.waitFor("text:Existing");
  await app.press("text:Add todo");
  await app.waitFor("text:Ship docs");
});

test("a query function reports the HTTP status after its retries", async () => {
  const app = await start("query_fn", { network: { [`GET ${API}/users/1`]: { status: 404 } } });
  await app.clock!.runFor(8_000);
  await app.waitFor("text:HTTP 404");
});

test("cancel stops the request and ignores its answer", async () => {
  const app = await start("query_fn", {
    network: { [`GET ${API}/users/1`]: { body: { id: "1", name: "Ada" }, delay: 5_000 } },
  });
  await app.press("text:Cancel");
  await app.clock!.runFor(6_000);
  expect(app.shows("text:Ada")).toBe(false);
});

test("invalidating by key prefix refetches the list", async () => {
  let todos = ["a", "b"];
  const app = await start("query_keys", {
    network: { [`GET ${API}/todos?filter=open`]: () => ({ body: todos }) },
  });
  await app.waitFor("text:2 open");
  todos = ["a", "b", "c"];
  await app.press("text:2 open");
  await app.waitFor("text:3 open");
});

test("a 404 is not retried", async () => {
  const app = await start("retries", { network: { [`GET ${API}/users/1`]: { status: 404 } } });
  await app.waitFor("text:HTTP 404");
  await app.clock!.runFor(8_000);
  expect(app.requests().length).toBe(1);
});

test("a 500 is retried three times", async () => {
  const app = await start("retries", { network: { [`GET ${API}/users/1`]: { status: 500 } } });
  await app.waitFor("text:Attempt 2");
  await app.clock!.runFor(8_000);
  await app.waitFor("text:HTTP 500");
  expect(app.requests().length).toBe(4);
});

test("select shows only the name", async () => {
  const app = await start("select_fine", {
    network: { [`GET ${API}/users/1`]: { body: { id: "1", name: "Grace", bio: "Hidden bio" } } },
  });
  await app.waitFor("text:Grace");
  await app.waitFor("text:Idle");
  expect(app.shows("text:Hidden bio")).toBe(false);
});

test("the interval refetches in the foreground and stops in the background", async () => {
  let activeUsers = 0;
  const app = await start("stale_refetch", {
    network: { [`GET ${API}/metrics`]: () => ({ body: { activeUsers: ++activeUsers } }) },
  });
  await app.waitFor("text:1 active");
  await app.clock!.runFor(15_000);
  await app.waitFor("text:2 active");
  await app.setLifecycle("background");
  await app.clock!.runFor(60_000);
  expect(app.requests().length).toBe(2);
});

test("the status screen shows empty, offline and reconnect states", async () => {
  const app = await start("status", { network: { [`GET ${API}/items`]: { body: [] } } });
  await app.waitFor("text:No items yet.");
  await app.setNetworkState({ kind: "none" });
  await app.press("text:Refresh");
  expect(app.requests().length).toBe(1);
  await app.setNetworkState({ kind: "wifi" });
  await app.waitUntil(() => app.requests().length === 2);
});

test("the status screen shows the error after one retry", async () => {
  const app = await start("status", { network: { [`GET ${API}/items`]: { status: 503 } } });
  await app.clock!.runFor(2_000);
  await app.waitFor("text:Error: HTTP 503");
  expect(app.requests().length).toBe(2);
});
