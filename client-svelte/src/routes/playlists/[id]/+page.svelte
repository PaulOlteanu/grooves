<script lang="ts">
	import { goto, invalidate } from '$app/navigation';
	import { page } from '$app/state';
	import { resolve } from '$app/paths';
	import { untrack } from 'svelte';
	import { SvelteSet } from 'svelte/reactivity';
	import AddLine from '~icons/ri/add-line';
	import ArrowLeftLine from '~icons/ri/arrow-left-line';
	import DeleteBinLine from '~icons/ri/delete-bin-line';
	import FileCopyLine from '~icons/ri/file-copy-line';
	import PlayFill from '~icons/ri/play-fill';
	import AlbumRow from '#lib/components/AlbumRow.svelte';
	import Button from '#lib/components/Button.svelte';
	import SearchPanel from '#lib/components/SearchPanel.svelte';
	import { auth } from '#lib/auth.svelte.ts';
	import { player, sendPlayerCommand } from '#lib/player.svelte.ts';
	import { PlaylistEditor } from '#lib/playlist.svelte.ts';
	import { showError } from '#lib/toast.svelte.ts';
	import type { Album } from '#lib/types.ts';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	// Created once: the page remounts for each playlist (see the {#key} in the layout), and from
	// here on the editor owns the playlist. Refreshing the rail's data hands this page a new `data`,
	// which must not reset unsaved edits. The load redirects home when signed out, so there's
	// always an API client.
	const editor = untrack(() => new PlaylistEditor(data.playlist, auth.api!));
	const playlist = $derived(editor.playlist);
	const trackCount = $derived(playlist.albums.reduce((n, a) => n + a.songs.length, 0));

	// Keyed by Spotify album ID, which is unique within a playlist (the server rejects duplicates)
	const expanded = new SvelteSet<string>();

	// New playlists open with their name ready to edit
	let renaming = $state(page.state.renaming ?? false);
	let confirmingDelete = $state(false);
	let deleting = $state(false);
	let duplicating = $state(false);
	let searching = $state(false);

	function toggle(id: string) {
		if (expanded.has(id)) {
			expanded.delete(id);
		} else {
			expanded.add(id);
		}
	}

	// Albums are unique within a playlist, so the playlist and album IDs pin down the row
	function playingSongId(album: Album) {
		const playback = player.playback;
		return playback?.playlist_id === playlist.id && playback.album_spotify_id === album.spotify_id
			? playback.song_spotify_id
			: null;
	}

	function finishRename(e: Event) {
		const name = (e.currentTarget as HTMLInputElement).value.trim();
		if (name && name !== playlist.name) {
			editor.rename(name);
		}
		renaming = false;
	}

	async function deletePlaylist() {
		deleting = true;
		try {
			await auth.api!.deletePlaylist(playlist.id);
			await invalidate('app:playlists');
			await goto(resolve('/playlists'));
		} catch (e) {
			showError("Couldn't delete the playlist", e);
			deleting = false;
		}
	}

	async function duplicatePlaylist() {
		duplicating = true;
		try {
			// TODO: The server copies the last saved playlist, so an edit still being saved is left
			// out of the copy
			const copy = await auth.api!.duplicatePlaylist(playlist.id);
			await invalidate('app:playlists');
			await goto(resolve('/playlists/[id]', { id: String(copy.id) }), {
				state: { renaming: true }
			});
		} catch (e) {
			showError("Couldn't duplicate the playlist", e);
		} finally {
			duplicating = false;
		}
	}

	const quiet = 'text-sm text-muted transition-colors hover:text-text';
</script>

