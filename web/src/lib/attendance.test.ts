import { describe, expect, it } from 'vitest';
import { applyMark, employedOn, halves, isWeekOff, markOf, weekday, withPending } from './attendance.svelte';
import { outbox } from './outbox.svelte';
import type { DayMark, Helper } from './types';

const H = 'aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee';
const helper = {
	id: H,
	start_date: '2026-11-16',
	end_date: null,
	terms: { week_offs: 64 }
} as unknown as Helper;
const mark = (date: string, kind: DayMark['kind']): DayMark => ({ helper_id: H, date, kind, note: null, marked_by: null, marked_at: '' });

describe('days', () => {
	it('numbers weekdays from Monday', () => {
		expect(weekday('2026-11-23')).toBe(0); // Monday
		expect(weekday('2026-11-29')).toBe(6); // Sunday
	});

	it('knows the week off and the days with the household', () => {
		expect(isWeekOff(helper, '2026-11-29')).toBe(true);
		expect(isWeekOff(helper, '2026-11-24')).toBe(false);
		expect(employedOn(helper, '2026-11-15')).toBe(false);
		expect(employedOn(helper, '2026-11-16')).toBe(true);
	});

	it('writes half days', () => {
		expect([0, 1, 2, 3, 7].map(halves)).toEqual(['0', '½', '1', '1½', '3½']);
	});
});

describe('marks', () => {
	it('sets, replaces and clears a day', () => {
		let m = applyMark([], H, '2026-11-24', 'absent');
		m = applyMark(m, H, '2026-11-20', 'half');
		expect(m.map((x) => x.date)).toEqual(['2026-11-20', '2026-11-24']);
		m = applyMark(m, H, '2026-11-24', 'extra');
		expect(markOf(m, H, '2026-11-24')?.kind).toBe('extra');
		m = applyMark(m, H, '2026-11-24', null);
		expect(markOf(m, H, '2026-11-24')).toBeUndefined();
	});

	it('shows changes still waiting to be sent', () => {
		outbox.ops = [
			{ user: 'u', method: 'PUT', path: `/helpers/${H}/days/2026-11-25`, body: { kind: 'half', note: null }, label: '', at: 0 },
			{ user: 'u', method: 'DELETE', path: `/helpers/${H}/days/2026-11-20`, label: '', at: 0 },
			{ user: 'u', method: 'PUT', path: `/helpers/${H}`, body: {}, label: '', at: 0 }
		];
		const m = withPending([mark('2026-11-20', 'absent'), mark('2026-11-24', 'absent')]);
		expect(m.map((x) => [x.date, x.kind])).toEqual([
			['2026-11-24', 'absent'],
			['2026-11-25', 'half']
		]);
		outbox.ops = [];
	});
});
