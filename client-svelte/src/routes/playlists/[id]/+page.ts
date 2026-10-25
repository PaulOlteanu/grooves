import { error } from '@sveltejs/kit';
import { ApiError } from '#lib/api.ts';
import { withApi } from '#lib/auth.svelte.ts';
import type { PageLoad } from './$types';

export const load: PageLoad = async ({ params }) => {
	const id = Number(params.id);
	if (!Number.isInteger(id)) {
		error(404, 'Not Found');
	}

	try {
		return { playlist: await withApi((api) => api.getPlaylist(id)) };
	} catch (e) {
		if (e instanceof ApiError && e.status === 404) {
			error(404, 'Not Found');
		}
		throw e;
	}
};
