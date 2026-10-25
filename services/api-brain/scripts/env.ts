// The key reaches the Anthropic SDK through `ANTHROPIC_API_KEY` and nowhere else: from the
// environment, or from the repository's `.env` (ignored by git) when there is one. Nothing here
// prints, logs or stores it.

import { existsSync } from "node:fs";
import { fileURLToPath } from "node:url";

const ENV_FILE = fileURLToPath(new URL("../../../.env", import.meta.url));

/** Loads `.env` when present and stops the run when the key is missing. */
export function requireKey(): void {
  if (existsSync(ENV_FILE)) {
    process.loadEnvFile(ENV_FILE);
  }
  const { ANTHROPIC_API_KEY: key } = process.env;
  if (key === undefined || key === "") {
    process.stderr.write(
      "ANTHROPIC_API_KEY is not set: export it, or write it to the repository's .env (git ignores it)\n",
    );
    process.exit(2);
  }
}
