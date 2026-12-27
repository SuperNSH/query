import { expect, open, test } from "nsh/test";
import type { App, OpenOptions, StubRequest } from "nsh/test";

const API = "https://api.example.com";

function start(sample: string, options: Pick<OpenOptions, "network" | "storage"> = {}): Promise<App> {
  return open(`../src/${sample}.tsx`, { height: 3000, ...options, clock: {} });
}

const count = (app: App, method: string) => app.requests().filter((req) => req.method === method).length;

test("hero renders its todo count", async () => {
  const app = await start("hero");
  await app.waitFor("text:1 todos");
});

test("quick start shows data without a server", async () => {
  const app = await start("quick_start");
  await app.waitFor("text:Ship docs");
  expect(app.texts()).toContain("Verify samples");
  expect(app.requests().length).toBe(0);
});

test("quick start with fetch loads from the API", async () => {
  const app = await start("quick_start_fetch", {
    network: { [`GET ${API}/todos`]: { body: ["From the server"] } },
  });
  await app.waitFor("text:From the server");
});

test("quick start with fetch shows the error after its retries", async () => {
  const app = await start("quick_start_fetch", { network: { [`GET ${API}/todos`]: { status: 500 } } });
  await app.clock!.runFor(8_000);
  await app.waitFor("text:HTTP 500");
  expect(app.requests().length).toBe(4);
});

test("the TanStack Query comparison screen updates after loading", async () => {
  const app = await start("from_tanstack");
  await app.waitFor("text:Loading...");
  await app.waitFor("text:Fetching");
  await app.clock!.runFor(500);
  await app.waitFor("text:Ada");
  await app.waitFor("text:Idle");
  await app.waitFor("text:Ready");
});

test("todo app creates, renames and toggles", async () => {
  let todos = [{ id: "1", title: "Read the docs", done: false }];
  const app = await start("todo_app", {
    network: {
      [`GET ${API}/todos`]: () => ({ body: todos }),
      [`POST ${API}/todos`]: () => {
        const created = { id: "2", title: "Write docs", done: false };
        todos = [created, ...todos];
        return { body: created };
      },
      [`PATCH ${API}/todos/1`]: (request: StubRequest) => {
        const patch = JSON.parse(request.body ?? "{}") as { title?: string; done?: boolean };
        todos = todos.map((item) => (item.id === "1" ? { ...item, ...patch } : item));
        return { body: {} };
      },
    },
  });
  await app.waitFor("text:Read the docs");
  await app.type("label:New todo", "Write docs");
  await app.press("id:add-todo");
  await app.waitFor("text:2 todos");
  await app.press("id:toggle-1");
  await app.waitFor("text:[x]");
  await app.press("id:edit-1");
  await app.clear("id:edit-input-1");
  await app.type("id:edit-input-1", "Renamed");
  await app.press("id:save-1");
  await app.waitFor("text:Renamed");
  expect(todos.find((item) => item.id === "1")?.title).toBe("Renamed");
});

test("todo app removes a row at once and puts it back when the server refuses", async () => {
  const app = await start("todo_app", {
    network: {
      [`GET ${API}/todos`]: { body: [{ id: "1", title: "Keep me", done: false }] },
      [`DELETE ${API}/todos/1`]: { status: 500, delay: 500 },
    },
  });
  await app.waitFor("text:1 todos");
  await app.press("id:delete-1");
  await app.waitFor("text:No todos yet.");
  await app.clock!.runFor(600);
  await app.waitFor("text:Keep me");
});

test("todo app keeps a row's edit while other rows change", async () => {
  let todos = [
    { id: "1", title: "First", done: false },
    { id: "2", title: "Second", done: false },
  ];
  const app = await start("todo_app", {
    network: {
      [`GET ${API}/todos`]: () => ({ body: todos }),
      [`PATCH ${API}/todos/1`]: () => {
        todos = todos.map((item) => (item.id === "1" ? { ...item, done: !item.done } : item));
        return { body: {} };
      },
      [`DELETE ${API}/todos/1`]: () => {
        todos = todos.filter((item) => item.id !== "1");
        return { body: {} };
      },
    },
  });
  await app.waitFor("text:Second");
  await app.press("id:edit-2");
  await app.type("id:edit-input-2", " draft");
  await app.press("id:toggle-1");
  await app.waitFor("text:[x]");
  expect(app.value("id:edit-input-2")).toBe("Second draft");
  await app.press("id:delete-1");
  await app.waitFor("text:1 todos");
  expect(app.value("id:edit-input-2")).toBe("Second draft");
});

test("infinite feed loads pages, and Refresh brings the newest posts after maxPages dropped them", async () => {
  let version = 1;
  const app = await start("infinite_feed", {
    network: {
      [`GET ${API}/feed*`]: (request: StubRequest) => {
        const page = Number(request.url.split("cursor=")[1] ?? "1");
        const title = page === 1 ? `Newest ${version}` : `Post ${page}`;
        return { body: { items: [{ id: String(page), title }], nextCursor: page < 6 ? String(page + 1) : null } };
      },
    },
  });
  await app.waitFor("text:Newest 1");
  for (let page = 2; page <= 6; page++) {
    await app.press("id:load-more");
    await app.waitFor(`text:Post ${page}`);
  }
  await app.waitFor("text:End of feed");
  expect(app.shows("text:Newest 1")).toBe(false);
  version = 2;
  await app.press("id:refresh-feed");
  await app.waitFor("text:Newest 2");
});

