// Runs the API (A8.2): migrations first, then the server. The configuration comes from the
// environment or the repository's `.env` (ignored by git; `ATELIER_ENV_FILE` names another);
// nothing here prints a secret.
//
//   node services/api-brain/scripts/serve.ts

import { buildApi } from "../src/api/app.ts";
import { readConfig } from "../src/api/config.ts";
import { Log, stdout } from "../src/api/log.ts";
import { migrate } from "../src/db/migrate.ts";
import { loadEnv } from "./env.ts";

loadEnv();
const config = readConfig(process.env);
const log = new Log(stdout);
const api = buildApi(config, log);
const { applied } = await migrate(api.sql);
log.info("migrated", { applied: applied.join(",") });
api.server.listen(config.port, () => {
  log.info("listening", { port: config.port, web: config.webReturnUrl !== undefined });
});
for (const signal of ["SIGINT", "SIGTERM"] as const) {
  process.once(signal, () => {
    api.server.close();
    void api.sql.end({ timeout: 5 });
  });
}
