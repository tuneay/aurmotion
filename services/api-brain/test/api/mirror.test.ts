// The mirror (ADR 0080): WorkOS delivers events at least once and in no guaranteed order. Each
// is applied once; an older state never overwrites a newer one; a membership that arrives before
// its user and organization fetches them; a deletion clears personal data and stays deleted; an
// event that cannot be applied leaves nothing behind and is delivered again.

import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { ensureWorkspace } from "../../src/identity/provision.ts";
import { readEvent } from "../../src/identity/workos.ts";
import { type World, world } from "./harness.ts";

let w: World;
before(async () => {
  w = await world();
});
after(async () => {
  await w.close();
});

const event = (i: number) => {
  const e = w.workos.events[i];
  assert.ok(e, `event ${i}`);
  return readEvent(e);
};

test("each event is applied once and an older state never wins", async () => {
  const person = w.workos.signUp("ali@example.com", "Ali", null);
  const created = w.workos.events.length - 1;
  w.workos.updateUser(person.id, { first_name: "Ali Rıza" });
  const renamed = w.workos.events.length - 1;
  // The update arrives first, then the creation (older), then the update again.
  assert.equal(await w.api.mirror.apply(event(renamed)), "applied");
  assert.equal(await w.api.mirror.apply(event(created)), "applied");
  assert.equal(await w.api.mirror.apply(event(renamed)), "duplicate");
  const [row] = await w.api.sql<{ first_name: string }[]>`
    select first_name from users where workos_id = ${person.id}`;
  assert.equal(row?.first_name, "Ali Rıza");
});

test("a membership before its user and organization fetches them", async () => {
  const owner = w.workos.signUp("can@example.com", "Can", null);
  const team = w.workos.team("Ajans", [[owner.id, "editor"]]);
  const membership = w.workos.events.length - 1;
  assert.equal(event(membership).event, "organization_membership.created");
  assert.equal(await w.api.mirror.apply(event(membership)), "applied");
  const rows = await w.api.sql<{ email: string; name: string; role: string }[]>`
    select u.email, o.name, m.role from memberships m
    join users u on u.id = m.user_id join organizations o on o.id = m.organization_id
    where o.workos_id = ${team.id}`;
  assert.deepEqual([...rows], [{ email: "can@example.com", name: "Ajans", role: "editor" }]);
});

test("a deleted user loses their personal data, memberships and sessions, for good", async () => {
  const person = w.workos.signUp("ece@example.com", "Ece", "Demir");
  const created = w.workos.events.length - 1;
  await w.api.mirror.apply(event(created));
  await ensureWorkspace(w.api.store, w.api.workos, w.api.mirror, person.id);
  const [user] = await w.api.sql<{ id: string }[]>`
    select id from users where workos_id = ${person.id}`;
  await w.api.sql`insert into sessions (workos_id, user_id)
    values ('session_01JBZ3Q4K7M9N2P5R8S1T4V7W9', ${user?.id ?? ""})`;
  w.workos.updateUser(person.id, { last_name: "Yıldız" });
  const updated = w.workos.events.length - 1;
  w.workos.deleteUser(person.id);
  const deleted = w.workos.events.length - 1;
  assert.equal(await w.api.mirror.apply(event(deleted)), "applied");
  // The update was sent before the deletion but arrives after it: it changes nothing.
  assert.equal(await w.api.mirror.apply(event(updated)), "applied");
  const [row] = await w.api.sql<
    {
      email: string | null;
      first_name: string | null;
      last_name: string | null;
      deleted: boolean;
      live: number;
      open: number;
    }[]
  >`
    select email, first_name, last_name, deleted_at is not null as deleted,
      (select count(*)::int from memberships m where m.user_id = u.id and m.deleted_at is null) as live,
      (select count(*)::int from sessions s where s.user_id = u.id and s.ended_at is null) as open
    from users u where workos_id = ${person.id}`;
  assert.deepEqual(
    { ...row },
    { email: null, first_name: null, last_name: null, deleted: true, live: 0, open: 0 },
  );
});

test("an event that cannot be applied leaves nothing behind", async () => {
  const owner = w.workos.signUp("nil@example.com", "Nil", null);
  w.workos.team("Rolsüz", [[owner.id, "member"]]);
  const membership = w.workos.events.length - 1;
  await assert.rejects(w.api.mirror.apply(event(membership)), /role member is not one of ours/);
  const [recorded] = await w.api
    .sql`select 1 from workos_events where id = ${event(membership).id}`;
  assert.equal(recorded, undefined, "the event is not marked applied: WorkOS delivers it again");
  const [user] = await w.api.sql`select 1 from users where workos_id = ${owner.id}`;
  assert.equal(user, undefined, "nothing of it was written");
});

test("the pull applies what was not delivered, from where it stopped", async () => {
  const before = await w.api.sql<{ n: number }[]>`select count(*)::int as n from workos_events`;
  w.workos.signUp("pull@example.com", "Pul", null);
  // Everything not yet applied, the role-less membership refused again: the pull stops there.
  await assert.rejects(w.api.mirror.pull(), /role member is not one of ours/);
  const [row] = await w.api.sql<{ n: number }[]>`select count(*)::int as n from workos_events`;
  assert.ok((row?.n ?? 0) > (before[0]?.n ?? 0));
});

test("a person's own organization is made once, however many times it is asked for", async () => {
  const person = w.workos.signUp("once@example.com", "Bir", "Kez");
  await w.api.mirror.apply(event(w.workos.events.length - 1));
  const made = await Promise.all(
    [1, 2, 3, 4].map(() => ensureWorkspace(w.api.store, w.api.workos, w.api.mirror, person.id)),
  );
  assert.deepEqual(
    made.filter((m) => m),
    [true],
  );
  const orgs = [...w.workos.organizations.values()].filter(
    (o) => o.external_id === `personal-${person.id}`,
  );
  assert.equal(orgs.length, 1);
});
