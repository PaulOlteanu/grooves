<script lang="ts">
	import { goto, invalidate } from '$app/navigation';
	import { page } from '$app/state';
	import { resolve } from '$app/paths';
	import AddLine from '~icons/ri/add-line';
	import { auth } from '#lib/auth.svelte.ts';
	import { showError } from '#lib/toast.svelte.ts';
	import type { PlaylistSummary } from '#lib/types.ts';

	let { playlists }: { playlists: PlaylistSummary[] } = $props();

	let filter = $state('');
	let creating = $state(false);

	const shown = $derived(
		playlists
			.filter((p) => p.name.toLowerCase().includes(filter.toLowerCase()))
			.sort((a, b) => a.name.localeCompare(b.name))
	);

	async function create() {
		if (!auth.api || creating) {
			return;
		}

		creating = true;
		try {
			const playlist = await auth.api.createPlaylist('New Playlist');
			await invalidate('app:playlists');
			await goto(resolve('/playlists/[id]', { id: String(playlist.id) }), {
				state: { renaming: true }
			});
		} catch (e) {
			showError("Couldn't create a playlist", e);
		} finally {
			creating = false;
		}
	}
</script>

<div class="flex h-full flex-col gap-3 px-3 py-4">
	<div class="flex items-center justify-between px-2">
		<h2 class="text-sm font-medium text-muted">Playlists</h2>
		<button
			type="button"
			onclick={create}
			disabled={creating}
			class="-mr-1 flex items-center gap-1 rounded-full px-2 py-1 text-sm text-muted transition-colors hover:bg-raised hover:text-text disabled:opacity-50"
		>
			<AddLine class="size-4" />
			New
		</button>
	</div>

	<input
		type="text"
		bind:value={filter}
		placeholder="Filter"
		class="rounded-sm bg-raised px-3 py-1.5 text-sm placeholder:text-muted focus:outline-none focus-visible:outline-2"
	/>

	<ul class="-mx-1 min-h-0 flex-1 overflow-y-auto px-1">
		{#each shown as playlist (playlist.id)}
			{@const active = page.params.id === String(playlist.id)}
			<li>
				<a
					href={resolve('/playlists/[id]', { id: String(playlist.id) })}
					class={[
						'block truncate rounded-sm px-2 py-3 transition-colors md:py-1.5 md:text-[0.9375rem]',
						active ? 'bg-raised text-seafoam' : 'hover:bg-raised/60'
					]}
				>
					{playlist.name}
				</a>
			</li>
		{:else}
			{#if playlists.length === 0}
				<li class="px-2 py-1.5 text-sm text-muted">No playlists yet</li>
			{/if}
		{/each}
	</ul>
</div>
