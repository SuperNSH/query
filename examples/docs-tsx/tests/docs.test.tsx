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

test("optimistic toggle row flips and refetches parent query cleanly", async () => {
  let done = false;
  let getCalls = 0;
  const app = await open("../App.tsx", {
    clock: {},
    network: {
      [`GET ${API}/todos`]: () => {
        getCalls += 1;
        return { body: [{ id: "1", title: "First", done }] };
      },
      [`PATCH ${API}/todos/1`]: () => {
        done = !done;
        return { body: {} };
      },
    },
  });
  await app.press("id:open-optimistic-list");
  await app.waitFor("text:Open");
  await app.press("text:Open");
  await app.waitFor("text:Done");
  await app.waitUntil(() => getCalls >= 2);
  expect(app.texts()).toContain("Done");
});

test("quick start renders inline todos", async () => {
  const app = await open("../App.tsx", {
    clock: {},
    network: {},
  });
  await app.press("id:open-quick-start");
  await app.waitFor("text:Ship docs");
  expect(app.texts()).toContain("Verify samples");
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
      [`GET ${API}/users/1/summary`]: { body: { label: "Summary ok" } },
      [`GET ${API}/users/1/settings`]: { body: { label: "Settings ok" } },
      [`GET ${API}/items`]: { body: ["Alpha", "Beta"] },
      [`GET ${API}/metrics`]: { body: { activeUsers: 42 } },
      [`GET ${API}/articles/1`]: { body: { id: "1", title: "Caching guide" } },
      [`GET ${API}/articles/1/detail`]: { body: { id: "1", title: "Caching detail" } },
      [`GET ${API}/feed?page=1`]: { body: { items: ["Feed item 1"], nextCursor: null } },
      [`GET ${API}/notes`]: { body: ["First note"] },
      [`GET ${API}/profile`]: { body: { name: "Grace" } },
    },
  });
  await app.press("id:open-guides");
  await app.waitFor("text:1 open");
  await app.waitFor("text:2 items");
  await app.waitFor("text:42 active");
  await app.waitFor("text:Summary ok");
  await app.waitFor("text:Settings ok");
  await app.waitFor("text:Feed item 1");
  await app.waitFor("text:1 notes");
  await app.waitFor("text:Grace");
  expect(app.texts()).toContain("Ada");
  expect(app.texts()).toContain("persisted");
});
