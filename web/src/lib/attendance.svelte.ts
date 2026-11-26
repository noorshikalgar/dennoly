// Marking days: absent, half day, extra. A mark shows at once and is sent
// through the outbox, so it works without a connection; marks still waiting
// to be sent are laid over what the server returned.

import { localDate } from './format';
import { t, type MessageKey } from './i18n/index.svelte';
import { outbox, send } from './outbox.svelte';
import type { DayMark, Helper, MarkKind } from './types';

export const MARKS: { kind: MarkKind; label: MessageKey; short: MessageKey }[] = [
	{ kind: 'absent', label: 'days.absent', short: 'days.absentShort' },
	{ kind: 'half', label: 'days.half', short: 'days.halfShort' },
	{ kind: 'extra', label: 'days.extra', short: 'days.extraShort' }
];

const dayPath = (helperId: string, date: string) => `/helpers/${helperId}/days/${date}`;

/** Monday = 0 ... Sunday = 6, like the week-off bits. */
export const weekday = (date: string) => (localDate(date).getDay() + 6) % 7;

export const employedOn = (h: Helper, date: string) => h.start_date <= date && (!h.end_date || date <= h.end_date);

export const isWeekOff = (h: Helper, date: string) => (h.terms.week_offs & (1 << weekday(date))) !== 0;

/** Server marks with the waiting changes applied (a waiting clear removes a mark). */
export function withPending(marks: DayMark[]): DayMark[] {
	const byKey = new Map(marks.map((m) => [`${m.helper_id}/${m.date}`, m]));
	for (const op of outbox.ops) {
		const m = /^\/helpers\/([0-9a-f-]{36})\/days\/(\d{4}-\d{2}-\d{2})$/.exec(op.path);
		if (!m) continue;
		const key = `${m[1]}/${m[2]}`;
		if (op.method === 'DELETE') byKey.delete(key);
		else {
			const body = op.body as { kind: MarkKind; note?: string | null };
			byKey.set(key, { helper_id: m[1], date: m[2], kind: body.kind, note: body.note ?? null, marked_by: op.user, marked_at: new Date(op.at).toISOString() });
		}
	}
	return [...byKey.values()].sort((a, b) => a.date.localeCompare(b.date));
}

export function markOf(marks: DayMark[], helperId: string, date: string): DayMark | undefined {
	return marks.find((m) => m.helper_id === helperId && m.date === date);
}

/** The marks with one day set (or, with `kind` null, cleared). */
export function applyMark(marks: DayMark[], helperId: string, date: string, kind: MarkKind | null, note: string | null = null): DayMark[] {
	const rest = marks.filter((m) => !(m.helper_id === helperId && m.date === date));
	if (!kind) return rest;
	const mark: DayMark = { helper_id: helperId, date, kind, note, marked_by: null, marked_at: new Date().toISOString() };
	return [...rest, mark].sort((a, b) => a.date.localeCompare(b.date));
}

/** Sends a day's mark now, or queues it offline. Throws when the server refuses. */
export async function sendMark(h: Helper, date: string, kind: MarkKind | null, note: string | null = null): Promise<void> {
	const label = `${h.name} · ${kind ? t(MARKS.find((m) => m.kind === kind)!.label) : t('days.normal')}`;
	if (kind) await send('PUT', dayPath(h.id, date), { kind, note }, label);
	else await send('DELETE', dayPath(h.id, date), undefined, label);
}

/** "2½" from half days. */
export function halves(n: number): string {
	const whole = Math.floor(n / 2);
	return n % 2 ? (whole ? `${whole}½` : '½') : String(whole);
}
