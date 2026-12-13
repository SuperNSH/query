import { focusManager } from "./vendor/query-core/index.js";
import { effect, lifecycle, untracked } from "nsh";

export function followLifecycle(): void {
  focusManager.setEventListener((setFocused) => {
    setFocused(lifecycle() !== "background");
    effect(() => {
      const focused = lifecycle() !== "background";
      untracked(() => setFocused(focused));
    });
    return undefined;
  });
}

export function releaseLifecycle(): void {
  focusManager.setEventListener(() => undefined);
}
