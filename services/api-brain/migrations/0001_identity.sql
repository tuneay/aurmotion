-- Identity (A8.2, ADR 0080): WorkOS owns who a person is, which organizations exist and who is a
-- member with which role; these tables mirror it so every other table can join to a user and an
-- organization and row-level security can say who sees what (veri-mimarisi.md §0.7, §4, §5).
-- No token, password or secret is stored anywhere in this schema.
--
-- A WorkOS id never comes back once its object is deleted, so a deleted row stays as a tombstone
-- (`deleted_at`) with its personal data cleared: a late event can neither resurrect it nor bring
-- the data back. An event older than the row (`workos_updated_at`) changes nothing.
--
-- The credit ledger (A8.5, ADR 0010) hangs off `organizations`: one credit account per
-- organization. It is not opened here.

-- The role every request runs as once its user is known (`set local role atelier_app` and
-- `app.user_id`): it reads only what the user's memberships allow. Roles are cluster-wide, so
-- the role is created once and reused by every database of the cluster; two databases migrated
-- at once (the tests) race for it, and the loser finds it made.
do $$
begin
  create role atelier_app nologin;
exception
  when duplicate_object or unique_violation then null;
end
$$;
do $$
begin
  grant atelier_app to current_user;
exception
  when unique_violation then null;
end
$$;

create table organizations (
  id                uuid        primary key default gen_random_uuid(),
  workos_id         text        not null unique check (workos_id ~ '^org_[0-9A-Za-z]{1,64}$'),
  name              text,
  workos_updated_at timestamptz not null,
  created_at        timestamptz not null default now(),
  updated_at        timestamptz not null default now(),
  deleted_at        timestamptz,
  check ((deleted_at is null) = (name is not null))
);

create table users (
  id                uuid        primary key default gen_random_uuid(),
  workos_id         text        not null unique check (workos_id ~ '^user_[0-9A-Za-z]{1,64}$'),
  email             text,
  email_verified    boolean     not null default false,
  first_name        text,
  last_name         text,
  workos_updated_at timestamptz not null,
  created_at        timestamptz not null default now(),
  updated_at        timestamptz not null default now(),
  deleted_at        timestamptz,
  check ((deleted_at is null) = (email is not null)),
  check (deleted_at is null or (first_name is null and last_name is null))
);

-- Roles are WorkOS role slugs, configured in the WorkOS environment (urun-akisi.md §7).
create table memberships (
  id                uuid        primary key default gen_random_uuid(),
  workos_id         text        not null unique check (workos_id ~ '^om_[0-9A-Za-z]{1,64}$'),
  organization_id   uuid        not null references organizations (id),
  user_id           uuid        not null references users (id),
  role              text        not null check (role in ('owner', 'editor', 'commenter')),
  status            text        not null check (status in ('active', 'pending', 'inactive')),
  workos_updated_at timestamptz not null,
  created_at        timestamptz not null default now(),
  updated_at        timestamptz not null default now(),
  deleted_at        timestamptz
);
-- One live membership per person and organization; a re-invited person gets a new WorkOS id
-- beside the old tombstone.
create unique index memberships_one_live on memberships (organization_id, user_id)
  where deleted_at is null;
create index memberships_user on memberships (user_id) where deleted_at is null;
create index memberships_organization on memberships (organization_id) where deleted_at is null;

-- A WorkOS session as the API has seen it: which user, which organization, when it ended. Its
-- tokens stay with the client (the desktop keeps the refresh token in the keychain); an ended
-- session is refused even while its last access token has not yet expired.
create table sessions (
  workos_id         text        primary key check (workos_id ~ '^session_[0-9A-Za-z]{1,64}$'),
  user_id           uuid        not null references users (id),
  organization_id   uuid        references organizations (id),
  created_at        timestamptz not null default now(),
  last_seen_at      timestamptz not null default now(),
  ended_at          timestamptz
);
create index sessions_user on sessions (user_id);

-- Every WorkOS event applied, by its id: a webhook delivered twice, or the same event pulled
-- after it was pushed, is applied once. Only the ids and the time: the payload carries personal
-- data and is not kept.
create table workos_events (
  id                text        primary key check (id ~ '^event_[0-9A-Za-z]{1,64}$'),
  event             text        not null,
  object_id         text        not null,
  occurred_at       timestamptz not null,
  applied_at        timestamptz not null default now()
);

-- Row-level security. The tables' owner (the migration's user, which the webhook and the
-- system path use) is not subject to it; `atelier_app` is.
create function current_member() returns uuid
  language sql stable
  as $$ select nullif(current_setting('app.user_id', true), '')::uuid $$;

-- The organizations the current user is an active member of. Security definer, so the
-- memberships policy can ask it without asking itself.
create function member_organizations() returns setof uuid
  language sql stable security definer
  set search_path = pg_catalog, public
  as $$
    select organization_id from public.memberships
    where user_id = public.current_member() and status = 'active' and deleted_at is null
  $$;
revoke execute on function member_organizations() from public;
grant execute on function member_organizations() to atelier_app;

alter table organizations enable row level security;
alter table users enable row level security;
alter table memberships enable row level security;
alter table sessions enable row level security;
alter table workos_events enable row level security;

create policy organizations_of_member on organizations for select to atelier_app
  using (deleted_at is null and id in (select member_organizations()));

create policy memberships_of_member on memberships for select to atelier_app
  using (deleted_at is null and organization_id in (select member_organizations()));

create policy users_self_or_teammate on users for select to atelier_app
  using (
    deleted_at is null
    and (
      id = current_member()
      or id in (select user_id from memberships)
    )
  );

create policy sessions_own on sessions for select to atelier_app
  using (user_id = current_member());
create policy sessions_end_own on sessions for update to atelier_app
  using (user_id = current_member())
  with check (user_id = current_member());

grant select on organizations, users, memberships, sessions to atelier_app;
grant update (ended_at) on sessions to atelier_app;
