import { type DehydratedState, type HydrateOptions, hydrate } from "./vendor/query-core/index.js";
import { type JSX, effect, untracked } from "nsh";
import { resolveQueryClient } from "./QueryClientProvider";

/** Props for `HydrationBoundary`. */
export interface HydrationBoundaryProps {
  /** The snapshot from `dehydrate`. Nothing is loaded while it is `null` or missing. */
  state?: DehydratedState | null;
  /** Default options for the queries and mutations it loads. */
  options?: HydrateOptions;
  /** The part of your app that reads the loaded data. */
  children?: JSX.Element;
}

/**
 * Loads a snapshot made by `dehydrate` into the cache before its children read it. It loads again when `state` changes.
 *
 * @throws `NshQueryError` with code `ERR_NSH_QUERY_NO_CLIENT` when you pass no client and there is no `QueryClientProvider` above.
 */
export function HydrationBoundary(props: HydrationBoundaryProps): JSX.Element {
  const client = resolveQueryClient();
  const apply = (state: DehydratedState | null | undefined) => {
    if (state) hydrate(client, state, untracked(() => props.options));
  };
  apply(untracked(() => props.state));
  let applied = untracked(() => props.state);
  effect(() => {
    const next = props.state;
    untracked(() => {
      if (next === applied) return;
      applied = next;
      apply(next);
    });
  });
  return props.children as JSX.Element;
}
