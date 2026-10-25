// Everyone works in an organization (veri-mimarisi.md §0.7): credits, projects and brands belong
// to one. A person who signs up with no invitation gets their own, with them as its owner
// (ADR 0080). WorkOS does not create it during sign up, so the service does, once: on the
// `user.created` event, on the web callback and on the first `GET /me`, whichever comes first.
//
// Once means across processes too: an advisory lock per person serializes this service's own
// attempts, and the organization's WorkOS `external_id` (`personal-<user id>`) makes a second
// attempt find the first one's organization instead of creating another (WorkOS does not
// deduplicate organization creation by idempotency key).

import { ApiError } from "../api/errors.ts";
import type { Mirror } from "./mirror.ts";
import { displayName, type IdentityStore, isRole } from "./store.ts";
import { type Workos, WorkosError } from "./workos.ts";

/** The WorkOS `external_id` of a person's own organization. */
export function personalExternalId(workosUserId: string): string {
  return `personal-${workosUserId}`;
}

/** Makes sure the person is an active member of some organization; returns whether it made one. */
export async function ensureWorkspace(
  store: IdentityStore,
  workos: Workos,
  mirror: Mirror,
  workosUserId: string,
): Promise<boolean> {
  return await store.sql.begin(async (tx) => {
    await tx`select pg_advisory_xact_lock(hashtextextended(${`workspace:${workosUserId}`}, 0))`;
    const user = await mirror.user(tx, workosUserId);
    if (user.deleted || user.email === null) return false;
    if ((await store.activeMemberships(tx, user.id)) > 0) return false;
    // WorkOS may know memberships the mirror has not heard of yet (an invitation accepted). One
    // with a role that is not ours is the webhook's to refuse, not this person's sign in.
    const known = (await workos.memberships(workosUserId)).filter((m) => isRole(m.role));
    for (const m of known) await mirror.membership(tx, m);
    if (known.some((m) => m.status === "active")) return false;
    const externalId = personalExternalId(workosUserId);
    let org = await workos.organizationByExternalId(externalId);
    if (org === undefined) {
      try {
        org = await workos.createOrganization(
          displayName(user.firstName, user.lastName, user.email),
          externalId,
        );
      } catch (e) {
        // Another process created it between the look and the create.
        org = e instanceof WorkosError ? await workos.organizationByExternalId(externalId) : org;
        if (org === undefined) throw e;
      }
    }
    await store.applyOrganization(tx, org);
    let membership = (await workos.memberships(workosUserId)).find(
      (m) => m.organization_id === org.id,
    );
    if (membership === undefined) {
      try {
        membership = await workos.createMembership(workosUserId, org.id, "owner");
      } catch (e) {
        if (!(e instanceof WorkosError)) throw e;
        membership = (await workos.memberships(workosUserId)).find(
          (m) => m.organization_id === org.id,
        );
        if (membership === undefined) throw e;
      }
    }
    if (membership.role !== "owner") {
      throw new ApiError("internal", `personal organization ${org.id}: role ${membership.role}`);
    }
    await mirror.membership(tx, membership);
    return true;
  });
}
