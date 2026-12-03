import { type Accessor, context } from "nsh";

const IsRestoringContext = context<Accessor<boolean>>(() => false);

export const IsRestoringProvider = IsRestoringContext.Provider;

export function useIsRestoring(): Accessor<boolean> {
  return IsRestoringContext();
}
