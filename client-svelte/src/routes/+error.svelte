<script lang="ts">
	import { page } from '$app/state';
</script>

<div class="mx-auto max-w-xl px-5 py-12 md:py-20">
	<h1 class="text-3xl font-semibold tracking-tight">Oops!</h1>
	<p class="mt-4 text-muted">{page.status} {page.error?.message}</p>
</div>
