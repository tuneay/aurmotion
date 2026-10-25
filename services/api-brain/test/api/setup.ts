// The API tests' Postgres (ADR 0080): `ATELIER_TEST_DATABASE_URL` when it is set (CI's service
// container), otherwise a cluster of the tests' own in a temporary folder: `initdb` (trust, on
// 127.0.0.1 and a free port, its socket in that folder, no fsync), started before the first
// test file and removed after the last. Nothing touches a Postgres the machine already runs.

import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";

let cluster: string | undefined;

async function freePort(): Promise<number> {
  return await new Promise((resolve, reject) => {
    const server = createServer();
    server.once("error", reject);
    server.listen(0, "127.0.0.1", () => {
      const address = server.address();
      const port = typeof address === "object" && address !== null ? address.port : 0;
      server.close(() => resolve(port));
    });
  });
}

export async function globalSetup(): Promise<void> {
  if (process.env["ATELIER_TEST_DATABASE_URL"]) return;
  cluster = mkdtempSync(join(tmpdir(), "atelier-pg-"));
  const data = join(cluster, "data");
  const port = await freePort();
  const quiet = { stdio: "ignore" } as const;
  execFileSync("initdb", ["-D", data, "-U", "postgres", "--auth=trust", "-E", "UTF8"], quiet);
  const options = `-p ${port} -k ${cluster} -c listen_addresses=127.0.0.1 -c fsync=off`;
  execFileSync(
    "pg_ctl",
    ["-D", data, "-o", options, "-l", join(cluster, "log"), "-w", "start"],
    quiet,
  );
  process.env["ATELIER_TEST_DATABASE_URL"] = `postgres://postgres@127.0.0.1:${port}/postgres`;
}

export async function globalTeardown(): Promise<void> {
  if (cluster === undefined) return;
  try {
    execFileSync("pg_ctl", ["-D", join(cluster, "data"), "-m", "immediate", "stop"], {
      stdio: "ignore",
    });
  } finally {
    rmSync(cluster, { recursive: true, force: true });
  }
}
