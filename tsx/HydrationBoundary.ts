import { type DehydratedState, type HydrateOptions, hydrate } from "./vendor/query-core/index.js";
import { type JSX, effect, untracked } from "nsh";
import { resolveQueryClient } from "./QueryClientProvider";

/** Props for `HydrationBoundary`. */
export interface HydrationBoundaryProps {
  state?: DehydratedState | null;
  options?: HydrateOptions;
  children?: JSX.Element;
}

/** Hydrates a dehydrated query state snapshot into the active `QueryClient`. */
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
