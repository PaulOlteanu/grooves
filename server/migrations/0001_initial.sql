CREATE TABLE IF NOT EXISTS "user"(
    id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    spotify_id TEXT NOT NULL,
    token TEXT
);

CREATE INDEX IF NOT EXISTS user_spotify_id ON "user"(spotify_id);

CREATE TABLE IF NOT EXISTS playlist(
    id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    name TEXT NOT NULL,
    owner_id INTEGER NOT NULL REFERENCES "user"(id),
    albums TEXT NOT NULL DEFAULT '[]'
);

CREATE INDEX IF NOT EXISTS playlist_owner_id ON playlist(owner_id);

CREATE TABLE IF NOT EXISTS "session"(
    id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    user_id INTEGER NOT NULL REFERENCES "user"(id),
    token TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS session_token ON "session"(token);
