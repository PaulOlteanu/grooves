DROP INDEX IF EXISTS users_spotify_id;

CREATE UNIQUE INDEX users_spotify_id ON users(spotify_id);