<div class="flex h-full">
	<div class="min-w-0 flex-1 overflow-y-auto">
		<header class="px-4 pt-3 pb-4 md:px-8 md:pt-4">
			<a href={resolve('/playlists')} class={['mb-4 flex items-center gap-1 md:hidden', quiet]}>
				<ArrowLeftLine class="size-4" />
				Playlists
			</a>

			{#if renaming}
				<!-- svelte-ignore a11y_autofocus -->
				<input
					value={playlist.name}
					autofocus
					onfocus={(e) => e.currentTarget.select()}
					onblur={finishRename}
					onkeydown={(e) => {
						if (e.key === 'Enter') e.currentTarget.blur();
						if (e.key === 'Escape') renaming = false;
					}}
					class="-mx-2 w-full rounded-sm bg-raised px-2 text-2xl font-semibold tracking-tight focus:outline-none md:text-3xl"
				/>
			{:else}
				<button
					type="button"
					title="Rename"
					onclick={() => (renaming = true)}
					class="-mx-2 max-w-full truncate rounded-sm px-2 text-left text-2xl font-semibold tracking-tight transition-colors hover:bg-surface md:text-3xl"
				>
					{playlist.name}
				</button>
			{/if}

			<p class="mt-1 text-sm text-muted">
				{playlist.albums.length} albums · {trackCount} tracks
			</p>

			<div class="mt-5 flex flex-wrap items-center gap-2">
				<Button
					icon={PlayFill}
					disabled={playlist.albums.length === 0}
					onclick={() => sendPlayerCommand({ type: 'play', playlist_id: playlist.id })}
					variant="primary"
				>
					Play
				</Button>
				<Button icon={AddLine} aria-pressed={searching} onclick={() => (searching = true)}>
					Add albums
				</Button>

				<div class="ml-auto flex items-center gap-4">
					{#if confirmingDelete}
						<span class="text-sm">Delete this playlist?</span>
						<Button size="sm" variant="danger" disabled={deleting} onclick={deletePlaylist}>
							Delete
						</Button>
						<button type="button" onclick={() => (confirmingDelete = false)} class={quiet}>
							Cancel
						</button>
					{:else}
						{#if playlist.albums.length > 0}
							<button
								type="button"
								onclick={() => playlist.albums.forEach((a) => expanded.add(a.spotify_id))}
								class={quiet}
							>
								Expand all
							</button>
							<button type="button" onclick={() => expanded.clear()} class={quiet}>
								Collapse all
							</button>
						{/if}
						<button
							type="button"
							title="Duplicate playlist"
							disabled={duplicating}
							onclick={duplicatePlaylist}
							class="rounded-full p-2 text-muted transition-colors hover:bg-raised hover:text-text disabled:opacity-50"
						>
							<FileCopyLine class="size-5" />
						</button>
						<button
							type="button"
							title="Delete playlist"
							onclick={() => (confirmingDelete = true)}
							class="rounded-full p-2 text-muted transition-colors hover:bg-raised hover:text-text"
						>
							<DeleteBinLine class="size-5" />
						</button>
					{/if}
				</div>
			</div>
		</header>

		{#if playlist.albums.length > 0}
			<ol class="px-2 pb-8 md:px-6">
				{#each playlist.albums as album, i (album.spotify_id)}
					<AlbumRow
						{album}
						expanded={expanded.has(album.spotify_id)}
						playingSongId={playingSongId(album)}
						onToggle={() => toggle(album.spotify_id)}
						onPlay={() =>
							sendPlayerCommand({ type: 'play', playlist_id: playlist.id, album_index: i })}
						onRemove={() => editor.removeAlbum(i)}
						onRemoveSong={(songIndex) => editor.removeSong(i, songIndex)}
					/>
				{/each}
			</ol>
		{:else}
			<p class="px-4 text-muted md:px-8">No albums yet</p>
		{/if}
	</div>

	{#if searching}
		<SearchPanel
			api={auth.api!}
			isAdded={(r) => playlist.albums.some((a) => a.spotify_id === r.spotify_id)}
			onAdd={(album) => editor.addAlbum(album)}
			onClose={() => (searching = false)}
		/>
	{/if}
</div>
