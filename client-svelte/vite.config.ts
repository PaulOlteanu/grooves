import tailwindcss from '@tailwindcss/vite';
import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import Icons from 'unplugin-icons/vite';
import { defineConfig } from 'vite';

export default defineConfig({
	// The Spotify redirect URI and the API's CORS origin for development both point here
	server: { host: '127.0.0.1', port: 5173, strictPort: true },
	plugins: [
		tailwindcss(),
		sveltekit({
			compilerOptions: {
				// Force runes mode for the project, except for libraries. Can be removed in svelte 6.
				runes: ({ filename }) =>
					filename.split(/[/\\]/).includes('node_modules') ? undefined : true
			},
			// SPA: Cloudflare Pages serves index.html for any path without a matching file
			adapter: adapter({ fallback: 'index.html' })
		}),
		Icons({ compiler: 'svelte' })
	]
});
