// Small helpers shared by pages.

import { ApiError } from './api';
import { t } from './i18n/index.svelte';
import { toast } from './stores.svelte';

export function reportError(e: unknown) {
	if (e instanceof ApiError) toast(e.message || t('errors.generic'), 'error');
	else if (e instanceof TypeError) toast(t('errors.network'), 'error');
	else toast(t('errors.generic'), 'error');
	console.error(e);
}

/** Copies text, falling back to a hidden textarea where the Clipboard API is
 * unavailable (plain http on a home network is not a "secure context"). */
export async function copyText(text: string): Promise<boolean> {
	try {
		await navigator.clipboard.writeText(text);
		return true;
	} catch {
		const area = document.createElement('textarea');
		area.value = text;
		area.style.position = 'fixed';
		area.style.opacity = '0';
		document.body.appendChild(area);
		area.select();
		const ok = document.execCommand('copy');
		area.remove();
		return ok;
	}
}
