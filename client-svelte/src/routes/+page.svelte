<script lang="ts">
	import SpotifyFill from '~icons/ri/spotify-fill';
	import { auth } from '#lib/auth.svelte.ts';
	import { startLogin } from '#lib/spotify.ts';
</script>

<div class="mx-auto max-w-3xl px-5 py-12 md:py-20">
	<!-- Wraps the sign in button under the heading on narrow screens -->
	<div class="flex flex-wrap items-center justify-between gap-x-6 gap-y-4">
		<h1 class="text-3xl font-semibold tracking-tight">Welcome to Grooves!</h1>

		{#if !auth.token}
			<button
				type="button"
				onclick={() => location.assign(startLogin())}
				class="inline-flex h-11 items-center gap-2 rounded-full bg-spotify px-5 font-semibold text-black transition-[filter] hover:brightness-110"
			>
				<SpotifyFill class="size-5" />
				Sign In with Spotify
			</button>
		{/if}
	</div>

	{#if auth.token}
		<p class="mt-4">Head on over to the playlists page, create a playlist and enjoy!</p>

		<p class="mt-6 rounded-sm bg-surface p-4">
			<b class="font-semibold">Note:</b> Before clicking play on a playlist, you will need to play
			<em>something</em> on your Spotify client so that grooves knows where to start playing
		</p>

		<p class="mt-8">A few limitations that will be fixed soon&trade;:</p>
		<ul class="mt-3 list-disc space-y-2 pl-5 text-muted marker:text-line">
			<li>There's no playlist renaming or re-ordering, you can't add individual songs, etc.</li>
			<li>
				And surely other things! If you don't know how to do something, or have any other problems,
				message Paul
			</li>
		</ul>
	{:else}
		<p class="mt-4 text-sm text-muted">
			You'll need to ask Paul to add your email before you can login
		</p>
	{/if}
</div>
