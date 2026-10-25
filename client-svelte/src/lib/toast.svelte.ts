type Toast = { id: number; message: string };

const DISMISS_AFTER_MS = 5000;

let nextId = 0;

export const toasts = $state<Toast[]>([]);

export function dismissToast(id: number) {
	const i = toasts.findIndex((t) => t.id === id);
	if (i !== -1) {
		toasts.splice(i, 1);
	}
}

export function showError(message: string, error?: unknown) {
	if (error !== undefined) {
		console.error(error);
	}

	const id = nextId++;
	toasts.push({ id, message });
	setTimeout(() => dismissToast(id), DISMISS_AFTER_MS);
}
