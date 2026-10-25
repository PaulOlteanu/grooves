import { goto } from '$app/navigation';
import { resolve } from '$app/paths';
import { redirect } from '@sveltejs/kit';
import { ApiClient, ApiError } from './api.ts';
import { showError } from './toast.svelte.ts';

const TOKEN_KEY = 'token';

class Auth {
	token = $state(localStorage.getItem(TOKEN_KEY));

	api = $derived(this.token ? new ApiClient(this.token, () => this.#expire()) : null);

	signIn(token: string) {
		localStorage.setItem(TOKEN_KEY, token);
		this.token = token;
	}

	async signOut() {
		try {
			await this.api?.logout();
		} catch (e) {
			// Still sign out locally, the session will just linger on the server
			console.error(e);
		}

		this.#clear();
		await goto(resolve('/'));
	}

	#clear() {
		localStorage.removeItem(TOKEN_KEY);
		this.token = null;
	}

	#expire() {
		if (this.token === null) {
			return;
		}

		this.#clear();
		showError('Your session expired, sign in again');
		void goto(resolve('/'));
	}
}

export const auth = new Auth();

/**
 * Run a load function's API calls, sending the user home if they're signed out or their
 * session has expired
 */
export async function withApi<T>(fn: (api: ApiClient) => Promise<T>): Promise<T> {
	if (!auth.api) {
		redirect(307, resolve('/'));
	}

	try {
		return await fn(auth.api);
	} catch (e) {
		if (e instanceof ApiError && e.status === 401) {
			redirect(307, resolve('/'));
		}
		throw e;
	}
}
