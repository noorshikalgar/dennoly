import { describe, expect, it } from 'vitest';
import { i18n, inLocale, t } from './i18n/index.svelte';
import { slipRows, slipText } from './slip';
import type { DayMark, Slip } from './types';

const readme: Slip = {
	month: '2026-11',
	pay_kind: 'monthly',
	rate: 600000,
	days: { employed_days: 30, working_days: 25, absent: 3, half: 1, extra: 0, leave_halves: 7, paid_halves: 4, unpaid_halves: 3, visit_halves: 43 },
	paid_leaves: 2,
	base: 600000,
	leave_deduction: 30000,
	extra_rate: 20000,
	extras: 0,
	bonuses: [],
	deductions: [],
	recoveries: [{ id: 'a', kind: 'advance', date: '2026-11-12', amount: 100000, note: 'School fees', remaining: 0 }],
	exact: 470000,
	rounding: 0,
	total: 470000
};
const mark = (date: string, kind: DayMark['kind']): DayMark => ({ helper_id: 'h', date, kind, note: null, marked_by: null, marked_at: '' });

describe('the slip', () => {
	it('has a line for everything that counts', () => {
		expect(slipRows(readme).map((r) => [r.label, r.amount])).toEqual([
			['Salary', 600000],
			['Unpaid leave', -30000],
			['Advance · School fees', -100000]
		]);
		expect(slipRows(readme)[1].detail).toBe('3½ days off, 2 paid: 1½ unpaid');
	});

	it('reads well on WhatsApp, with the days behind it', () => {
		const marks = [mark('2026-11-03', 'absent'), mark('2026-11-04', 'absent'), mark('2026-11-14', 'half'), mark('2026-11-20', 'absent')];
		const text = slipText('Meena', readme, marks, null, 'Kulkarni family');
		expect(text.split('\n')).toEqual([
			'*Meena · November 2026*',
			'',
			'Salary: ₹6,000',
			'Unpaid leave: −₹300',
			'   3½ days off, 2 paid: 1½ unpaid',
			'Advance · School fees: −₹1,000',
			'   Nothing left after this',
			'',
			'Absent: 3, 4, 20 Nov',
			'Half day: 14 Nov',
			'',
			'*To pay: ₹4,700*',
			'',
			'— Kulkarni family'
		]);
	});

	it('shows a part month and what is owed', () => {
		const partial: Slip = { ...readme, days: { ...readme.days, employed_days: 6 }, base: 120000, leave_deduction: 0, recoveries: [], total: -380000 };
		expect(slipRows(partial)[0].detail).toBe('For 6 of 30 days (₹6,000 a month)');
		expect(slipText('Joy', partial, [], null, null)).toContain('*Still owed by them: ₹3,800*');
	});

	it("goes out in the helper's own language, leaving the app as it was", () => {
		const text = inLocale('mr', () => slipText('मीना', readme, [], null, null));
		expect(text).toContain('पगार');
		expect(text).toContain('*द्यायचे: ₹४,७००*');
		const marked = inLocale('mr', () => slipText('मीना', readme, [mark('2026-11-06', 'absent'), mark('2026-11-07', 'absent')], null, null));
		expect(marked).toContain('आले नाहीत: ६, ७ नोव्हें');
		expect(marked).not.toMatch(/[0-9]/);
		expect(i18n.locale).toBe('en');
		expect(t('slip.salary')).toBe('Salary');
	});
});
