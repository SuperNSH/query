/** The error that nsh-query throws when you use it the wrong way. Read `code` to find out which mistake it was. */
export class NshQueryError extends Error {
  /** One of the `errorCodes` values. */
  readonly code: string;

  constructor(code: string, message: string) {
    super(message);
    this.name = "NshQueryError";
    this.code = code;
  }
}

/** Every value that `code` on a `NshQueryError` can have. */
export const errorCodes = {
  /** A hook found no `QueryClient`. Wrap your app in `QueryClientProvider`, or pass a client to the hook. */
  noClient: "ERR_NSH_QUERY_NO_CLIENT",
  /** You set `suspense: true` or called a suspense hook. Native Shell has no Suspense, so read `isPending` instead. */
  noSuspense: "ERR_NSH_QUERY_NO_SUSPENSE",
  /** The `combine` function of `useQueries` returned a single value or `null`. Return an object or an array. */
  combineValue: "ERR_NSH_QUERY_COMBINE_VALUE",
} as const;
