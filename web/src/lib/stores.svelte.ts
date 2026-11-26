import { setLocale } from './i18n/index.svelte';
import type { Me, ThemeChoice } from './types';

// ---- Session -------------------------------------------------------------

export const session = $state<{ me: Me | null }>({ me: null });

/** Stores the signed-in user and applies their language and theme. */
export function adoptPreferences(me: Me) {
	session.me = me;
	setLocale(me.locale);
	applyTheme(me.theme);
}

let lastMe: Me | null = null;

/**
 * The signed-in user, for screens inside the app. After a sign-out (or an
 * expired session) it keeps returning the last user for the moment it takes
 * those screens to unmount, so they never read a missing user.
 */
export function currentMe(): Me {
	if (session.me) lastMe = session.me;
	return lastMe as Me;
}

// ---- Theme ---------------------------------------------------------------

const media = typeof window !== 'undefined' ? matchMedia('(prefers-color-scheme: dark)') : null;

export const theme = $state<{ choice: ThemeChoice }>({
	choice: ((): ThemeChoice => {
		try {
			return (localStorage.getItem('dennoly-theme') as ThemeChoice) || 'system';
		} catch {
			return 'system';
		}
	})()
});

export function applyTheme(choice: ThemeChoice) {
	theme.choice = choice;
	try {
		localStorage.setItem('dennoly-theme', choice);
	} catch {
		/* ignore */
	}
	const resolved = choice === 'system' ? (media?.matches ? 'dark' : 'light') : choice;
	document.documentElement.dataset.theme = resolved;
	const meta = document.querySelector('meta[name="theme-color"]');
	meta?.setAttribute('content', getComputedStyle(document.documentElement).getPropertyValue('--bg').trim());
}

media?.addEventListener('change', () => {
	if (theme.choice === 'system') applyTheme('system');
});

// ---- Toasts --------------------------------------------------------------

export interface Toast {
	id: number;
	message: string;
	kind: 'info' | 'success' | 'error';
	action?: { label: string; run: () => void };
}

export const toasts = $state<Toast[]>([]);
let nextToast = 1;

export function toast(message: string, kind: Toast['kind'] = 'info', action?: Toast['action']) {
	const id = nextToast++;
	toasts.push({ id, message, kind, action });
	setTimeout(() => dismissToast(id), action ? 7000 : 4000);
}

export function dismissToast(id: number) {
	const i = toasts.findIndex((t) => t.id === id);
	if (i >= 0) toasts.splice(i, 1);
}
