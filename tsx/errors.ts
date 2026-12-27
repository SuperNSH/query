/** Error thrown by the nsh-query adapter with a stable string error code. */
export class NshQueryError extends Error {
  readonly code: string;

  constructor(code: string, message: string) {
    super(message);
    this.name = "NshQueryError";
    this.code = code;
  }
}

/** Stable error code constants used by `NshQueryError`. */
export const errorCodes = {
  noClient: "ERR_NSH_QUERY_NO_CLIENT",
  noSuspense: "ERR_NSH_QUERY_NO_SUSPENSE",
  combineValue: "ERR_NSH_QUERY_COMBINE_VALUE",
} as const;
