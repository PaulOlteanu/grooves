<script lang="ts">
	import { page } from '$app/state';
	import PlaylistRail from '#lib/components/PlaylistRail.svelte';
	import type { LayoutProps } from './$types';

	let { data, children }: LayoutProps = $props();

	// On mobile the rail and the open playlist each take the whole screen
	const open = $derived(page.params.id !== undefined);
</script>

<div class="flex h-full">
	<aside class={['w-full md:block md:w-72 md:shrink-0 md:bg-surface', open && 'hidden']}>
		<PlaylistRail playlists={data.playlists} />
	</aside>

	<section class={['min-w-0 flex-1 md:block', !open && 'hidden']}>
		<!-- Remount when switching playlists so per-playlist UI state (expanded albums, search) resets -->
		{#key page.params.id}
			{@render children()}
		{/key}
	</section>
</div>
