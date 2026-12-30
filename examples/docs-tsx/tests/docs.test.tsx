import { expect, open, test } from "nsh/test";

const API = "https://api.example.com";

test("the quick start entry shows its todos", async () => {
  const app = await open("../quick_start_app.tsx", { clock: {}, network: {} });
  await app.waitFor("text:Ship docs");
  expect(app.texts()).toContain("Verify samples");
});

test("the quick start list loads from a server", async () => {
  const app = await open("../App.tsx", {
    clock: {},
    network: { [`GET ${API}/todos`]: { body: ["Buy milk", "Walk dog"] } },
  });
  await app.press("id:open-todos-fetch");
  await app.waitFor("text:Buy milk");
  expect(app.texts()).toContain("Walk dog");
});

test("the todo app adds, toggles, renames and deletes", async () => {
  const app = await open("../App.tsx", { clock: {}, network: {} });
  await app.press("id:open-todo-app");
  await app.waitFor("text:Read the docs");
  await app.type("id:new-todo", "Write examples");
  await app.press("text:Add");
  await app.waitFor("text:Todos: 2");
  await app.waitFor("id:toggle-2");
  await app.press("id:toggle-1");
  await app.waitFor("text:[x]");
  await app.press("text:Read the docs");
  await app.waitFor("id:title-1");
  await app.clear("id:title-1");
  await app.type("id:title-1", "Read the guide");
  await app.press("text:Save");
  await app.waitFor("text:Read the guide");
  await app.press("id:delete-1");
  await app.waitFor("text:Todos: 1");
  expect(app.texts()).not.toContain("Read the guide");
  expect(app.texts()).toContain("Write examples");
});

test("the todo app puts back an open todo it cannot delete", async () => {
  const app = await open("../App.tsx", { clock: {}, network: {} });
  await app.press("id:open-todo-app");
  await app.waitFor("text:Todos: 1");
  await app.press("id:delete-1");
  await app.waitFor("text:Finish Read the docs before you delete it");
  await app.waitFor("text:Todos: 1");
  expect(app.texts()).toContain("Read the docs");
});

test("a note added offline is sent when the network is back", async () => {
  const app = await open("../App.tsx", {
    clock: {},
    network: {
      [`GET ${API}/notes`]: { body: ["First note"] },
      [`POST ${API}/notes`]: { body: {} },
    },
  });
  await app.press("id:open-offline");
  await app.waitFor("text:1 notes");
  await app.setNetworkState({ kind: "none" });
  await app.press("text:Add note");
  await app.waitFor("text:Waiting for the network...");
  expect(app.requests().filter((request) => request.method === "POST").length).toBe(0);
  await app.setNetworkState({ kind: "wifi" });
  await app.waitFor("text:Saved");
  expect(app.requests().filter((request) => request.method === "POST").length).toBe(1);
});

test("a note added offline is sent after a restart", async () => {
  const network = {
    [`GET ${API}/notes`]: { body: ["First note"] },
    [`POST ${API}/notes`]: { body: {} },
  };
  const first = await open("../App.tsx", { clock: {}, network });
  await first.press("id:open-offline");
  await first.waitFor("text:1 notes");
  await first.setNetworkState({ kind: "none" });
  await first.press("text:Add note");
  await first.waitFor("text:Waiting for the network...");
  await first.clock!.runFor(2000);
  const saved = first.storage();
  expect(saved["app-query-cache"]).toContain("add-note");

  const second = await open("../App.tsx", { clock: {}, network, storage: saved });
  await second.press("id:open-offline");
  await second.waitUntil(() => second.requests().some((request) => request.method === "POST"));
});

test("old initial data shows at once and then loads", async () => {
  const app = await open("../App.tsx", {
    clock: {},
    network: { [`GET ${API}/articles/1`]: { body: { id: "1", title: "Caching guide" }, delay: 1000 } },
  });
  await app.press("id:open-initial-data");
  await app.waitFor("text:From the list");
  expect(app.texts()).toContain("Stale");
  await app.clock!.runFor(1000);
  await app.waitFor("text:Caching guide");
  expect(app.texts()).toContain("Fresh");
});

