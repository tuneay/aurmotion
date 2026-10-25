// The identity tables (ADR 0080, migrations/0001_identity.sql): the mirror's writes, the
// session records, and `/me`, which runs as `atelier_app` under row-level security so the
// database itself says what the person may see. The system's writes (the mirror, the sessions)
// run as the tables' owner.
//
// A write never goes back in time: an object older than its row (`workos_updated_at`) changes
// nothing, and a tombstone stays a tombstone.

import type { Sql, TransactionSql } from "postgres";
import type { WorkosEvent, WorkosMembership, WorkosOrganization, WorkosUser } from "./workos.ts";

/** A connection or a transaction: what the tagged queries run on. */
export type Db = Sql | TransactionSql;

/** The roles a membership may have (urun-akisi.md §7). */
export const ROLES = ["owner", "editor", "commenter"] as const;
export type Role = (typeof ROLES)[number];

/** Whether `role` is one of ours. */
export function isRole(role: string): role is Role {
  return (ROLES as readonly string[]).includes(role);
}

/** A mirrored row's identity. */
export interface Row {
  readonly id: string;
  readonly deleted: boolean;
}

/** The person as the mirror has them. */
export interface UserRow extends Row {
  readonly email: string | null;
  readonly firstName: string | null;
  readonly lastName: string | null;
}

/** An organization the person acts for, with their role in it. */
export interface MemberOf {
  readonly id: string;
  readonly workosId: string;
  readonly role: Role;
}

/** `GET /me` (the desktop's contract: test/api/me.json). */
export interface Me {
  readonly user: { readonly id: string; readonly email: string; readonly name: string };
  readonly organization: MeOrganization | null;
  readonly organizations: readonly MeOrganization[];
}

/** An organization in {@link Me}. */
export interface MeOrganization {
  readonly id: string;
  readonly workos_id: string;
  readonly name: string;
  readonly role: Role;
}

/** The display name: given and family name, or the email when there is none. */
export function displayName(first: string | null, last: string | null, email: string): string {
  const name = [first, last].filter((p): p is string => p !== null && p.trim() !== "").join(" ");
  return name === "" ? email : name;
}

export class IdentityStore {
  readonly sql: Sql;

  constructor(sql: Sql) {
    this.sql = sql;
  }

  /** Mirrors a user; returns its row. */
  async applyUser(db: Db, u: WorkosUser): Promise<UserRow> {
    await db`
      insert into users (workos_id, email, email_verified, first_name, last_name, workos_updated_at)
      values (${u.id}, ${u.email}, ${u.email_verified}, ${u.first_name}, ${u.last_name},
              ${u.updated_at}::timestamptz)
      on conflict (workos_id) do update set
        email = excluded.email,
        email_verified = excluded.email_verified,
        first_name = excluded.first_name,
        last_name = excluded.last_name,
        workos_updated_at = excluded.workos_updated_at,
        updated_at = now()
      where users.deleted_at is null and users.workos_updated_at < excluded.workos_updated_at`;
    const row = await this.user(db, u.id);
    if (row === undefined) throw new Error("the user row vanished");
    return row;
  }

  /** A deleted user: personal data cleared, memberships ended, sessions ended. */
  async tombstoneUser(db: Db, workosId: string, at: string): Promise<void> {
    const [row] = await db<{ id: string }[]>`
      insert into users (workos_id, email, email_verified, first_name, last_name,
                         workos_updated_at, deleted_at)
      values (${workosId}, null, false, null, null, ${at}::timestamptz, now())
      on conflict (workos_id) do update set
        email = null, email_verified = false, first_name = null, last_name = null,
        deleted_at = coalesce(users.deleted_at, now()),
        workos_updated_at = greatest(users.workos_updated_at, excluded.workos_updated_at),
        updated_at = now()
      returning id`;
    if (row === undefined) return;
    await db`
      update memberships set deleted_at = now(), updated_at = now()
      where user_id = ${row.id} and deleted_at is null`;
    await db`update sessions set ended_at = now() where user_id = ${row.id} and ended_at is null`;
  }

