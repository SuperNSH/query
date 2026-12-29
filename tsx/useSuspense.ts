import { NshQueryError, errorCodes } from "./errors";

const message = (name: string): string =>
  `nsh-query: ${name} is not available. NSH has no Suspense boundary, so a component cannot wait for data by suspending. Use useQuery and read isPending, or the NSH resource() for async values.`;

/**
 * Not available, because Native Shell has no Suspense. Use `useQuery` and read `isPending`.
 *
 * @throws Always `NshQueryError` with code `ERR_NSH_QUERY_NO_SUSPENSE`.
 */
export function useSuspenseQuery(): never {
  throw new NshQueryError(errorCodes.noSuspense, message("useSuspenseQuery"));
}

/**
 * Not available, because Native Shell has no Suspense. Use `useInfiniteQuery` and read `isPending`.
 *
 * @throws Always `NshQueryError` with code `ERR_NSH_QUERY_NO_SUSPENSE`.
 */
export function useSuspenseInfiniteQuery(): never {
  throw new NshQueryError(errorCodes.noSuspense, message("useSuspenseInfiniteQuery"));
}

/**
 * Not available, because Native Shell has no Suspense. Use `useQueries` and read `isPending`.
 *
 * @throws Always `NshQueryError` with code `ERR_NSH_QUERY_NO_SUSPENSE`.
 */
export function useSuspenseQueries(): never {
  throw new NshQueryError(errorCodes.noSuspense, message("useSuspenseQueries"));
}
