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
