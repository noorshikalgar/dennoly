import type { Locale } from '$lib/types';
import { en, type MessageKey } from './en';
import { hi } from './hi';
import { mr } from './mr';

const dictionaries: Record<Locale, Record<MessageKey, string>> = { en, hi, mr };

/** Each language named, and greeting, in itself, so anyone can find theirs. */
export const LANGUAGES: { code: Locale; label: string; hello: string }[] = [
	{ code: 'en', label: 'English', hello: "Hello! Let's get started." },
	{ code: 'hi', label: 'हिंदी', hello: 'नमस्ते! चलिए शुरू करें।' },
	{ code: 'mr', label: 'मराठी', hello: 'नमस्कार! चला, सुरुवात करूया.' }
];

/** BCP 47 tags for number and date formatting (Indian conventions). */
export const INTL_LOCALE: Record<Locale, string> = { en: 'en-IN', hi: 'hi-IN', mr: 'mr-IN' };

function initialLocale(): Locale {
	try {
		const saved = localStorage.getItem('dennoly-locale') as Locale | null;
		if (saved && saved in dictionaries) return saved;
	} catch {
		/* storage unavailable */
	}
	const nav = (navigator.language || 'en').slice(0, 2) as Locale;
	return nav in dictionaries ? nav : 'en';
}

export const i18n = $state({ locale: initialLocale() });

export function setLocale(locale: Locale) {
	i18n.locale = locale;
	document.documentElement.lang = locale;
	try {
		localStorage.setItem('dennoly-locale', locale);
	} catch {
		/* ignore */
	}
}

/**
 * A language used only while one message is put together (a slip in the
 * helper's own language), never shown as the app's language. A plain
 * variable, not state: changing state while the page renders is not allowed.
 */
let override: Locale | null = null;

/** Runs `build` with `t()` and the formatters speaking `locale`. */
export function inLocale<T>(locale: Locale | null | undefined, build: () => T): T {
	if (!locale) return build();
	const before = override;
	override = locale;
	try {
		return build();
	} finally {
		override = before;
	}
}

/** The language in use right now (reading it keeps callers reactive). */
export function currentLocale(): Locale {
	const app = i18n.locale;
	return override ?? app;
}

/** Translates a key, filling `{placeholders}`. Reactive: re-renders on language change. */
export function t(key: MessageKey, params?: Record<string, string | number>): string {
	let text = dictionaries[currentLocale()]?.[key] ?? en[key] ?? key;
	if (params) {
		for (const [k, v] of Object.entries(params)) {
			text = text.replaceAll(`{${k}}`, String(v));
		}
	}
	return text;
}

export type { MessageKey };
