-- Single owner of the data (constitution, principle VI). Seeded with id = 1.
CREATE TABLE owners (
    id INTEGER PRIMARY KEY,
    created_at TEXT NOT NULL
);

INSERT INTO owners (id, created_at) VALUES (1, strftime('%Y-%m-%dT%H:%M:%SZ', 'now'));
