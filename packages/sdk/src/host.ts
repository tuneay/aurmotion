// The host a script runs in. The SDK itself has no clock, no I/O and no idea where it runs; the
// one thing it asks the host is where the current SDK call was made from, for the source map.

import type { Loc } from "./source-map.ts";

/** What the host of a script provides. */
export interface Host {
  /** The script position of the SDK call now running; `undefined` when the host cannot tell. */
  locate(): Loc | undefined;
}

let active: Host | undefined;

/** Runs `run` with `host` as the active host; SDK calls inside it record their positions. */
export function withHost<T>(host: Host, run: () => T): T {
  const previous = active;
  active = host;
  try {
    return run();
  } finally {
    active = previous;
  }
}

/** The position of the SDK call now running, if a host is active and knows it. */
export function here(): Loc | undefined {
  return active?.locate();
}
