// Pulls WorkOS's events into the mirror (A8.2): in development WorkOS cannot reach a webhook on
// this machine, so the events after the last one applied are fetched from the Events API and
// applied by the same handler the webhook uses.
//
//   node services/api-brain/scripts/events.ts

import { buildApi } from "../src/api/app.ts";
import { readConfig } from "../src/api/config.ts";
import { Log, stdout } from "../src/api/log.ts";
import { migrate } from "../src/db/migrate.ts";
import { loadEnv } from "./env.ts";

loadEnv();
const log = new Log(stdout);
const api = buildApi(readConfig(process.env), log);
await migrate(api.sql);
const applied = await api.mirror.pull();
log.info("pulled", { applied });
await api.sql.end({ timeout: 5 });
