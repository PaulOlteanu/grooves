<script lang="ts">
	import debounce from 'lodash/debounce';
	import { SvelteSet } from 'svelte/reactivity';
	import AddLine from '~icons/ri/add-line';
	import CheckLine from '~icons/ri/check-line';
	import SearchLine from '~icons/ri/search-line';
	import Cover from './Cover.svelte';
	import type { ApiClient } from '#lib/api.ts';
	import { showError } from '#lib/toast.svelte.ts';
	import type { Album, AlbumSearchResult } from '#lib/types.ts';

	let {
		api,
		isAdded,
		onAdd,
		onClose
	}: {
		api: ApiClient;
		isAdded: (result: AlbumSearchResult) => boolean;
		onAdd: (album: Album) => void;
		onClose: () => void;
	} = $props();

	let query = $state('');
	let results = $state<AlbumSearchResult[] | null>(null);
	// Spotify IDs of albums being fetched to add
	const adding = new SvelteSet<string>();

	const search = debounce(async (q: string) => {
		try {
			const response = await api.search(q);
			// Drop responses for queries the user has since typed past
			if (q === query.trim()) {
				results = response.albums;
			}
		} catch (e) {
			showError('Search failed', e);
		}
	}, 500);

	$effect(() => () => search.cancel());

	function handleInput() {
		const q = query.trim();
		if (q) {
			void search(q);
		} else {
			search.cancel();
			results = null;
		}
	}

	async function add(result: AlbumSearchResult) {
		adding.add(result.spotify_id);
		try {
			onAdd(await api.getAlbum(result.spotify_id));
		} catch (e) {
			showError(`Couldn't add ${result.name}`, e);
		} finally {
			adding.delete(result.spotify_id);
		}
	}
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && onClose()} />

<aside
	class="fixed inset-0 z-20 flex flex-col bg-bg md:static md:z-auto md:w-96 md:shrink-0 md:bg-surface"
>
	<div class="flex items-center gap-2 p-3">
		<label class="flex flex-1 items-center gap-2 rounded-sm bg-raised px-3">
			<SearchLine class="size-4 shrink-0 text-muted" />
			<!-- svelte-ignore a11y_autofocus -->
			<input
				type="text"
				enterkeyhint="search"
				bind:value={query}
				oninput={handleInput}
				autofocus
				placeholder="Search for albums"
				class="min-w-0 flex-1 bg-transparent py-2 placeholder:text-muted focus:outline-none"
			/>
		</label>

		<button
			type="button"
			onclick={onClose}
			class="px-2 py-2 font-medium text-seafoam transition-[filter] hover:brightness-125"
		>
			Done
		</button>
	</div>

	{#if !query.trim()}
		<p class="px-5 py-2 text-sm text-muted">Search for an artist or album</p>
	{:else if results === null}
		<p class="px-5 py-2 text-sm text-muted">Searching…</p>
	{:else if results.length === 0}
		<p class="px-5 py-2 text-sm text-muted">No albums found</p>
	{:else}
		<ul class="min-h-0 flex-1 overflow-y-auto px-3 pb-3">
			{#each results as result (result.spotify_id)}
				<!-- TODO: Search results don't include the artist, which makes albums with common names
				     hard to tell apart. AlbumSearchResult would need an artists field. -->
				<li class="flex items-center gap-3 rounded-sm p-2">
					<Cover src={result.image_url} class="size-12" />
					<span class="min-w-0 flex-1 truncate">{result.name}</span>

					{#if isAdded(result)}
						<span class="flex items-center gap-1 px-3 text-sm text-seafoam">
							<CheckLine class="size-4" />
							Added
						</span>
					{:else}
						<button
							type="button"
							onclick={() => add(result)}
							disabled={adding.has(result.spotify_id)}
							class="flex items-center gap-1 rounded-full bg-raised px-3 py-1.5 text-sm transition-colors hover:bg-line disabled:opacity-50"
						>
							<AddLine class="size-4" />
							{adding.has(result.spotify_id) ? 'Adding…' : 'Add'}
						</button>
					{/if}
				</li>
			{/each}
		</ul>
	{/if}
</aside>
