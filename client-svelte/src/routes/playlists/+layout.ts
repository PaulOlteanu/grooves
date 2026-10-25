import { withApi } from '#lib/auth.svelte.ts';
import type { LayoutLoad } from './$types';

export const load: LayoutLoad = async ({ depends }) => {
	depends('app:playlists');
	return { playlists: await withApi((api) => api.getPlaylists()) };
};
