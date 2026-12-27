import { expect, open, test } from "nsh/test";

test("a remount refetches only once the data is stale", async () => {
  let count = 0;
  const app = await open("../src/guide_testing_screen.tsx", {
    clock: {},
    network: {
      "GET https://api.example.com/todos": () => ({ body: [`item-${++count}`] }),
    },
  });
  await app.waitFor("text:item-1");

  await app.press("text:Hide");
  await app.press("text:Show");
  await app.waitFor("text:item-1");
  expect(app.requests().length).toBe(1);

  await app.press("text:Hide");
  await app.clock!.runFor(31_000);
  await app.press("text:Show");
  await app.waitFor("text:item-2");
  expect(app.requests().length).toBe(2);
});
