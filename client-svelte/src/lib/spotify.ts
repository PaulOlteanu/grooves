import { FRONTEND_URL } from '$app/env/public';

const clientId = '1ef695e7fecc4086a26b8cd329e477dc';
const scopes =
	'user-read-currently-playing user-modify-playback-state user-read-playback-state playlist-read-private user-read-private user-read-email';

const STATE_KEY = 'oauth-state';

function base64url(bytes: Uint8Array) {
	return btoa(String.fromCharCode(...bytes))
		.replace(/=/g, '')
		.replace(/\+/g, '-')
		.replace(/\//g, '_');
}

/** Build the Spotify authorization URL, remembering its state for the callback to check */
export function startLogin() {
	const state = base64url(crypto.getRandomValues(new Uint8Array(32)));
	sessionStorage.setItem(STATE_KEY, state);

	const params = new URLSearchParams({
		client_id: clientId,
		response_type: 'code',
		redirect_uri: `${FRONTEND_URL}/callback`,
		state,
		scope: scopes
	});

	return `https://accounts.spotify.com/authorize?${params}`;
}

/** Whether the callback's state matches the one this tab sent to Spotify. Can only be checked once. */
export function checkLoginState(state: string | null) {
	const expected = sessionStorage.getItem(STATE_KEY);
	sessionStorage.removeItem(STATE_KEY);
	return expected !== null && state === expected;
}
