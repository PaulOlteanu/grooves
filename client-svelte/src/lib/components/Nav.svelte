<script lang="ts">
	import { page } from '$app/state';
	import { resolve } from '$app/paths';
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
					class={page.url.pathname.startsWith(link.href)
						? 'text-text'
						: 'text-muted transition-colors hover:text-text'}
				>
					{link.label}
				</a>
			{/each}

			<button
				type="button"
				onclick={() => auth.signOut()}
				class="rounded-full bg-raised px-4 py-1.5 transition-colors hover:bg-line"
			>
				Log out
			</button>
		</div>
	{/if}
</nav>
