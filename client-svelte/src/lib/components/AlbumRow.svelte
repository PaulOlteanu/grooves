<script lang="ts">
	import ArrowDownSLine from '~icons/ri/arrow-down-s-line';
	import CloseLine from '~icons/ri/close-line';
	import PlayLine from '~icons/ri/play-line';
	import VolumeUpFill from '~icons/ri/volume-up-fill';
	import Cover from './Cover.svelte';
	import type { Album } from '#lib/types.ts';

	let {
		album,
		expanded,
		playingSongId,
		onToggle,
		onPlay,
		onRemove,
		onRemoveSong
	}: {
		album: Album;
		expanded: boolean;
		// Spotify ID of the song playing from this album, if this album is playing
		playingSongId: string | null;
		onToggle: () => void;
		onPlay: () => void;
		onRemove: () => void;
		onRemoveSong: (songIndex: number) => void;
	} = $props();

	const action =
		'rounded-full p-2 text-muted/70 transition-colors hover:bg-raised hover:text-text group-hover:text-muted';
</script>

<li>
	<div class="group flex items-center gap-2 rounded-sm pr-1 transition-colors hover:bg-surface">
		<button
			type="button"
			onclick={onToggle}
			aria-expanded={expanded}
			class="flex min-w-0 flex-1 items-center gap-4 p-2 text-left"
		>
			<Cover src={album.image_url} class="size-14" />

			<div class="min-w-0 flex-1">
				<p class="flex items-center gap-1.5 font-medium">
					{#if playingSongId !== null}
						<VolumeUpFill class="size-4 shrink-0 text-raspberry" />
					{/if}
					<span class="truncate">{album.name}</span>
				</p>
				<p class="truncate text-sm text-muted">{album.artists}</p>
			</div>

			<span class="hidden text-sm text-muted tabular-nums sm:block">
				{album.songs.length} tracks
			</span>
			<ArrowDownSLine
				class={['size-5 shrink-0 text-muted transition-transform', expanded && 'rotate-180']}
			/>
		</button>

		<button type="button" title="Play from this album" onclick={onPlay} class={action}>
			<PlayLine class="size-5" />
		</button>
		<button type="button" title="Remove album" onclick={onRemove} class={action}>
			<CloseLine class="size-5" />
		</button>
	</div>

	{#if expanded}
		<ol class="pt-1 pb-4 pl-2 sm:pl-[4.5rem]">
			{#each album.songs as song, i (song.spotify_id)}
				{@const playing = song.spotify_id === playingSongId}
				<li
					class="group flex items-center gap-3 rounded-sm py-1.5 pr-1 pl-2 text-sm transition-colors hover:bg-surface"
				>
					<span class="flex w-5 justify-end text-muted tabular-nums">
						{#if playing}
							<VolumeUpFill class="size-3.5 text-raspberry" />
						{:else}
							{i + 1}
						{/if}
					</span>
					<span class={['flex-1 truncate', playing && 'text-raspberry']}>{song.name}</span>
					<button
						type="button"
						title="Remove song"
						onclick={() => onRemoveSong(i)}
						class="rounded-full p-1 text-muted/50 transition-colors group-hover:text-muted hover:bg-raised hover:text-text"
					>
						<CloseLine class="size-4" />
					</button>
				</li>
			{/each}
		</ol>
	{/if}
</li>
