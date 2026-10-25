import { WS_URL } from '$app/env/public';
import { auth } from './auth.svelte.ts';
import { showError } from './toast.svelte.ts';
import type { PlaybackInfo, PlayerCommand } from './types.ts';

const MIN_RECONNECT_DELAY_MS = 1000;
const MAX_RECONNECT_DELAY_MS = 30000;

function isPlaybackInfo(val: unknown): val is PlaybackInfo {
	const v = val as PlaybackInfo;
	return (
		v.album_name !== undefined &&
		v.artists !== undefined &&
		v.image_url !== undefined &&
		v.song_name !== undefined &&
		v.playlist_id !== undefined &&
		v.album_spotify_id !== undefined &&
		v.song_spotify_id !== undefined
	);
}

class Player {
	/** What's playing on the user's Spotify, or null if nothing is (or we're not connected) */
	playback = $state<PlaybackInfo | null>(null);

	/** Subscribe to playback updates, reconnecting with backoff. Returns a function to disconnect. */
	connect(token: string) {
		let socket: WebSocket | null = null;
		let reconnectTimeout: ReturnType<typeof setTimeout> | undefined;
		let attempt = 0;
		let stopped = false;

		const open = () => {
			socket = new WebSocket(`${WS_URL}/player`);

			socket.onopen = () => {
				attempt = 0;
				socket?.send(token);
			};

			socket.onmessage = (e) => this.#receive(e.data as string);

			socket.onclose = () => {
				if (stopped) {
					return;
				}

				this.playback = null;

				const delay = Math.min(MIN_RECONNECT_DELAY_MS * 2 ** attempt, MAX_RECONNECT_DELAY_MS);
				attempt += 1;
				reconnectTimeout = setTimeout(open, delay);
			};
		};

		open();

		return () => {
			stopped = true;
			clearTimeout(reconnectTimeout);
			socket?.close();
			this.playback = null;
		};
	}

	#receive(data: string) {
		if (!data) {
			this.playback = null;
			return;
		}

		const parsed: unknown = JSON.parse(data);
		if (parsed === null || isPlaybackInfo(parsed)) {
			this.playback = parsed;
		}
	}
}

export const player = new Player();

export async function sendPlayerCommand(command: PlayerCommand) {
	try {
		await auth.api?.sendPlayerCommand(command);
	} catch (e) {
		// TODO: The server doesn't say why a command failed. The usual cause is Spotify having no
		// active device, which is worth telling the user specifically.
		showError("Couldn't control playback. Is Spotify open and playing something?", e);
	}
}
