<script lang="ts">
	import type { Component, Snippet } from 'svelte';
	import type { HTMLButtonAttributes, SvelteHTMLElements } from 'svelte/elements';

	let {
		icon: Icon,
		size = 'md',
		variant = 'secondary',
		class: className,
		children,
		...rest
	}: HTMLButtonAttributes & {
		/** Shown before the label */
		icon?: Component<SvelteHTMLElements['svg']>;
		size?: 'sm' | 'md' | 'lg';
		variant?: 'primary' | 'secondary' | 'danger' | 'ghost' | 'spotify';
		children: Snippet;
	} = $props();

	// Icons have empty space around the glyph within their viewbox, so a leading icon already looks
	// padded. Take one spacing step off that side to make both sides look even.
	const padding = $derived({
		sm: Icon ? 'pr-3 pl-2' : 'px-3',
		md: Icon ? 'pr-4 pl-3' : 'px-4',
		lg: Icon ? 'pr-5 pl-4' : 'px-5'
	});

	const sizes = {
		sm: 'gap-1 py-1.5 text-sm',
		md: 'h-10 gap-2 text-sm',
		lg: 'h-11 gap-2'
	};

	const iconSizes = {
		sm: 'size-4',
		md: 'size-4',
		lg: 'size-5'
	};

	// Secondary buttons that toggle something show it with aria-pressed
	const variants = {
		primary: 'bg-seafoam font-medium text-bg hover:brightness-110',
		secondary: 'bg-raised font-medium hover:bg-line aria-pressed:bg-line',
		danger: 'bg-raspberry font-medium text-text hover:brightness-110',
		ghost: 'font-medium text-muted hover:bg-raised hover:text-text',
		spotify: 'bg-spotify font-semibold text-black hover:brightness-110'
	};
</script>

<button
	type="button"
	{...rest}
	class={[
		'flex items-center rounded-sm transition disabled:opacity-50',
		sizes[size],
		padding[size],
		variants[variant],
		className
	]}
>
	{#if Icon}
		<Icon class={['shrink-0', iconSizes[size]]} />
	{/if}
	{@render children()}
</button>
