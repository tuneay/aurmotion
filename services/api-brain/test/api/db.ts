// A fresh, migrated database per test file on the tests' Postgres (setup.ts).

import { randomBytes } from "node:crypto";
import type { Sql } from "postgres";
import { connect } from "../../src/api/app.ts";
import { migrate } from "../../src/db/migrate.ts";

/** A new database and its URL; `drop` removes it. */
export async function freshDatabase(): Promise<{
  readonly url: string;
  readonly sql: Sql;
  readonly drop: () => Promise<void>;
}> {
  const admin = process.env["ATELIER_TEST_DATABASE_URL"];
  if (admin === undefined || admin === "") {
    throw new Error("ATELIER_TEST_DATABASE_URL is not set: run the tests with test/api/setup.ts");
  }
  const name = `atelier_test_${randomBytes(6).toString("hex")}`;
  const root = connect(admin);
  await root.unsafe(`create database ${name}`);
  const url = new URL(admin);
  url.pathname = `/${name}`;
  const sql = connect(url.toString());
  try {
    await migrate(sql);
  } catch (e) {
    await sql.end({ timeout: 5 });
    await root.end({ timeout: 5 });
    throw e;
  }
  return {
    url: url.toString(),
    sql,
    drop: async () => {
      await sql.end({ timeout: 5 });
      await root.unsafe(`drop database if exists ${name} with (force)`);
      await root.end({ timeout: 5 });
    },
  };
}
