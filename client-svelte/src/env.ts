import { defineEnvVars } from '@sveltejs/kit/env';

// Set in .env.development and .env.production. Inlined at build time, since the app is a static SPA.
export const variables = defineEnvVars({
	API_URL: { public: true, static: true, description: 'Base URL of the Grooves API' },
	WS_URL: { public: true, static: true, description: 'Base websocket URL of the Grooves API' },
	FRONTEND_URL: {
		public: true,
		static: true,
		description: 'Where this app is served, for the Spotify login redirect'
	}
});
