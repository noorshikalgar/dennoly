// A slip's lines, in words: shown on screen and sent on WhatsApp. One
// source for both, so the message always says what the screen says.

import { halves } from './attendance.svelte';
import { formatDate, formatMoney, localDigits, monthLabel, monthName } from './format';
import { t, type MessageKey } from './i18n/index.svelte';
import type { DayMark, MarkKind, Payout, Slip, SlipLine } from './types';

export interface Row {
	label: string;
	/** Signed paise: negative comes off. */
	amount: number;
	detail?: string;
}

const MONEY_LABEL: Record<SlipLine['kind'], MessageKey> = {
	advance: 'money.advance',
	loan: 'money.loanInstalment',
	bonus: 'money.bonus',
	deduction: 'money.deduction'
};

export function slipRows(s: Slip, currency = 'INR'): Row[] {
	const money = (p: number) => formatMoney(p, currency);
	const rows: Row[] = [];
	if (s.pay_kind === 'monthly') {
		rows.push({
			label: t('slip.salary'),
			amount: s.base,
			detail: s.days.employed_days < daysIn(s.month) ? t('slip.forDays', { n: s.days.employed_days, of: daysIn(s.month), rate: money(s.rate) }) : undefined
		});
		if (s.leave_deduction)
			rows.push({
				label: t('slip.unpaidLeave'),
				amount: -s.leave_deduction,
				detail: t('slip.leaveDetail', { taken: halves(s.days.leave_halves), paid: s.paid_leaves, unpaid: halves(s.days.unpaid_halves) })
			});
	} else {
		const regular = s.days.visit_halves - s.days.extra * 2;
		rows.push({ label: t('slip.visits'), amount: s.base, detail: t('slip.visitDetail', { n: halves(regular), rate: money(s.rate) }) });
	}
	if (s.extras) rows.push({ label: t('slip.extras'), amount: s.extras, detail: t('slip.extraDetail', { n: s.days.extra, rate: money(s.extra_rate) }) });
	for (const b of s.bonuses) rows.push({ label: b.note || t(MONEY_LABEL.bonus), amount: b.amount });
	for (const d of s.deductions) rows.push({ label: d.note || t(MONEY_LABEL.deduction), amount: -d.amount });
	for (const r of s.recoveries)
		rows.push({
			label: t(MONEY_LABEL[r.kind]) + (r.note ? ` · ${r.note}` : ''),
			amount: -r.amount,
			detail: r.remaining ? t('slip.left', { amount: money(r.remaining) }) : t('slip.cleared')
		});
	if (s.rounding) rows.push({ label: t('slip.rounding'), amount: s.rounding });
	return rows;
}

function daysIn(month: string) {
	const [y, m] = month.split('-').map(Number);
	return new Date(y, m, 0).getDate();
}

/** "3, 4, 20 Nov" for the days of one kind. */
function daysOf(marks: DayMark[], kind: MarkKind): string {
	const days = marks.filter((m) => m.kind === kind).map((m) => m.date);
	if (!days.length) return '';
	return `${days.map((d) => Number(d.slice(8))).join(', ')} ${monthName(days[0].slice(0, 7))}`;
}

const METHOD: Record<Payout['method'], MessageKey> = { cash: 'pay.cash', upi: 'pay.upi', bank: 'pay.bank' };
export const methodLabel = (m: Payout['method']) => t(METHOD[m]);

/** The slip as a WhatsApp message. */
export function slipText(name: string, s: Slip, marks: DayMark[], payout: Payout | null, household: string | null, currency = 'INR'): string {
	const money = (p: number) => formatMoney(Math.abs(p), currency);
	const lines = [`*${name} · ${monthLabel(s.month)}*`, ''];
	for (const [i, r] of slipRows(s, currency).entries()) {
		lines.push(`${r.label}: ${r.amount < 0 ? '−' : i > 0 ? '+' : ''}${money(r.amount)}`);
		if (r.detail) lines.push(`   ${r.detail}`);
	}
	const days = (['absent', 'half', 'extra'] as const)
		.map((k) => [k, daysOf(marks, k)] as const)
		.filter(([, d]) => d)
		.map(([k, d]) => `${t(k === 'absent' ? 'days.absent' : k === 'half' ? 'days.half' : 'days.extra')}: ${d}`);
	if (days.length) lines.push('', ...days);
	lines.push('', s.total >= 0 ? `*${t('slip.toPay')}: ${money(s.total)}*` : `*${t('slip.owed')}: ${money(s.total)}*`);
	if (payout) lines.push(t('slip.paidOn', { date: formatDate(payout.paid_on), method: methodLabel(payout.method) }) + ' ✓');
	if (household) lines.push('', `— ${household}`);
	return localDigits(lines.join('\n'));
}
