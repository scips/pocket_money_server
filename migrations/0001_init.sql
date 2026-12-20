-- Authoritative schema for pocket_money_server.
-- One source of truth (ADR-0004): all repositories map to these tables.

CREATE TABLE families (
    id          UUID PRIMARY KEY,
    name        TEXT NOT NULL CHECK (char_length(name) BETWEEN 1 AND 120),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE users (
    id            UUID PRIMARY KEY,
    family_id     UUID NOT NULL REFERENCES families(id) ON DELETE RESTRICT,
    email         TEXT NOT NULL UNIQUE CHECK (email = lower(btrim(email))),
    password_hash TEXT NOT NULL,
    role          TEXT NOT NULL CHECK (role IN ('parent', 'child')),
    display_name  TEXT NOT NULL CHECK (char_length(display_name) BETWEEN 1 AND 120),
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    version       BIGINT NOT NULL DEFAULT 1 CHECK (version > 0)
);

CREATE TABLE children (
    id           UUID PRIMARY KEY,
    family_id    UUID NOT NULL REFERENCES families(id) ON DELETE RESTRICT,
    display_name TEXT NOT NULL CHECK (char_length(display_name) BETWEEN 1 AND 120),
    avatar_url   TEXT,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    version      BIGINT NOT NULL DEFAULT 1 CHECK (version > 0)
);
CREATE INDEX children_family_idx ON children (family_id);

CREATE TABLE allowances (
    id           UUID PRIMARY KEY,
    child_id     UUID NOT NULL REFERENCES children(id) ON DELETE RESTRICT,
    amount_minor BIGINT NOT NULL CHECK (amount_minor >= 0),
    currency     CHAR(3) NOT NULL CHECK (currency = upper(btrim(currency))),
    cadence      TEXT NOT NULL CHECK (cadence IN ('weekly', 'monthly')),
    start_date   DATE NOT NULL,
    active       BOOLEAN NOT NULL DEFAULT TRUE,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    version      BIGINT NOT NULL DEFAULT 1 CHECK (version > 0)
);
CREATE INDEX allowances_child_idx ON allowances (child_id);
-- Exactly one active allowance per child (normative invariant).
CREATE UNIQUE INDEX allowances_one_active_per_child
    ON allowances (child_id) WHERE active = TRUE;

CREATE TABLE payouts (
    id           UUID PRIMARY KEY,
    child_id     UUID NOT NULL REFERENCES children(id) ON DELETE RESTRICT,
    amount_minor BIGINT NOT NULL CHECK (amount_minor > 0),
    currency     CHAR(3) NOT NULL CHECK (currency = upper(btrim(currency))),
    paid_at      TIMESTAMPTZ NOT NULL,
    note         TEXT CHECK (note IS NULL OR char_length(note) <= 500),
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX payouts_child_paid_at_idx ON payouts (child_id, paid_at);

-- Payouts are append-only: reject UPDATE and DELETE at the database boundary.
CREATE FUNCTION reject_payout_mutation() RETURNS trigger AS $$
BEGIN
    RAISE EXCEPTION 'payouts are append-only';
END;
$$ LANGUAGE plpgsql;
CREATE TRIGGER payouts_append_only
    BEFORE UPDATE OR DELETE ON payouts
    FOR EACH ROW EXECUTE FUNCTION reject_payout_mutation();

CREATE TABLE chores (
    id           UUID PRIMARY KEY,
    family_id    UUID NOT NULL REFERENCES families(id) ON DELETE RESTRICT,
    assignee_id  UUID NOT NULL REFERENCES children(id) ON DELETE RESTRICT,
    title        TEXT NOT NULL CHECK (char_length(title) BETWEEN 1 AND 200),
    description  TEXT,
    reward_minor BIGINT NOT NULL CHECK (reward_minor >= 0),
    currency     CHAR(3) NOT NULL CHECK (currency = upper(btrim(currency))),
    status       TEXT NOT NULL CHECK (status IN ('open', 'claimed', 'approved', 'paid')),
    due_date     DATE,
    reviewer_id  UUID REFERENCES users(id) ON DELETE SET NULL,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    version      BIGINT NOT NULL DEFAULT 1 CHECK (version > 0)
);
CREATE INDEX chores_family_idx ON chores (family_id);
CREATE INDEX chores_assignee_idx ON chores (assignee_id);

CREATE TABLE ledger_entries (
    id           UUID PRIMARY KEY,
    child_id     UUID NOT NULL REFERENCES children(id) ON DELETE RESTRICT,
    type         TEXT NOT NULL CHECK (type IN ('allowance', 'chore', 'adjustment')),
    amount_minor BIGINT NOT NULL,
    currency     CHAR(3) NOT NULL CHECK (currency = upper(btrim(currency))),
    reference_id UUID NOT NULL,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX ledger_child_created_idx ON ledger_entries (child_id, created_at);

CREATE TABLE refresh_tokens (
    id          UUID PRIMARY KEY,
    user_id     UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    token_hash  TEXT NOT NULL UNIQUE,
    expires_at  TIMESTAMPTZ NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    revoked_at  TIMESTAMPTZ
);
CREATE INDEX refresh_tokens_user_idx ON refresh_tokens (user_id);
