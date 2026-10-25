// Applies the migrations to `DATABASE_URL` (ADR 0080).
//
//   node services/api-brain/scripts/migrate.ts

import { connect } from "../src/api/app.ts";
import { Log, stdout } from "../src/api/log.ts";
import { migrate } from "../src/db/migrate.ts";
import { loadEnv } from "./env.ts";

loadEnv();
const url = process.env["DATABASE_URL"];
if (url === undefined || url === "") {
  process.stderr.write("DATABASE_URL is not set\n");
  process.exit(2);
}
const sql = connect(url);
const { applied, already } = await migrate(sql);
new Log(stdout).info("migrated", { applied: applied.join(","), already });
await sql.end({ timeout: 5 });
