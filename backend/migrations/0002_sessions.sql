-- Session store of tower-sessions-sqlx-store (same schema as its `migrate()`).
CREATE TABLE tower_sessions (
    id TEXT PRIMARY KEY NOT NULL,
    data BLOB NOT NULL,
    expiry_date INTEGER NOT NULL
);
