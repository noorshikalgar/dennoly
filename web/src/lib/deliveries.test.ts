import { describe, expect, it } from 'vitest';
import { billText, daysLabel, parseQty, qtyText, qtyWithUnit } from './deliveries';
import type { Bill, Delivery } from './types';

describe('quantities', () => {
	it('reads as people say them', () => {
		expect([1000, 1500, 500, 2250, 0].map(qtyText)).toEqual(['1', '1½', '½', '2.25', '0']);
		expect(qtyWithUnit(1500, 'litre')).toBe('1½ L');
	});

	it('takes what people type', () => {
		expect(parseQty('1.5')).toBe(1500);
		expect(parseQty('1,5')).toBe(1500);
		expect(parseQty('१.५')).toBe(1500);
		expect(parseQty('½')).toBe(500);
		expect(parseQty('2')).toBe(2000);
		expect(parseQty('abc')).toBeNull();
		expect(parseQty('101')).toBeNull();
		expect(parseQty('')).toBeNull();
	});

	it('names the delivery days', () => {
		expect(daysLabel(127)).toBe('every day');
		expect(daysLabel(63)).toBe('every day but Sun');
		expect(daysLabel(1 | 4 | 16)).toBe('Mon, Wed, Fri');
	});
});

describe('the bill', () => {
	const milk = { name: 'Cow milk', unit: 'litre', price_kind: 'per_unit' } as Delivery;
	const bill: Bill = {
		month: '2026-11',
		price_kind: 'per_unit',
		runs: [
			{ from: '2026-11-01', to: '2026-11-04', days: 4, qty: 1000, price: 6200, amount: 24800 },
			{ from: '2026-11-05', to: '2026-11-05', days: 1, qty: 2500, price: 6200, amount: 15500 }
		],
		units: 6500,
		delivered_days: 5,
		paused_days: 5,
		skipped_days: 0,
		changed_days: 1,
		exact: 40300,
		rounding: 0,
		total: 40300
	};

	it('lists the days and the total for the vendor', () => {
		expect(billText(milk, bill, null, 'Kulkarni family').split('\n')).toEqual([
			'*Cow milk · November 2026*',
			'',
			'1–4 Nov: 1 L × 4 days at ₹62 = ₹248',
			'5 Nov: 2½ L at ₹62 = ₹155',
			'',
			'In all: 6½ L',
			'Paused 5 days',
			'',
			'*Total: ₹403*',
			'',
			'— Kulkarni family'
		]);
	});
});
