<script lang="ts">
	import { page } from '$app/state';
	import { resolve } from '$app/paths';
	import Button from '#lib/components/Button.svelte';
	import { auth } from '#lib/auth.svelte.ts';

	const links = [
		{ href: resolve('/playlists'), label: 'Playlists' },
		{ href: resolve('/player'), label: 'Player' }
	];
</script>

<nav class="flex h-16 shrink-0 items-center justify-between px-4 md:h-[4.5rem] md:px-6">
	<a href={resolve('/')} class="text-xl font-semibold tracking-tight md:text-2xl">Grooves</a>

	{#if auth.token}
		<div class="flex items-center gap-5 md:gap-7 md:text-lg">
			{#each links as link (link.href)}
				<a
					href={link.href}
					class={[
						'relative',
						// A seafoam bar under the current page, like the rail's selected playlist
						page.url.pathname.startsWith(link.href) &&
							'after:absolute after:inset-x-0 after:-bottom-1.5 after:h-0.5 after:rounded-full after:bg-seafoam'
					]}
				>
					{link.label}
				</a>
			{/each}

			<Button size="sm" onclick={() => auth.signOut()}>Log out</Button>
		</div>
	{/if}
</nav>
