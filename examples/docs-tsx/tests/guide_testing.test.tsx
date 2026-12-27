import { expect, open, test } from "nsh/test";

test("advances a manual clock to test staleTime and refetch", async () => {
  let count = 0;
  const app = await open("../App.tsx", {
    clock: {},
    network: {
      "GET https://api.example.com/todos": () => ({ body: [`item-${++count}`] }),
    },
  });
  await app.press("id:open-quick-start-fetch");
  await app.waitFor("text:item-1");
  await app.setLifecycle("background");
  await app.clock!.runFor(31_000);
  await app.setLifecycle("active");
  await app.waitFor("text:item-2");
  expect(app.requests().length).toBe(2);
});
