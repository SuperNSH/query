export class NshQueryError extends Error {
  readonly code: string;

  constructor(code: string, message: string) {
    super(message);
    this.name = "NshQueryError";
    this.code = code;
  }
}

export const errorCodes = {
  noClient: "ERR_NSH_QUERY_NO_CLIENT",
  noSuspense: "ERR_NSH_QUERY_NO_SUSPENSE",
  combineValue: "ERR_NSH_QUERY_COMBINE_VALUE",
} as const;
