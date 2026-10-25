<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { resolve } from '$app/paths';
	import { login } from '#lib/api.ts';
	import { auth } from '#lib/auth.svelte.ts';
	import { checkLoginState } from '#lib/spotify.ts';

	let failed = $state(false);

	onMount(async () => {
		const code = page.url.searchParams.get('code');
		if (!code || !checkLoginState(page.url.searchParams.get('state'))) {
			failed = true;
			return;
		}

		try {
			auth.signIn(await login(code));
			await goto(resolve('/playlists'), { replaceState: true });
		} catch (e) {
			console.error(e);
			failed = true;
		}
	});
</script>

<div class="flex h-full items-center justify-center">
	<p class="text-muted">{failed ? 'Login Failed D:' : 'Login In Progress'}</p>
</div>
