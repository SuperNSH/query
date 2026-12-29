import { type Accessor, context } from "nsh";

const IsRestoringContext = context<Accessor<boolean>>(() => false);

/**
 * Tells the hooks below it whether saved data is still loading.
 *
 * `PersistQueryClientProvider` includes it, so you need it only for your own restore code. Pass a function as `value` that returns `true` while your restore runs.
 */
export const IsRestoringProvider = IsRestoringContext.Provider;

/** Returns a function that is `true` while saved data is being restored. Without a provider above, it always returns `false`. */
export function useIsRestoring(): Accessor<boolean> {
  return IsRestoringContext();
}
