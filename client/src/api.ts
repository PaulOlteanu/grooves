import createClient, { Client } from "openapi-fetch";
import type { components, paths } from "./api/schema";
import { ApiToken, Playlist, PlayerCommand } from "./types";

export type ApiError = {
  message: string;
};

export function isApiError(x: unknown): x is ApiError {
  return (x as ApiError).message !== undefined;
}

export type ApiResponse<T> = T | ApiError;

type ErrorResponse = components["schemas"]["ErrorResponse"];

// Throw on non-2xx responses so callers (and react-query) see failed requests
// as errors, like axios did
function unwrap<T>({
  data,
  error,
  response,
}: {
  data?: T;
  error?: ErrorResponse;
  response: Response;
}): T {
  if (!response.ok) {
    throw new Error(
      error?.message ??
        `${response.url} failed with ${response.status} ${response.statusText}`,
    );
  }

  return data as T;
}

/** Exchange a Spotify authorization code for a session token */
export async function login(code: string) {
  const client = createClient<paths>({ baseUrl: import.meta.env.VITE_API_URL });
  const { token } = unwrap(await client.POST("/auth", { body: { code } }));
  return token;
}

export default class ApiClient {
  client: Client<paths>;

  constructor(token: ApiToken) {
    this.client = createClient<paths>({
      baseUrl: import.meta.env.VITE_API_URL,
      headers: {
        Authorization: `Bearer ${token}`,
      },
    });
  }

  async getPlaylists() {
    return unwrap(await this.client.GET("/playlists"));
  }

  // TODO: Make this take a playlist
  async createPlaylist(name: string) {
    return unwrap(
      await this.client.POST("/playlists", { body: { name, albums: [] } }),
    );
  }

  async getPlaylist(playlistId: number) {
    return unwrap(
      await this.client.GET("/playlists/{playlist_id}", {
        params: { path: { playlist_id: playlistId } },
      }),
    );
  }

  async updatePlaylist(playlist: Playlist) {
    return unwrap(
      await this.client.PUT("/playlists/{playlist_id}", {
        params: { path: { playlist_id: playlist.id } },
        body: playlist,
      }),
    );
  }

  async deletePlaylist(playlistId: number) {
    unwrap(
      await this.client.DELETE("/playlists/{playlist_id}", {
        params: { path: { playlist_id: playlistId } },
      }),
    );
  }

  async search(query: string) {
    return unwrap(
      await this.client.GET("/spotify/search", {
        params: { query: { q: query } },
      }),
    );
  }

  async getAlbum(albumId: string) {
    return unwrap(
      await this.client.GET("/spotify/album/{album_id}", {
        params: { path: { album_id: albumId } },
      }),
    );
  }

  async sendPlayerCommand(command: PlayerCommand) {
    unwrap(
      await this.client.POST("/player/command", { body: command }),
    );
  }
}
