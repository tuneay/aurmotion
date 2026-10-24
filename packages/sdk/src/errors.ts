import type { Loc } from "./source-map.ts";

/**
 * A script error the SDK sees before the accept pipeline would: a duplicate id, a value of the
 * wrong shape, a script without a film. The pipeline's own findings come back as a
 * `Rejection`, not as this.
 */
export class SdkError extends Error {
  /** The document path the error is about. */
  readonly path: string;
  /** Where in the script, if the host knew. */
  readonly loc: Loc | undefined;

  constructor(path: string, message: string, loc: Loc | undefined) {
    super(
      loc === undefined
        ? `${path}: ${message}`
        : `${path}: ${message} (${loc.file}:${loc.line}:${loc.column})`,
    );
    this.name = "SdkError";
    this.path = path;
    this.loc = loc;
  }
}
