<script lang="ts">
	import { fly } from 'svelte/transition';
	import CloseLine from '~icons/ri/close-line';
	import ErrorWarningFill from '~icons/ri/error-warning-fill';
	import { dismissToast, toasts } from '#lib/toast.svelte.ts';
</script>

<!-- Sits above the mini player on desktop -->
<div
	role="status"
	aria-live="polite"
	class="pointer-events-none fixed inset-x-0 bottom-4 z-30 flex flex-col items-center gap-2 px-4 md:bottom-20"
>
	{#each toasts as toast (toast.id)}
		<div
			transition:fly={{ y: 8, duration: 150 }}
			class="pointer-events-auto flex max-w-md items-center gap-3 rounded-sm bg-raised py-2.5 pr-2 pl-3 text-sm"
		>
			<ErrorWarningFill class="size-4 shrink-0 text-raspberry" />
			<span class="flex-1">{toast.message}</span>
			<button
				type="button"
				title="Dismiss"
				onclick={() => dismissToast(toast.id)}
				class="rounded-full p-1 text-muted transition-colors hover:bg-line hover:text-text"
			>
				<CloseLine class="size-4" />
			</button>
		</div>
	{/each}
</div>
