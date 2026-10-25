// Keys and secrets reach the service through the environment and nowhere else: from the
// environment itself, or from the repository's `.env` (ignored by git) when there is one, or
// from the file `ATELIER_ENV_FILE` names. Nothing here prints, logs or stores them.

import { existsSync } from "node:fs";
import { fileURLToPath } from "node:url";

const ENV_FILE = fileURLToPath(new URL("../../../.env", import.meta.url));

/** Loads the `.env` file (or `ATELIER_ENV_FILE`) when present; the environment wins. */
export function loadEnv(): void {
  const file = process.env["ATELIER_ENV_FILE"] ?? ENV_FILE;
  if (existsSync(file)) {
    process.loadEnvFile(file);
  }
}

/** Loads `.env` when present and stops the run when the Anthropic key is missing. */
export function requireKey(): void {
  loadEnv();
  const { ANTHROPIC_API_KEY: key } = process.env;
  if (key === undefined || key === "") {
    process.stderr.write(
      "ANTHROPIC_API_KEY is not set: export it, or write it to the repository's .env (git ignores it)\n",
    );
    process.exit(2);
  }
}
