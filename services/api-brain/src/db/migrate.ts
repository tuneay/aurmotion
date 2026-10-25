// The migration runner (ADR 0080): the schema is plain SQL in `migrations/NNNN_name.sql`,
// applied in order in one transaction with a record per file, so either every pending file
// lands or none does (Postgres DDL is transactional). An applied file is pinned by its SHA-256:
// changing it afterwards stops every later run, because the database would no longer be what
// the files say. A new change is a new file. Concurrent runners queue on an advisory lock, so
// two deploys never apply the same file twice.

import { createHash } from "node:crypto";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import type { Sql } from "postgres";

/** The service's migrations. */
export const MIGRATIONS = fileURLToPath(new URL("../../migrations", import.meta.url));

/** The advisory lock every runner takes: the ASCII of "atel" as a number. */
const LOCK = 0x61_74_65_6c;

/** A migration file. */
export interface Migration {
  readonly version: number;
  readonly name: string;
  readonly sha256: string;
  readonly sql: string;
}

/** What a run did. */
export interface Applied {
  readonly applied: readonly string[];
  readonly already: number;
}

/** The migrations in `dir`, by version; a gap, a repeat or a stray name is refused. */
export function migrations(dir: string = MIGRATIONS): Migration[] {
  const files = readdirSync(dir)
    .filter((f) => f.endsWith(".sql"))
    .sort();
  return files.map((file, i) => {
    const match = /^(\d{4})_([a-z0-9_]+)\.sql$/.exec(file);
    if (match === null) throw new Error(`migration ${file}: the name is not NNNN_name.sql`);
    const version = Number(match[1]);
    if (version !== i + 1) throw new Error(`migration ${file}: expected version ${i + 1}`);
    const sql = readFileSync(join(dir, file), "utf8");
    const sha256 = createHash("sha256").update(sql).digest("hex");
    return { version, name: match[2] ?? "", sha256, sql };
  });
}

/** Applies what `dir` has and the database does not. */
export async function migrate(sql: Sql, dir: string = MIGRATIONS): Promise<Applied> {
  const files = migrations(dir);
  return await sql.begin(async (tx) => {
    await tx`select pg_advisory_xact_lock(${LOCK})`;
    await tx`
      create table if not exists schema_migrations (
        version    integer     primary key,
        name       text        not null,
        sha256     text        not null,
        applied_at timestamptz not null default now()
      )`;
    const done = await tx<{ version: number; name: string; sha256: string }[]>`
      select version, name, sha256 from schema_migrations order by version`;
    for (const row of done) {
      const file = files[row.version - 1];
      if (file === undefined) {
        throw new Error(`migration ${row.version} (${row.name}) is applied but its file is gone`);
      }
      if (file.sha256 !== row.sha256) {
        throw new Error(`migration ${row.version} (${row.name}) changed after it was applied`);
      }
    }
    const applied: string[] = [];
    for (const file of files.slice(done.length)) {
      await tx.unsafe(file.sql);
      await tx`
        insert into schema_migrations (version, name, sha256)
        values (${file.version}, ${file.name}, ${file.sha256})`;
      applied.push(`${String(file.version).padStart(4, "0")}_${file.name}`);
    }
    return { applied, already: done.length };
  });
}
