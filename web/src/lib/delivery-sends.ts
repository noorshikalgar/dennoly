// Changes anyone can make to a delivery (a day's quantity, a pause), sent
// through the outbox so they work without a connection.

import { t } from './i18n/index.svelte';
import { send } from './outbox.svelte';
import type { Delivery } from './types';
import { qtyWithUnit } from './deliveries';

/** A day's own quantity (0 = skipped), or with `qty` null back to the usual. */
export async function sendDay(d: Delivery, date: string, qty: number | null): Promise<void> {
	const path = `/deliveries/${d.id}/days/${date}`;
	const label = `${d.name} · ${qty === null ? t('dday.usual') : qty === 0 ? t('dday.skip') : qtyWithUnit(qty, d.unit)}`;
	if (qty === null) await send('DELETE', path, undefined, label);
	else await send('PUT', path, { qty }, label);
}

export async function sendPause(d: Delivery, id: string, from: string, to: string, note: string | null): Promise<void> {
	await send('PUT', `/deliveries/${d.id}/pauses/${id}`, { from, to, note }, `${d.name} · ${t('dpause.title')}`);
}

export async function sendUnpause(d: Delivery, id: string): Promise<void> {
	await send('DELETE', `/deliveries/${d.id}/pauses/${id}`, undefined, `${d.name} · ${t('dpause.remove')}`);
}
