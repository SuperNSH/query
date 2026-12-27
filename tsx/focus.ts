import { focusManager } from "./vendor/query-core/index.js";
import { effect, lifecycle, untracked } from "nsh";

let providers = 0;
let setActiveFocused: ((focused: boolean) => void) | undefined;

export function followLifecycle(): void {
  providers += 1;
  if (providers === 1) {
    focusManager.setEventListener((setFocused) => {
      setActiveFocused = setFocused;
      setFocused(lifecycle() !== "background");
      return undefined;
    });
  } else {
    setActiveFocused?.(lifecycle() !== "background");
  }
  effect(() => {
    const focused = lifecycle() !== "background";
    untracked(() => setActiveFocused?.(focused));
  });
}

export function releaseLifecycle(): void {
  providers = Math.max(0, providers - 1);
  if (providers === 0) {
    setActiveFocused = undefined;
    focusManager.setEventListener(() => undefined);
  }
}
