import createClient, { type Client } from 'openapi-fetch';
import { API_URL } from '$app/env/public';
import type { components, paths } from './api/schema';
import type { Playlist, PlayerCommand } from './types.ts';

export class ApiError extends Error {
	constructor(
		public status: number,
		message: string
	) {
		super(message);
	}
}

type ErrorResponse = components['schemas']['ErrorResponse'];

// Throw on non-2xx responses so failed requests surface as errors
function unwrap<T>({
	data,
	error,
	response
}: {
	data?: T;
	error?: ErrorResponse;
	response: Response;
}): T {
	if (!response.ok) {
		throw new ApiError(
			response.status,
			error?.message ?? `${response.url} failed with ${response.status} ${response.statusText}`
		);
	}

	return data as T;
}

/** Exchange a Spotify authorization code for a session token */
export async function login(code: string) {
	const client = createClient<paths>({ baseUrl: API_URL });
	const { token } = unwrap(await client.POST('/auth', { body: { code } }));
	return token;
}

export class ApiClient {
	client: Client<paths>;

	constructor(token: string, onUnauthorized: () => void) {
		this.client = createClient<paths>({
			baseUrl: API_URL,
			headers: { Authorization: `Bearer ${token}` }
		});

		this.client.use({
			onResponse({ response }) {
				if (response.status === 401) {
					onUnauthorized();
				}
			}
		});
	}

	async logout() {
		unwrap(await this.client.DELETE('/auth'));
	}

	async getPlaylists() {
		return unwrap(await this.client.GET('/playlists'));
	}

	async createPlaylist(name: string) {
		return unwrap(await this.client.POST('/playlists', { body: { name, albums: [] } }));
	}

	async getPlaylist(playlistId: number) {
		return unwrap(
			await this.client.GET('/playlists/{playlist_id}', {
				params: { path: { playlist_id: playlistId } }
			})
		);
	}

	async updatePlaylist(playlist: Playlist) {
		return unwrap(
			await this.client.PUT('/playlists/{playlist_id}', {
				params: { path: { playlist_id: playlist.id } },
				body: playlist
			})
		);
	}

	async duplicatePlaylist(playlistId: number) {
		return unwrap(
			await this.client.POST('/playlists/{playlist_id}/duplicate', {
				params: { path: { playlist_id: playlistId } }
			})
		);
	}

	async deletePlaylist(playlistId: number) {
		unwrap(
			await this.client.DELETE('/playlists/{playlist_id}', {
				params: { path: { playlist_id: playlistId } }
			})
		);
	}

	async search(query: string) {
		return unwrap(await this.client.GET('/spotify/search', { params: { query: { q: query } } }));
	}

	async getAlbum(albumId: string) {
		return unwrap(
			await this.client.GET('/spotify/album/{album_id}', {
				params: { path: { album_id: albumId } }
			})
		);
	}

	async sendPlayerCommand(command: PlayerCommand) {
		unwrap(await this.client.POST('/player/command', { body: command }));
	}
}
