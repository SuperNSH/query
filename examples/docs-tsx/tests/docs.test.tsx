import { expect, open, test } from "nsh/test";

const API = "https://api.example.com";

test("quick start loads todos", async () => {
  const app = await open("../App.tsx", {
    clock: {},
    network: {
      [`GET ${API}/todos`]: { body: ["Ship docs", "Verify samples"] },
    },
  });
  await app.press("id:open-quick-start");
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

test("infinite feed loads additional pages", async () => {
  const app = await open("../App.tsx", {
    clock: {},
    network: {
      [`GET ${API}/feed`]: {
        body: { items: [{ id: "1", title: "Post 1" }], nextCursor: "2" },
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
});

test("auth refresh retries once after 401", async () => {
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
});
