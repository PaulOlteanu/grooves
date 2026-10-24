ALTER TABLE "user" RENAME TO users;
ALTER TABLE playlist RENAME TO playlists;
ALTER TABLE "session" RENAME TO sessions;

ALTER TABLE playlists RENAME COLUMN owner_id TO user_id;

DROP INDEX IF EXISTS user_spotify_id;
DROP INDEX IF EXISTS playlist_owner_id;
DROP INDEX IF EXISTS session_token;

CREATE INDEX IF NOT EXISTS users_spotify_id ON users(spotify_id);
CREATE INDEX IF NOT EXISTS playlists_user_id ON playlists(user_id);
CREATE INDEX IF NOT EXISTS sessions_token ON sessions(token);
