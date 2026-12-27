import { expect, test } from "nsh/test";
import { API, show } from "./support";

test("unmounting a second QueryClientProvider keeps focus tracking alive for the first", async () => {
  let n = 0;
  const app = await show("two-providers", {
    network: { [`GET ${API}/two-providers`]: () => ({ body: { n: ++n } }) },
  });
  await app.waitFor("text:first mounted");
  await app.waitFor("text:second mounted");
  expect(n).toBe(1);

  await app.press("id:unmount-second");
  await app.setLifecycle("background");
  await app.setLifecycle("active");
  await app.waitUntil(() => n === 2);
});

test("reactive suspense: true in useQuery throws ERR_NSH_QUERY_NO_SUSPENSE", async () => {
  const app = await show("reactive-suspense", {});
  await app.waitFor("text:reactive 1");
  await app.press("id:enable-suspense");
  await app.waitFor("text:reactive suspense ERR_NSH_QUERY_NO_SUSPENSE");
});

test("useQueries throws ERR_NSH_QUERY_NO_SUSPENSE when a query has suspense: true", async () => {
  const app = await show("queries-suspense", {});
  await app.waitFor("text:queries suspense ERR_NSH_QUERY_NO_SUSPENSE");
});

test("useQueries throws query error to ErrorBoundary when throwOnError is true", async () => {
  const app = await show("queries-throw", {
    network: { [`GET ${API}/queries-throw`]: { status: 500 } },
  });
  await app.waitFor("text:queries boundary status 500");
});

test("PersistQueryClientProvider passes the thrown error to onError", async () => {
  const app = await show("persist-fail-error", {});
  await app.waitFor("text:restore error corrupt");
});
