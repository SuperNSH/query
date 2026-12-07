import { open } from "nsh/test";
import type { App, ClockOptions, OpenOptions } from "nsh/test";

export const API = "https://api.example.com";

export async function show(
  screen: string,
  options: Pick<OpenOptions, "network" | "storage"> & { clock?: ClockOptions } = {},
): Promise<App> {
  const app = await open("../App.tsx", { height: 3000, ...options, clock: options.clock ?? {} });
  await app.press(`id:open-${screen}`);
  return app;
}
