import { NshQueryError, errorCodes } from "./errors";

const message = (name: string): string =>
  `nsh-query: ${name} is not available. NSH has no Suspense boundary, so a component cannot wait for data by suspending. Use useQuery and read isPending, or the NSH resource() for async values.`;

/** Always throws `NshQueryError` because NSH does not support Suspense boundaries. */
export function useSuspenseQuery(): never {
  throw new NshQueryError(errorCodes.noSuspense, message("useSuspenseQuery"));
}

/** Always throws `NshQueryError` because NSH does not support Suspense boundaries. */
export function useSuspenseInfiniteQuery(): never {
  throw new NshQueryError(errorCodes.noSuspense, message("useSuspenseInfiniteQuery"));
}

/** Always throws `NshQueryError` because NSH does not support Suspense boundaries. */
export function useSuspenseQueries(): never {
  throw new NshQueryError(errorCodes.noSuspense, message("useSuspenseQueries"));
}