  /** The mirrored user, if any. */
  async user(db: Db, workosId: string): Promise<UserRow | undefined> {
    const [row] = await db<
      {
        id: string;
        deleted: boolean;
        email: string | null;
        first_name: string | null;
        last_name: string | null;
      }[]
    >`
      select id, deleted_at is not null as deleted, email, first_name, last_name
      from users where workos_id = ${workosId}`;
    return row === undefined
      ? undefined
      : {
          id: row.id,
          deleted: row.deleted,
          email: row.email,
          firstName: row.first_name,
          lastName: row.last_name,
        };
  }

  /** Mirrors an organization; returns its row. */
  async applyOrganization(db: Db, o: WorkosOrganization): Promise<Row> {
    await db`
      insert into organizations (workos_id, name, workos_updated_at)
      values (${o.id}, ${o.name}, ${o.updated_at}::timestamptz)
      on conflict (workos_id) do update set
        name = excluded.name,
        workos_updated_at = excluded.workos_updated_at,
        updated_at = now()
      where organizations.deleted_at is null
        and organizations.workos_updated_at < excluded.workos_updated_at`;
    const row = await this.organization(db, o.id);
    if (row === undefined) throw new Error("the organization row vanished");
    return row;
  }

  /** A deleted organization: its name cleared, its memberships ended. */
  async tombstoneOrganization(db: Db, workosId: string, at: string): Promise<void> {
    const [row] = await db<{ id: string }[]>`
      insert into organizations (workos_id, name, workos_updated_at, deleted_at)
      values (${workosId}, null, ${at}::timestamptz, now())
      on conflict (workos_id) do update set
        name = null,
        deleted_at = coalesce(organizations.deleted_at, now()),
        workos_updated_at = greatest(organizations.workos_updated_at, excluded.workos_updated_at),
        updated_at = now()
      returning id`;
    if (row === undefined) return;
    await db`
      update memberships set deleted_at = now(), updated_at = now()
      where organization_id = ${row.id} and deleted_at is null`;
  }

  /** The mirrored organization, if any. */
  async organization(db: Db, workosId: string): Promise<Row | undefined> {
    const [row] = await db<{ id: string; deleted: boolean }[]>`
      select id, deleted_at is not null as deleted from organizations
      where workos_id = ${workosId}`;
    return row;
  }

  /** Mirrors a membership between rows that exist. */
  async applyMembership(db: Db, m: WorkosMembership, userId: string, orgId: string): Promise<void> {
    if (!isRole(m.role)) throw new Error(`membership ${m.id}: role ${m.role} is not one of ours`);
    await db`
      insert into memberships (workos_id, organization_id, user_id, role, status, workos_updated_at)
      values (${m.id}, ${orgId}, ${userId}, ${m.role}, ${m.status}, ${m.updated_at}::timestamptz)
      on conflict (workos_id) do update set
        role = excluded.role,
        status = excluded.status,
        workos_updated_at = excluded.workos_updated_at,
        updated_at = now()
      where memberships.deleted_at is null
        and memberships.workos_updated_at < excluded.workos_updated_at`;
  }

  /** A deleted membership, kept as a tombstone so a late event cannot bring it back. */
  async tombstoneMembership(
    db: Db,
    m: WorkosMembership,
    userId: string,
    orgId: string,
  ): Promise<void> {
    const role = isRole(m.role) ? m.role : "commenter";
    await db`
      insert into memberships (workos_id, organization_id, user_id, role, status,
                               workos_updated_at, deleted_at)
      values (${m.id}, ${orgId}, ${userId}, ${role}, ${m.status}, ${m.updated_at}::timestamptz,
              now())
      on conflict (workos_id) do update set
        deleted_at = coalesce(memberships.deleted_at, now()),
        workos_updated_at = greatest(memberships.workos_updated_at, excluded.workos_updated_at),
        updated_at = now()`;
  }

  /** How many organizations the user is an active member of. */
  async activeMemberships(db: Db, userId: string): Promise<number> {
    const [row] = await db<{ n: number }[]>`
      select count(*)::int as n from memberships
      where user_id = ${userId} and status = 'active' and deleted_at is null`;
    return row?.n ?? 0;
  }

