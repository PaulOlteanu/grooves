<script lang="ts">
	import { resolve } from '$app/paths';
	import SkipBackFill from '~icons/ri/skip-back-fill';
	import SkipForwardFill from '~icons/ri/skip-forward-fill';
	import VolumeUpFill from '~icons/ri/volume-up-fill';
	import Cover from './Cover.svelte';
	import { player, sendPlayerCommand } from '#lib/player.svelte.ts';

	const skip = 'rounded-full p-2 text-muted transition-colors hover:bg-raised hover:text-text';
</script>

<footer class="hidden h-16 shrink-0 items-center gap-6 bg-surface px-4 md:flex">
	{#if player.playback}
		{@const playback = player.playback}
		<a href={resolve('/player')} class="group flex min-w-0 flex-1 items-center gap-3">
			<Cover src={playback.image_url} class="size-11" />
			<div class="min-w-0">
				<p class="flex items-center gap-1.5 truncate font-medium">
					<VolumeUpFill class="size-3.5 shrink-0 text-raspberry" />
					<span class="truncate group-hover:underline">{playback.song_name}</span>
				</p>
				<p class="truncate text-sm">
					{playback.album_name} <span class="text-muted">· {playback.artists}</span>
				</p>
			</div>
		</a>

		<div class="flex items-center gap-1">
			<button
				type="button"
				title="Previous album"
				onclick={() => sendPlayerCommand({ type: 'prev_album' })}
				class={skip}
			>
				<SkipBackFill class="size-5" />
			</button>
			<button
				type="button"
				title="Next album"
				onclick={() => sendPlayerCommand({ type: 'next_album' })}
				class={skip}
			>
				<SkipForwardFill class="size-5" />
			</button>
		</div>
	{:else}
		<p class="text-sm text-muted">Nothing is playing</p>
	{/if}
</footer>
