<script lang="ts">
	import SkipBackFill from '~icons/ri/skip-back-fill';
	import SkipForwardFill from '~icons/ri/skip-forward-fill';
	import VolumeUpFill from '~icons/ri/volume-up-fill';
	import Cover from '#lib/components/Cover.svelte';
	import { player, sendPlayerCommand } from '#lib/player.svelte.ts';

	const playback = $derived(player.playback);

	// The cover gets whatever space the title and song details leave. Their heights are fixed
	// (one line each), so sizing the cover can't change them and loop. Measured heights are
	// rounded to whole pixels, so 1px is held back to keep the total from ever exceeding the page.
	let areaWidth = $state(0);
	let areaHeight = $state(0);
	let titleHeight = $state(0);
	let detailsHeight = $state(0);
	const coverSize = $derived(
		Math.max(0, Math.min(areaWidth, areaHeight - titleHeight - detailsHeight - 1))
	);
	// The title and song details match the cover's width so they line up with its edges
	const width = $derived(coverSize ? `${coverSize}px` : '100%');

	const skip =
		'flex size-11 shrink-0 items-center justify-center rounded-full text-muted transition-colors hover:bg-raised hover:text-text';
</script>

{#if playback}
	<!-- This page must never scroll. It's exactly the height of <main>, every line of text is
	     truncated to one line, and the cover is sized to fit what's left. The title, cover and
	     details stay together as one block, centred in the page. -->
	<div class="h-full overflow-hidden px-5 pt-2 pb-6 md:pt-4">
		<div
			bind:clientWidth={areaWidth}
			bind:clientHeight={areaHeight}
			class="flex h-full flex-col items-center justify-center"
		>
			<!-- The spacing lives inside the measured heights (pb-4, pt-4) so it's accounted for -->
			<h1
				bind:offsetHeight={titleHeight}
				title={playback.album_name}
				class="max-w-full shrink-0 truncate pb-4 text-center text-2xl font-semibold tracking-tight md:text-3xl"
				style:width
			>
				{playback.album_name}
			</h1>

			<div class="shrink-0" style:width="{coverSize}px" style:height="{coverSize}px">
				<Cover src={playback.image_url} class="size-full" />
			</div>

			<div
				bind:offsetHeight={detailsHeight}
				class="flex max-w-full shrink-0 items-center gap-3 pt-4"
				style:width
			>
				<button
					type="button"
					title="Previous album"
					onclick={() => sendPlayerCommand({ type: 'prev_album' })}
					aria-label="Previous album"
					class={skip}
				>
					<SkipBackFill class="size-5" />
				</button>

				<div class="min-w-0 flex-1 text-center">
					<p class="flex items-center justify-center gap-1.5 font-medium">
						<VolumeUpFill class="size-4 shrink-0 text-raspberry" />
						<span class="truncate">{playback.song_name}</span>
					</p>
					<p class="mt-0.5 truncate text-sm text-muted">{playback.artists}</p>
				</div>

				<button
					type="button"
					title="Next album"
					onclick={() => sendPlayerCommand({ type: 'next_album' })}
					aria-label="Next album"
					class={skip}
				>
					<SkipForwardFill class="size-5" />
				</button>
			</div>
		</div>
	</div>
{:else}
	<div class="flex h-full items-center justify-center">
		<p class="text-muted">Nothing is playing</p>
	</div>
{/if}
