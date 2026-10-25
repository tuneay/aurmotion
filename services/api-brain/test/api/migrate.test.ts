// The migration runner (ADR 0080): files apply in order once; a second run applies nothing; an
// applied file that changed, a missing file and a gap in the numbers are refused.

import assert from "node:assert/strict";
import { cpSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { MIGRATIONS, migrate, migrations } from "../../src/db/migrate.ts";
import { freshDatabase } from "./db.ts";

let db: Awaited<ReturnType<typeof freshDatabase>>;
let dir: string;
before(async () => {
  db = await freshDatabase();
  dir = mkdtempSync(join(tmpdir(), "atelier-migrations-"));
});
after(async () => {
  await db.drop();
  rmSync(dir, { recursive: true, force: true });
});

test("the migrations apply once and are pinned by their hash", async () => {
  // freshDatabase already migrated it.
  assert.deepEqual(await migrate(db.sql), { applied: [], already: migrations().length });
  const [row] = await db.sql<{ name: string; sha256: string }[]>`
    select name, sha256 from schema_migrations where version = 1`;
  assert.equal(row?.name, "identity");
  assert.equal(row?.sha256, migrations()[0]?.sha256);

  cpSync(MIGRATIONS, dir, { recursive: true });
  writeFileSync(join(dir, "0002_more.sql"), "create table more (id int);");
  assert.deepEqual(await migrate(db.sql, dir), { applied: ["0002_more"], already: 1 });
  writeFileSync(join(dir, "0002_more.sql"), "create table more (id bigint);");
  await assert.rejects(migrate(db.sql, dir), /migration 2 \(more\) changed after it was applied/);
  rmSync(join(dir, "0002_more.sql"));
  await assert.rejects(
    migrate(db.sql, dir),
    /migration 2 \(more\) is applied but its file is gone/,
  );
  writeFileSync(join(dir, "0003_gap.sql"), "select 1;");
  assert.throws(() => migrations(dir), /0003_gap.sql: expected version 2/);
  writeFileSync(join(dir, "0002_Bad-Name.sql"), "select 1;");
  assert.throws(() => migrations(dir), /the name is not NNNN_name.sql/);
});

test("a failing migration leaves nothing applied", async () => {
  const fresh = mkdtempSync(join(tmpdir(), "atelier-migrations-"));
  const other = await freshDatabase();
  try {
    cpSync(MIGRATIONS, fresh, { recursive: true });
    writeFileSync(join(fresh, "0002_good.sql"), "create table good (id int);");
    writeFileSync(join(fresh, "0003_bad.sql"), "create table bad (id nonsense);");
    await assert.rejects(migrate(other.sql, fresh), /nonsense/);
    const [good] = await other.sql`select to_regclass('good') as t`;
    assert.equal(good?.["t"], null);
    const [count] = await other.sql<
      { n: number }[]
    >`select count(*)::int as n from schema_migrations`;
    assert.equal(count?.n, 1);
  } finally {
    rmSync(fresh, { recursive: true, force: true });
    await other.drop();
  }
});
