import { NshQueryError, errorCodes } from "./errors";

const message = (name: string): string =>
  `nsh-query: ${name} is not available. NSH 0.8.1 has no Suspense boundary, so a component cannot wait for data by suspending. Use useQuery and read isPending, or the NSH resource() for async values.`;

export function useSuspenseQuery(): never {
  throw new NshQueryError(errorCodes.noSuspense, message("useSuspenseQuery"));
}

export function useSuspenseInfiniteQuery(): never {
  throw new NshQueryError(errorCodes.noSuspense, message("useSuspenseInfiniteQuery"));
}

export function useSuspenseQueries(): never {
  throw new NshQueryError(errorCodes.noSuspense, message("useSuspenseQueries"));
}
