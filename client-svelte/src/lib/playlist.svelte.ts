import { invalidate } from '$app/navigation';
import { ApiError, type ApiClient } from './api.ts';
import { showError } from './toast.svelte.ts';
import type { Album, Playlist } from './types.ts';

/**
 * Edits a playlist optimistically. Changes show immediately and are saved in the background.
 *
 * Every save PUTs the whole playlist, so only one request is in flight at a time and it always
 * carries the latest state; otherwise responses could arrive out of order and an older
 * playlist would overwrite a newer one. If a save fails, the playlist rolls back to the last
 * state the server accepted.
 */
export class PlaylistEditor {
	playlist = $state() as Playlist;

	#api: ApiClient;
	#saved: Playlist;
	#saving = false;
	#dirty = false;

	constructor(playlist: Playlist, api: ApiClient) {
		this.playlist = playlist;
		this.#saved = playlist;
		this.#api = api;
	}

	rename(name: string) {
		this.#update({ ...this.playlist, name });
	}

	addAlbum(album: Album) {
		// The server rejects a playlist with the same album twice
		if (this.playlist.albums.some((a) => a.spotify_id === album.spotify_id)) {
			return;
		}

		this.#update({ ...this.playlist, albums: [...this.playlist.albums, album] });
	}

	removeAlbum(albumIndex: number) {
		this.#update({
			...this.playlist,
			albums: this.playlist.albums.filter((_, i) => i !== albumIndex)
		});
	}

	removeSong(albumIndex: number, songIndex: number) {
		this.#update({
			...this.playlist,
			albums: this.playlist.albums.map((album, i) =>
				i === albumIndex
					? { ...album, songs: album.songs.filter((_, j) => j !== songIndex) }
					: album
			)
		});
	}

	#update(playlist: Playlist) {
		this.playlist = playlist;
		this.#dirty = true;
		void this.#save();
	}

	async #save() {
		if (this.#saving) {
			return;
		}

		this.#saving = true;

		while (this.#dirty) {
			this.#dirty = false;
			const sending = $state.snapshot(this.playlist);

			// TODO: A save still in flight when the playlist is deleted fails with a 404 and shows a
			// misleading "couldn't save" error
			try {
				await this.#api.updatePlaylist(sending);
			} catch (e) {
				this.playlist = this.#saved;
				this.#dirty = false;
				showError(
					e instanceof ApiError && e.status === 400
						? "Couldn't save: a playlist can't have the same album twice"
						: "Couldn't save your changes to the playlist",
					e
				);
				break;
			}

			// The playlist rail shows names
			if (sending.name !== this.#saved.name) {
				void invalidate('app:playlists');
			}

			this.#saved = sending;
		}

		this.#saving = false;
	}
}
