<script lang="ts">
	import './layout.css';
	import favicon from '#lib/assets/favicon.svg';
	import { navigating, page } from '$app/state';
	import { auth } from '#lib/auth.svelte.ts';
	import { player } from '#lib/player.svelte.ts';
	import MiniPlayer from '#lib/components/MiniPlayer.svelte';
	import Nav from '#lib/components/Nav.svelte';
	import Toaster from '#lib/components/Toaster.svelte';
	import type { LayoutProps } from './$types';

	let { children }: LayoutProps = $props();

	// Playback updates feed both the mini player and the player page, so stay connected everywhere
	$effect(() => {
		if (auth.token) {
			return player.connect(auth.token);
		}
	});

	const showMiniPlayer = $derived(auth.token !== null && !page.url.pathname.startsWith('/player'));
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
	<title>Grooves</title>
</svelte:head>

{#if navigating.to}
	<div class="fixed inset-x-0 top-0 z-40 h-0.5 animate-pulse bg-seafoam"></div>
{/if}

<div class="flex h-dvh flex-col">
	<Nav />

	<main class="min-h-0 flex-1 overflow-y-auto">
		{@render children()}
	</main>

	{#if showMiniPlayer}
		<MiniPlayer />
	{/if}
</div>

<Toaster />
