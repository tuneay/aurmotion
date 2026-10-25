// Row-level security (veri-mimarisi.md §0.7, ADR 0080): as `atelier_app` with `app.user_id`,
// a person sees their own row, their organizations, the memberships in them and their
// teammates; nothing of another organization, nothing of the event log; they can end only their
// own sessions and write nothing else.

import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { freshDatabase } from "./db.ts";

let db: Awaited<ReturnType<typeof freshDatabase>>;
before(async () => {
  db = await freshDatabase();
});
after(async () => {
  await db.drop();
});

const at = "2026-10-25T09:00:00Z";

async function person(n: number): Promise<string> {
  const [row] = await db.sql<{ id: string }[]>`
    insert into users (workos_id, email, workos_updated_at)
    values (${`user_0${n}`}, ${`p${n}@example.com`}, ${at}) returning id`;
  return row?.id ?? "";
}

async function organization(n: number): Promise<string> {
  const [row] = await db.sql<{ id: string }[]>`
    insert into organizations (workos_id, name, workos_updated_at)
    values (${`org_0${n}`}, ${`Org ${n}`}, ${at}) returning id`;
  return row?.id ?? "";
}

async function member(n: number, user: string, org: string, status = "active"): Promise<void> {
  await db.sql`
    insert into memberships (workos_id, organization_id, user_id, role, status, workos_updated_at)
    values (${`om_0${n}`}, ${org}, ${user}, 'editor', ${status}, ${at})`;
}

test("a person sees their own organizations, teammates and sessions, and nothing else", async () => {
  const [a, b, c, d] = [await person(1), await person(2), await person(3), await person(4)];
  const [one, two] = [await organization(1), await organization(2)];
  await member(1, a, one);
  await member(2, b, one);
  await member(3, c, two);
  await member(4, d, one, "pending");
  await db.sql`insert into sessions (workos_id, user_id) values ('session_0a', ${a}), ('session_0c', ${c})`;

  const as = async <T>(user: string, f: (tx: typeof db.sql) => Promise<T>) =>
    (await db.sql.begin(async (tx) => {
      await tx`set local role atelier_app`;
      await tx`select set_config('app.user_id', ${user}, true)`;
      return await f(tx as unknown as typeof db.sql);
    })) as T;

  const seen = await as(a, async (tx) => ({
    orgs: (await tx<{ name: string }[]>`select name from organizations order by name`).map(
      (r) => r.name,
    ),
    users: (await tx<{ email: string }[]>`select email from users order by email`).map(
      (r) => r.email,
    ),
    memberships: (await tx`select 1 from memberships`).length,
    sessions: (await tx<{ workos_id: string }[]>`select workos_id from sessions`).map(
      (r) => r.workos_id,
    ),
  }));
  // The pending member's row is visible to the team (they were invited), their organization
  // is not theirs until they accept.
  assert.deepEqual(seen, {
    orgs: ["Org 1"],
    users: ["p1@example.com", "p2@example.com", "p4@example.com"],
    memberships: 3,
    sessions: ["session_0a"],
  });
  const pending = await as(d, async (tx) => (await tx`select 1 from organizations`).length);
  assert.equal(pending, 0);
  const outsider = await as(c, async (tx) =>
    (await tx<{ email: string }[]>`select email from users order by email`).map((r) => r.email),
  );
  assert.deepEqual(outsider, ["p3@example.com"]);

  // Another's session cannot be ended; one's own can.
  const ended = await as(a, async (tx) => {
    const other =
      await tx`update sessions set ended_at = now() where workos_id = 'session_0c' returning 1`;
    const own =
      await tx`update sessions set ended_at = now() where workos_id = 'session_0a' returning 1`;
    return [other.length, own.length];
  });
  assert.deepEqual(ended, [0, 1]);

  // No writes but that, and no event log.
  await assert.rejects(
    as(a, async (tx) => await tx`update users set email = 'x@example.com' where id = ${a}`),
    /permission denied/,
  );
  await assert.rejects(
    as(a, async (tx) => await tx`select * from workos_events`),
    /permission denied/,
  );
  await assert.rejects(
    as(
      a,
      async (tx) =>
        await tx`insert into organizations (workos_id, name, workos_updated_at) values ('org_09', 'x', now())`,
    ),
    /permission denied/,
  );
});
