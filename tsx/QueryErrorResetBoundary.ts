import { context, type JSX, signal } from "nsh";

/** The controls that `useQueryErrorResetBoundary` returns. */
export interface QueryErrorResetValue {
  /** Returns `true` after `reset`, until a query hook below mounts again. */
  isReset(): boolean;
  /** Lets failed queries below fetch again when they mount. Call it before you reset your error boundary. */
  reset(): void;
  /** Undoes `reset`. The hooks call it for you. */
  clearReset(): void;
}

const noBoundary: QueryErrorResetValue = {
  isReset: () => false,
  reset: () => undefined,
  clearReset: () => undefined,
};

const ErrorResetContext = context<QueryErrorResetValue>(noBoundary);

/** Props for `QueryErrorResetBoundary`. */
export interface QueryErrorResetBoundaryProps {
  /** The error boundary and the queries inside it. */
  children?: JSX.Element;
}

/** Lets a "Try again" button restart queries that failed with `throwOnError`. Put it around your `ErrorBoundary`. */
export function QueryErrorResetBoundary(props: QueryErrorResetBoundaryProps): JSX.Element {
  const resetting = signal(false);
  const value: QueryErrorResetValue = {
    isReset: () => resetting(),
    reset: () => resetting.set(true),
    clearReset: () => resetting.set(false),
  };
  return ErrorResetContext.Provider({
    value,
    get children() {
      return props.children;
    },
  });
}

/** Returns the controls of the nearest `QueryErrorResetBoundary`. Without a boundary above, the controls do nothing. */
export function useQueryErrorResetBoundary(): QueryErrorResetValue {
  return ErrorResetContext();
}