test("infinite feed keeps loaded posts when the next page fails", async () => {
  const app = await start("infinite_feed", {
    network: {
      [`GET ${API}/feed`]: { body: { items: [{ id: "1", title: "Post 1" }], nextCursor: "2" } },
      [`GET ${API}/feed?cursor=2`]: { status: 500 },
    },
  });
  await app.waitFor("text:Post 1");
  await app.press("id:load-more");
  await app.clock!.runFor(8_000);
  await app.waitFor("text:Next page failed: HTTP 500");
  expect(app.shows("text:Post 1")).toBe(true);
});

test("debounced search sends one request for the settled term", async () => {
  const app = await start("debounced_search", {
    network: { [`GET ${API}/search?q=nsh`]: { body: [{ id: "1", title: "Result for nsh" }] } },
  });
  await app.waitFor("text:Type to search");
  await app.type("label:Search", "ns");
  await app.clock!.runFor(100);
  await app.type("label:Search", "h");
  expect(app.requests().length).toBe(0);
  await app.clock!.runFor(300);
  await app.waitFor("text:Result for nsh");
  expect(app.requests().length).toBe(1);
});

test("debounced search keeps previous results and ignores a late answer for an old term", async () => {
  const app = await start("debounced_search", {
    network: {
      [`GET ${API}/search?q=a`]: { body: [{ id: "1", title: "Result A" }] },
      [`GET ${API}/search?q=ab`]: { body: [{ id: "2", title: "Result AB" }], delay: 2_000 },
      [`GET ${API}/search?q=abc`]: { body: [{ id: "3", title: "Result ABC" }] },
    },
  });
  await app.type("label:Search", "a");
  await app.clock!.runFor(300);
  await app.waitFor("text:Result A");
  await app.type("label:Search", "b");
  await app.clock!.runFor(300);
  await app.waitFor("text:Updating results...");
  expect(app.shows("text:Result A")).toBe(true);
  await app.type("label:Search", "c");
  await app.clock!.runFor(300);
  await app.waitFor("text:Result ABC");
  await app.clock!.runFor(3_000);
  expect(app.shows("text:Result ABC")).toBe(true);
  expect(app.shows("text:Result AB")).toBe(false);
});

test("offline notes queued offline are sent after a restart", async () => {
  let notes: { id: string; body: string }[] = [];
  const network = {
    [`GET ${API}/notes`]: () => ({ body: notes }),
    [`POST ${API}/notes`]: (request: StubRequest) => {
      const payload = JSON.parse(request.body ?? "{}") as { body: string };
      const created = { id: `server-${notes.length + 1}`, body: payload.body };
      notes = [created, ...notes];
      return { body: created };
    },
  };

  const first = await start("offline_notes", { network });
  await first.waitFor("text:Ready");
  await first.press("id:toggle-online");
  await first.type("id:note-input", "Saved offline");
  await first.press("id:save-note");
  await first.waitFor("text:Queued offline");
  await first.waitUntil(() => {
    const raw = first.storage()["notes-cache"];
    if (!raw) return false;
    const parsed = JSON.parse(raw) as { clientState?: { mutations?: unknown[] } };
    return (parsed.clientState?.mutations?.length ?? 0) > 0;
  });
  expect(count(first, "POST")).toBe(0);
  const stored = first.storage();
  first.dispose();

  const restarted = await start("offline_notes", { storage: stored, network });
  await restarted.waitUntil(() => count(restarted, "POST") === 1);
  await restarted.waitUntil(() => count(restarted, "GET") >= 2);
  await restarted.waitFor("text:Saved offline");
});

test("auth refresh retries once after 401 and signs out", async () => {
  const sent: (string | undefined)[] = [];
  const app = await start("auth_refresh", {
    network: {
      [`GET ${API}/me`]: (request: StubRequest) => {
        sent.push(request.headers["authorization"]);
        return request.headers["authorization"] === "Bearer fresh-token" ? { body: { name: "Ada" } } : { status: 401 };
      },
      [`POST ${API}/auth/refresh`]: { body: { accessToken: "fresh-token" } },
    },
  });
  await app.waitFor("text:Ada");
  expect(sent).toEqual(["Bearer expired-token", "Bearer fresh-token"]);
  await app.press("id:sign-out");
  await app.waitFor("text:Signed out");
  expect(app.shows("text:Ada")).toBe(false);
});

test("a refresh still running during sign-out does not bring the token back", async () => {
  const sent: (string | undefined)[] = [];
  const app = await start("auth_refresh", {
    network: {
      [`GET ${API}/me`]: (request: StubRequest) => {
        sent.push(request.headers["authorization"]);
        return { status: 401 };
      },
      [`POST ${API}/auth/refresh`]: { body: { accessToken: "fresh-token" }, delay: 1_000 },
    },
  });
  await app.waitUntil(() => count(app, "POST") === 1);
  await app.press("id:sign-out");
  await app.clock!.runFor(2_000);
  const before = sent.length;
  await app.press("id:sign-in");
  await app.waitUntil(() => sent.length > before);
  expect(sent[before]).toBeUndefined();
});
