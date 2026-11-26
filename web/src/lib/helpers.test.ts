import { describe, expect, it } from 'vitest';
import { draftFrom, formatPhone, isOff, termsFrom, toggleOff, weekOffsLabel } from './helpers';

describe('week offs', () => {
	it('uses Monday as bit 0 and Sunday as bit 6', () => {
		expect(isOff(64, 6)).toBe(true);
		expect(isOff(64, 0)).toBe(false);
		expect(toggleOff(64, 5)).toBe(96);
		expect(toggleOff(96, 5)).toBe(64);
	});

	it('reads as days', () => {
		expect(weekOffsLabel(0)).toBe('No weekly off');
		expect(weekOffsLabel(64)).toBe('Off on Sun');
		expect(weekOffsLabel(96)).toBe('Off on Sat, Sun');
		expect(weekOffsLabel(0b1111111 & ~(4 | 32))).toBe('Comes on Wed, Sat');
	});
});

describe('the pay form', () => {
	it('starts a new helper on the usual terms', () => {
		expect(draftFrom(null)).toEqual({ pay_kind: 'monthly', amount: '', week_offs: 64, paid_leaves: 2, extra: '' });
	});

	it('turns typed rupees into paise', () => {
		const t = termsFrom({ pay_kind: 'monthly', amount: '6,000', week_offs: 64, paid_leaves: 2, extra: '' });
		expect(t).toEqual({ pay_kind: 'monthly', amount: 600000, week_offs: 64, paid_leaves: 2, extra_rate: null });
	});

	it('round-trips stored terms', () => {
		const stored = { pay_kind: 'monthly' as const, amount: 650050, week_offs: 1, paid_leaves: 3, extra_rate: 30000 };
		expect(termsFrom(draftFrom(stored))).toEqual(stored);
	});

	it('drops paid leaves for pay per visit', () => {
		const t = termsFrom({ pay_kind: 'per_visit', amount: '300', week_offs: 0, paid_leaves: 2, extra: '' });
		expect(t).toMatchObject({ pay_kind: 'per_visit', paid_leaves: 0 });
	});

	it('says what is wrong', () => {
		expect(termsFrom({ pay_kind: 'monthly', amount: '', week_offs: 0, paid_leaves: 0, extra: '' })).toEqual({ error: 'helpers.amountInvalid' });
		expect(termsFrom({ pay_kind: 'monthly', amount: 'abc', week_offs: 0, paid_leaves: 0, extra: '' })).toEqual({ error: 'helpers.amountInvalid' });
		expect(termsFrom({ pay_kind: 'monthly', amount: '500', week_offs: 127, paid_leaves: 0, extra: '' })).toEqual({ error: 'helpers.allOff' });
		expect(termsFrom({ pay_kind: 'monthly', amount: '500', week_offs: 0, paid_leaves: 0, extra: 'x' })).toEqual({ error: 'helpers.amountInvalid' });
	});
});

describe('phone numbers', () => {
	it('shows Indian numbers the usual way', () => {
		expect(formatPhone('919876543210')).toBe('+91 98765 43210');
		expect(formatPhone('971501234567')).toBe('+971501234567');
	});
});
