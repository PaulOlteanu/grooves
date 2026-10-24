DROP INDEX IF EXISTS sessions_token;
DROP TABLE sessions;

CREATE TABLE sessions(
    id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    user_id INTEGER NOT NULL REFERENCES users(id),
    token_hash BLOB NOT NULL
);

CREATE UNIQUE INDEX sessions_token_hash ON sessions(token_hash);