  /** The user's active membership in the organization WorkOS calls `workosOrgId`. */
  async memberOf(db: Db, userId: string, workosOrgId: string): Promise<MemberOf | undefined> {
    const [row] = await db<{ id: string; role: string }[]>`
      select o.id, m.role from memberships m join organizations o on o.id = m.organization_id
      where m.user_id = ${userId} and o.workos_id = ${workosOrgId}
        and m.status = 'active' and m.deleted_at is null and o.deleted_at is null`;
    if (row === undefined || !isRole(row.role)) return undefined;
    return { id: row.id, workosId: workosOrgId, role: row.role };
  }

  /**
   * Records an event before it is applied, in the same transaction: `false` if it was already
   * applied (a second delivery, or pulled after it was pushed).
   */
  async recordEvent(db: Db, e: WorkosEvent, objectId: string): Promise<boolean> {
    const rows = await db`
      insert into workos_events (id, event, object_id, occurred_at)
      values (${e.id}, ${e.event}, ${objectId}, ${e.created_at}::timestamptz)
      on conflict (id) do nothing
      returning id`;
    return rows.length === 1;
  }

  /** The newest event applied: where the Events API pull goes on from. */
  async lastEventId(db: Db): Promise<string | undefined> {
    const [row] = await db<{ id: string }[]>`
      select id from workos_events order by occurred_at desc, id desc limit 1`;
    return row?.id;
  }

  /**
   * The session a verified token names, recorded on first sight (its last use refreshed at
   * most once a minute); `ended` if it was signed out or revoked.
   */
  async touchSession(
    workosSessionId: string,
    userId: string,
    orgId: string | undefined,
  ): Promise<{ readonly ended: boolean; readonly owner: string }> {
    await this.sql`
      insert into sessions (workos_id, user_id, organization_id)
      values (${workosSessionId}, ${userId}, ${orgId ?? null})
      on conflict (workos_id) do update set
        last_seen_at = now(),
        organization_id = excluded.organization_id
      where sessions.ended_at is null
        and (sessions.last_seen_at < now() - interval '1 minute'
             or sessions.organization_id is distinct from excluded.organization_id)`;
    const [row] = await this.sql<{ ended: boolean; user_id: string }[]>`
      select ended_at is not null as ended, user_id from sessions
      where workos_id = ${workosSessionId}`;
    if (row === undefined) throw new Error("the session row vanished");
    return { ended: row.ended, owner: row.user_id };
  }

  /** Ends a session by its WorkOS id (sign out, or WorkOS revoked it). */
  async endSession(db: Db, workosSessionId: string): Promise<void> {
    await db`
      update sessions set ended_at = now()
      where workos_id = ${workosSessionId} and ended_at is null`;
  }

  /** Runs `f` as the person: `atelier_app`, with `app.user_id`, in one transaction. */
  async asMember<T>(userId: string, f: (tx: TransactionSql) => Promise<T>): Promise<T> {
    const result = await this.sql.begin(async (tx) => {
      await tx`set local role atelier_app`;
      await tx`select set_config('app.user_id', ${userId}, true)`;
      return await f(tx);
    });
    return result as T;
  }

  /** `GET /me`, read under row-level security. */
  async me(userId: string, current: MemberOf | undefined): Promise<Me> {
    return await this.asMember(userId, async (tx) => {
      const [user] = await tx<
        { id: string; email: string; first_name: string | null; last_name: string | null }[]
      >`select id, email, first_name, last_name from users where id = current_member()`;
      if (user === undefined) throw new Error("the person cannot see themselves");
      const rows = await tx<{ id: string; workos_id: string; name: string; role: string }[]>`
        select o.id, o.workos_id, o.name, m.role
        from memberships m join organizations o on o.id = m.organization_id
        where m.user_id = current_member() and m.status = 'active'
        order by o.created_at, o.id`;
      const organizations = rows
        .filter((r) => isRole(r.role))
        .map((r) => ({ id: r.id, workos_id: r.workos_id, name: r.name, role: r.role as Role }));
      return {
        user: {
          id: user.id,
          email: user.email,
          name: displayName(user.first_name, user.last_name, user.email),
        },
        organization: organizations.find((o) => o.id === current?.id) ?? null,
        organizations,
      };
    });
  }
}
