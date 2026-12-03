import { context, type JSX, signal } from "nsh";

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

export interface QueryErrorResetBoundaryProps {
  children?: JSX.Element;
}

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

export function useQueryErrorResetBoundary(): QueryErrorResetValue {
  return ErrorResetContext();
}
