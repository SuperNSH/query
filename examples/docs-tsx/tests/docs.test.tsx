import { expect, open, test } from "nsh/test";

const API = "https://api.example.com";

test("quick start loads todos", async () => {
  const app = await open("../App.tsx", {
    clock: {},
    network: {
      [`GET ${API}/todos`]: { body: ["Ship docs", "Verify samples"] },
    },
  });
  await app.press("id:open-quick-start-fetch");
  await app.waitFor("text:Ship docs");
  expect(app.texts()).toContain("Verify samples");
});

test("todo app deletes optimistically", async () => {
  let todos = [{ id: "1", title: "First", done: false }];
  const app = await open("../App.tsx", {
    clock: {},
    network: {
      [`GET ${API}/todos`]: () => ({ body: todos }),
      [`POST ${API}/todos`]: () => {
        todos = [{ id: "2", title: "Second", done: false }, ...todos];
        return { body: todos[0] };
      },
      [`DELETE ${API}/todos/1`]: () => {
        todos = todos.filter((item) => item.id !== "1");
        return { body: {} };
      },
    },
  });
  await app.press("id:open-todo-app");
  await app.waitFor("text:First");
  await app.press("id:delete-1");
  await app.waitFor("text:No todos yet.");
});

test("todo app preserves edit state when another row is toggled or deleted", async () => {
  let todos = [
    { id: "1", title: "First", done: false },
    { id: "2", title: "Second", done: false },
  ];
  const app = await open("../App.tsx", {
    clock: {},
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
  await app.press("id:open-todo-app");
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

test("offline notes persist queued mutation across restart", async () => {
  let notes: { id: string; body: string }[] = [];
  const network = {
    [`GET ${API}/notes`]: () => ({ body: notes }),
    [`POST ${API}/notes`]: (request: { body?: string | null }) => {
      const payload = JSON.parse(request.body ?? "{}") as { body: string };
      const created = { id: `server-${notes.length + 1}`, body: payload.body };
      notes = [created, ...notes];
      return { body: created };
    },
  };

  const first = await open("../App.tsx", { clock: {}, network });
  await first.press("id:open-offline-notes");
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
  const stored = first.storage();
  first.dispose();

  const restarted = await open("../App.tsx", { clock: {}, storage: stored, network });
  await restarted.press("id:open-offline-notes");
  await restarted.waitUntil(() => {
    const reqs = restarted.requests();
    const postIndex = reqs.findIndex((req) => req.method === "POST" && req.url === `${API}/notes`);
    return (
      postIndex !== -1 &&
      reqs.slice(postIndex + 1).some((req) => req.method === "GET" && req.url === `${API}/notes`)
    );
  });
  await restarted.waitFor("text:Saved offline");
  expect(
    restarted.requests().some((req) => req.method === "POST" && req.url === `${API}/notes`),
  ).toBe(true);
});

test("infinite feed loads additional pages and refreshes", async () => {
  let feedCalls = 0;
  const app = await open("../App.tsx", {
    clock: {},
    network: {
      [`GET ${API}/feed`]: () => {
        feedCalls += 1;
        return {
          body: {
            items: [{ id: "1", title: feedCalls > 1 ? "Post 1 (refreshed)" : "Post 1" }],
            nextCursor: "2",
          },
        };
      },
      [`GET ${API}/feed?cursor=2`]: {
        body: { items: [{ id: "2", title: "Post 2" }], nextCursor: null },
      },
    },
  });
  await app.press("id:open-infinite-feed");
  await app.waitFor("text:Post 1");
  await app.press("id:load-more");
  await app.waitFor("text:Post 2");
  await app.waitFor("text:End of feed");
  await app.press("id:refresh-feed");
  await app.waitFor("text:Post 1 (refreshed)");
  expect(feedCalls).toBe(2);
});

test("debounced search waits for debounce window", async () => {
  const app = await open("../App.tsx", {
    clock: {},
    network: {
      [`GET ${API}/search?q=nsh`]: { body: [{ id: "1", title: "Result for nsh" }] },
    },
  });
  await app.press("id:open-debounced-search");
  await app.waitFor("text:Type to search");
  await app.type("label:Search", "nsh");
  expect(app.requests().length).toBe(0);
  await app.clock!.runFor(260);
  await app.waitFor("text:Result for nsh");
});

test("auth refresh retries once after 401 and signs out cleanly", async () => {
  let refreshed = false;
  const app = await open("../App.tsx", {
    clock: {},
    network: {
      [`GET ${API}/me`]: () => (refreshed ? { body: { name: "Ada" } } : { status: 401, body: {} }),
      [`POST ${API}/auth/refresh`]: () => {
        refreshed = true;
        return { body: { accessToken: "fresh-token" } };
      },
    },
  });
  await app.press("id:open-auth-refresh");
  await app.waitFor("text:Ada");
  await app.press("id:sign-out");
  await app.waitFor("text:Signed out");
});