test("the todo app rolls back a rejected todo", async () => {
  const app = await open("../App.tsx", { clock: {}, network: {} });
  await app.press("id:open-todo-app");
  await app.waitFor("text:Todos: 1");
  await app.type("id:new-todo", "Read the docs");
  await app.press("text:Add");
  await app.waitFor("text:Read the docs is already on the list");
  await app.waitFor("text:Todos: 1");
});

test("the todo app keeps an open edit while another row changes", async () => {
  const app = await open("../App.tsx", { clock: {}, network: {} });
  await app.press("id:open-todo-app");
  await app.waitFor("text:Read the docs");
  await app.type("id:new-todo", "Write examples");
  await app.press("text:Add");
  await app.waitFor("id:toggle-2");
  await app.press("text:Write examples");
  await app.type("id:title-2", " soon");
  await app.press("id:toggle-1");
  await app.waitFor("text:[x]");
  expect(app.value("id:title-2")).toBe("Write examples soon");
  await app.press("id:delete-1");
  await app.waitFor("text:Todos: 1");
  expect(app.value("id:title-2")).toBe("Write examples soon");
});

test("an optimistic toggle flips and reloads the list", async () => {
  let done = false;
  const app = await open("../App.tsx", {
    clock: {},
    network: {
      [`GET ${API}/todos`]: () => ({ body: [{ id: "1", title: "First", done }] }),
      [`POST ${API}/todos/1/toggle`]: () => {
        done = !done;
        return { body: {} };
      },
    },
  });
  await app.press("id:open-toggle-todo");
  await app.waitFor("text:Open");
  await app.press("text:Open");
  await app.waitFor("text:Done");
  await app.waitUntil(() => app.requests().length === 3);
  expect(app.texts()).toContain("Done");
});

test("a failed optimistic toggle goes back to the saved list", async () => {
  const app = await open("../App.tsx", {
    clock: {},
    network: {
      [`GET ${API}/todos`]: { body: [{ id: "1", title: "First", done: false }] },
      [`POST ${API}/todos/1/toggle`]: { status: 500, body: {}, delay: 1000 },
    },
  });
  await app.press("id:open-toggle-todo");
  await app.waitFor("text:Open");
  await app.press("text:Open");
  await app.waitFor("text:Done");
  await app.clock!.runFor(2000);
  await app.waitFor("text:Open");
});

test("a feed retries a failed page, reloads and starts over", async () => {
  let broken = true;
  const app = await open("../App.tsx", {
    clock: {},
    network: {
      [`GET ${API}/feed?page=1`]: { body: { items: ["Item 1"], nextCursor: 2 } },
      [`GET ${API}/feed?page=2`]: () =>
        broken ? { status: 500, body: {} } : { body: { items: ["Item 2"], nextCursor: null } },
    },
  });
  await app.press("id:open-feed");
  await app.waitFor("text:Load more");
  await app.press("text:Load more");
  await app.clock!.runFor(10_000);
  await app.waitFor("text:Page failed. Try again");
  expect(app.texts()).toContain("Item 1");

  broken = false;
  await app.press("text:Page failed. Try again");
  await app.waitFor("text:Item 2");

  const before = app.requests().length;
  await app.press("text:Reload");
  await app.waitUntil(() => app.requests().length === before + 2);
  await app.waitFor("text:Item 2");

  await app.press("text:Start over");
  await app.waitFor("text:Load more");
  expect(app.texts()).not.toContain("Item 2");
  expect(app.requests().length).toBe(before + 3);
});

test("a prefetched article opens without a second request", async () => {
  const app = await open("../App.tsx", {
    clock: {},
    network: { [`GET ${API}/articles/1`]: { body: { title: "Caching guide" } } },
  });
  await app.press("id:open-prefetch");
  await app.press("text:Read the article");
  await app.waitUntil(() => app.requests().length === 1);
  await app.clock!.runFor(1000);
  await app.press("id:open-article");
  await app.waitFor("text:Caching guide");
  expect(app.requests().length).toBe(1);
});

