// The mirror (ADR 0080): WorkOS's users, organizations and memberships into Postgres. Events
// come by webhook in production and by the Events API pull in development and for catching up
// (the same ids, the same handler); either way each is applied once, in one transaction with
// its record, so a failure leaves nothing half-written and WorkOS delivers it again. Order is
// not guaranteed: a membership whose user or organization the mirror has not seen fetches them
// from WorkOS first (a 404 there is a deletion, kept as a tombstone), and an object older than
// its row changes nothing.

import type { Log } from "../api/log.ts";
import { type Db, type IdentityStore, isRole, type Row, type UserRow } from "./store.ts";
import {
  readMembership,
  readOrganization,
  readUser,
  type Workos,
  type WorkosEvent,
  type WorkosMembership,
} from "./workos.ts";

/** What applying an event did. */
export type Applied = "applied" | "duplicate" | "ignored";

export class Mirror {
  readonly #store: IdentityStore;
  readonly #workos: Workos;
  readonly #log: Log;

  constructor(store: IdentityStore, workos: Workos, log: Log) {
    this.#store = store;
    this.#workos = workos;
    this.#log = log;
  }

  /** Applies one event, once. */
  async apply(event: WorkosEvent): Promise<Applied> {
    const objectId = typeof event.data["id"] === "string" ? event.data["id"] : "";
    const result = await this.#store.sql.begin(async (tx): Promise<Applied> => {
      if (!(await this.#store.recordEvent(tx, event, objectId))) return "duplicate";
      const updated =
        typeof event.data["updated_at"] === "string" ? event.data["updated_at"] : event.created_at;
      switch (event.event) {
        case "user.created":
        case "user.updated":
          await this.#store.applyUser(tx, readUser(event.data));
          return "applied";
        case "user.deleted":
          await this.#store.tombstoneUser(tx, objectId, updated);
          return "applied";
        case "organization.created":
        case "organization.updated":
          await this.#store.applyOrganization(tx, readOrganization(event.data));
          return "applied";
        case "organization.deleted":
          await this.#store.tombstoneOrganization(tx, objectId, updated);
          return "applied";
        case "organization_membership.created":
        case "organization_membership.updated":
          await this.membership(tx, readMembership(event.data));
          return "applied";
        case "organization_membership.deleted":
          await this.membership(tx, readMembership(event.data), true);
          return "applied";
        case "session.revoked":
          await this.#store.endSession(tx, objectId);
          return "applied";
        default:
          return "ignored";
      }
    });
    this.#log.info("workos_event", { id: event.id, event: event.event, result });
    return result;
  }

  /** The user's row, fetched from WorkOS if the mirror has not seen them yet. */
  async user(db: Db, workosId: string): Promise<UserRow> {
    const known = await this.#store.user(db, workosId);
    if (known !== undefined) return known;
    const fetched = await this.#workos.user(workosId);
    if (fetched !== undefined) return await this.#store.applyUser(db, fetched);
    await this.#store.tombstoneUser(db, workosId, new Date().toISOString());
    const tomb = await this.#store.user(db, workosId);
    if (tomb === undefined) throw new Error("the user tombstone vanished");
    return tomb;
  }

  /** The organization's row, fetched from WorkOS if the mirror has not seen it yet. */
  async organization(db: Db, workosId: string): Promise<Row> {
    const known = await this.#store.organization(db, workosId);
    if (known !== undefined) return known;
    const fetched = await this.#workos.organization(workosId);
    if (fetched !== undefined) return await this.#store.applyOrganization(db, fetched);
    await this.#store.tombstoneOrganization(db, workosId, new Date().toISOString());
    const tomb = await this.#store.organization(db, workosId);
    if (tomb === undefined) throw new Error("the organization tombstone vanished");
    return tomb;
  }

  /** Mirrors a membership (or its deletion), its user and organization first. */
  async membership(db: Db, m: WorkosMembership, deleted = false): Promise<void> {
    const user = await this.user(db, m.user_id);
    const org = await this.organization(db, m.organization_id);
    if (deleted || user.deleted || org.deleted) {
      await this.#store.tombstoneMembership(db, m, user.id, org.id);
    } else {
      await this.#store.applyMembership(db, m, user.id, org.id);
    }
  }

  /**
   * Catches the user up with WorkOS now, without waiting for events: their row and every
   * membership. For a token that names an organization the mirror does not know them in.
   */
  async catchUp(workosUserId: string): Promise<void> {
    const memberships = await this.#workos.memberships(workosUserId);
    await this.#store.sql.begin(async (tx) => {
      await this.user(tx, workosUserId);
      for (const m of memberships) {
        if (isRole(m.role)) await this.membership(tx, m);
      }
    });
  }

  /**
   * Pulls the events after the last one applied and applies them (development, where WorkOS
   * cannot reach a webhook, and catching up after downtime). Returns how many were applied.
   */
  async pull(): Promise<number> {
    let after = await this.#store.lastEventId(this.#store.sql);
    let applied = 0;
    for (;;) {
      const page = await this.#workos.events(after);
      for (const event of page.data) {
        if ((await this.apply(event)) === "applied") applied += 1;
      }
      if (page.data.length === 0 || page.after === undefined) return applied;
      after = page.after;
    }
  }
}
