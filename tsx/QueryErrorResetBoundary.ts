import { context, type JSX, signal } from "nsh";

/** Controller returned by `useQueryErrorResetBoundary` to reset thrown query errors. */
export interface QueryErrorResetValue {
  isReset(): boolean;
  reset(): void;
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
  children?: JSX.Element;
}

/** Provides a boundary controller for resetting queries after an error. */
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

/** Returns the nearest `QueryErrorResetValue` controller from context. */
export function useQueryErrorResetBoundary(): QueryErrorResetValue {
  return ErrorResetContext();
}
