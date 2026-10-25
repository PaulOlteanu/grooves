import { redirect } from '@sveltejs/kit';
import { resolve } from '$app/paths';
import { auth } from '#lib/auth.svelte.ts';
import type { PageLoad } from './$types';

export const load: PageLoad = () => {
	if (!auth.token) {
		redirect(307, resolve('/'));
	}
};