test("the summary waits for the user", async () => {
  const app = await open("../App.tsx", {
    clock: {},
    network: {
      [`GET ${API}/users/1`]: { body: { id: "1", name: "Ada" }, delay: 1000 },
      [`GET ${API}/users/1/summary`]: { body: { label: "Admin" } },
    },
  });
  await app.press("id:open-dependent");
  await app.waitFor("text:Loading user...");
  await app.clock!.runFor(500);
  expect(app.requests().length).toBe(1);
  await app.clock!.runFor(1000);
  await app.waitFor("text:Ada: Admin");
});

test("the dashboard starts both requests together", async () => {
  const app = await open("../App.tsx", {
    clock: {},
    network: {
      [`GET ${API}/messages`]: { body: ["Hi", "Hello"], delay: 1000 },
      [`GET ${API}/alerts`]: { body: ["Low disk"], delay: 1000 },
    },
  });
  await app.press("id:open-parallel");
  await app.clock!.runFor(500);
  expect(app.requests().length).toBe(2);
  await app.clock!.runFor(1000);
  await app.waitFor("text:2 messages");
  await app.waitFor("text:1 alerts");
});

test("a restart shows saved todos, and signing out removes them", async () => {
  const network = { [`GET ${API}/todos`]: { body: ["Buy milk"] } };
  const first = await open("../App.tsx", { clock: {}, network });
  await first.press("id:open-cached");
  await first.waitFor("text:Buy milk");
  await first.clock!.runFor(2000);
  const saved = first.storage();
  expect(saved["app-query-cache"]).toContain("Buy milk");

  const second = await open("../App.tsx", { clock: {}, network: {}, storage: saved });
  await second.press("id:open-cached");
  await second.waitFor("text:Buy milk");
  expect(second.requests().length).toBe(0);

  await second.press("id:sign-out");
  await second.clock!.runFor(5000);
  expect(second.storage()["app-query-cache"] ?? "").not.toContain("Buy milk");
});

test("adding a todo puts it in the loaded list", async () => {
  let todos = [{ id: "2", title: "Second", done: true }];
  const app = await open("../App.tsx", {
    clock: {},
    network: {
      [`GET ${API}/todos`]: () => ({ body: todos }),
      [`POST ${API}/todos`]: () => {
        todos = [{ id: "1", title: "Write docs", done: false }, ...todos];
        return { body: todos[0] };
      },
    },
  });
  await app.press("id:open-add-todo");
  await app.waitUntil(() => app.requests().length === 1);
  await app.press("text:Add");
  await app.waitFor("text:Open");
});

test("hero renders todo count", async () => {
  const app = await open("../App.tsx", {
    clock: {},
    network: {},
  });
  await app.press("id:open-hero");
  await app.waitFor("text:1 todos");
});

test("guide gallery loads all guide samples with mocked network", async () => {
  const app = await open("../App.tsx", {
    clock: {},
    network: {
      [`GET ${API}/todos?filter=open`]: { body: ["Write docs"] },
      [`GET ${API}/users/1`]: { body: { id: "1", name: "Ada", bio: "Mathematician" } },
      [`GET ${API}/items`]: { body: ["Alpha", "Beta"] },
      [`GET ${API}/metrics`]: { body: { activeUsers: 42 } },
      [`GET ${API}/articles/1`]: { body: { id: "1", title: "Caching guide" } },
      [`GET ${API}/feed?page=1`]: { body: { items: ["Feed item 1"], nextCursor: null } },
      [`GET ${API}/notes`]: { body: ["First note"] },
      [`GET ${API}/profile`]: { body: { name: "Grace" } },
    },
  });
  await app.press("id:open-guides");
  await app.waitFor("text:1 open");
  await app.waitFor("text:2 items");
  await app.waitFor("text:42 active");
  await app.waitFor("text:Feed item 1");
  await app.waitFor("text:1 notes");
  await app.waitFor("text:Grace");
  expect(app.texts()).toContain("Ada");
});
