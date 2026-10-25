<script lang="ts">
	import AlbumLine from '~icons/ri/album-line';

	let { src, class: className = '' }: { src: string; class?: string } = $props();
</script>

{#if src}
	<img {src} alt="" class={['aspect-square shrink-0 rounded-sm object-cover', className]} />
{:else}
	<div
		class={[
			'flex aspect-square shrink-0 items-center justify-center rounded-sm bg-raised text-muted',
			className
		]}
	>
		<AlbumLine class="size-1/2" />
	</div>
{/if}
