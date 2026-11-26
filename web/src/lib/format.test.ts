import { describe, expect, it } from 'vitest';
import { amountInputValue, formatMoney, isMonth, parseAmount, shiftMonth } from './format';

describe('amounts', () => {
	it('reads what people type into paise', () => {
		expect(parseAmount('250')).toBe(25000);
		expect(parseAmount('1,23,456.5')).toBe(12345650);
		expect(parseAmount('  ₹ 99.99 ')).toBe(9999);
		expect(parseAmount('.5')).toBe(50);
		expect(parseAmount('२५०')).toBe(25000);
	});

	it('refuses what is not an amount', () => {
		for (const bad of ['', '0', '-5', 'abc', '1.234', '1e5']) expect(parseAmount(bad), bad).toBeNull();
	});

	it('round-trips through the input box', () => {
		for (const p of [100, 12345650, 50, 9999]) expect(parseAmount(amountInputValue(p))).toBe(p);
	});

	it('shows Indian grouping and drops whole paise', () => {
		expect(formatMoney(12345600)).toBe('₹1,23,456');
		expect(formatMoney(12345650)).toBe('₹1,23,456.50');
	});
});

describe('months', () => {
	it('moves across years', () => {
		expect(shiftMonth('2026-11', 2)).toBe('2027-01');
		expect(shiftMonth('2026-01', -1)).toBe('2025-12');
		expect(shiftMonth('2026-03', -15)).toBe('2024-12');
	});

	it('checks the shape', () => {
		expect(isMonth('2026-11')).toBe(true);
		expect(isMonth('2026-13')).toBe(false);
		expect(isMonth('26-11')).toBe(false);
		expect(isMonth(null)).toBe(false);
	});
});
