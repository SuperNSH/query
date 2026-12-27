import { type Accessor, context } from "nsh";

const IsRestoringContext = context<Accessor<boolean>>(() => false);

/** Context provider signaling whether a persisted cache is currently restoring. */
export const IsRestoringProvider = IsRestoringContext.Provider;

/** Returns a reactive boolean accessor indicating whether cache restoration is in progress. */
export function useIsRestoring(): Accessor<boolean> {
  return IsRestoringContext();
}
