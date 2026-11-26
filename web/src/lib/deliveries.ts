// What the app needs to show deliveries: kinds with icons and their usual
// unit, quantities in words, delivery days, and the bill as lines and text.

import { Croissant, Droplets, Egg, Flower2, GlassWater, Milk, Newspaper, Package, Shirt } from '@lucide/svelte';
import type { Component } from 'svelte';
import { formatDate, formatMoney, localDigits, monthLabel } from './format';
import { WEEKDAYS, weekdayName } from './helpers';
import { t, type MessageKey } from './i18n/index.svelte';
import { methodLabel } from './slip';
import type { Bill, Delivery, DeliveryKind, DeliveryPayment, Unit } from './types';

export const DELIVERY_KINDS: { key: DeliveryKind; icon: Component; label: MessageKey; unit: Unit; price: 'per_unit' | 'monthly' }[] = [
	{ key: 'milk', icon: Milk, label: 'dkind.milk', unit: 'litre', price: 'per_unit' },
	{ key: 'curd', icon: GlassWater, label: 'dkind.curd', unit: 'packet', price: 'per_unit' },
	{ key: 'newspaper', icon: Newspaper, label: 'dkind.newspaper', unit: 'piece', price: 'monthly' },
	{ key: 'ironing', icon: Shirt, label: 'dkind.ironing', unit: 'piece', price: 'per_unit' },
	{ key: 'water', icon: Droplets, label: 'dkind.water', unit: 'can', price: 'per_unit' },
	{ key: 'flowers', icon: Flower2, label: 'dkind.flowers', unit: 'bunch', price: 'per_unit' },
	{ key: 'eggs', icon: Egg, label: 'dkind.eggs', unit: 'piece', price: 'per_unit' },
	{ key: 'bread', icon: Croissant, label: 'dkind.bread', unit: 'packet', price: 'per_unit' },
	{ key: 'other', icon: Package, label: 'dkind.other', unit: 'piece', price: 'per_unit' }
];

export const UNITS: Unit[] = ['litre', 'kg', 'packet', 'piece', 'can', 'bunch'];
const UNIT_LABEL: Record<Unit, MessageKey> = {
	litre: 'unit.litre',
	kg: 'unit.kg',
	packet: 'unit.packet',
	piece: 'unit.piece',
	can: 'unit.can',
	bunch: 'unit.bunch'
};
export const unitLabel = (u: Unit) => t(UNIT_LABEL[u]);
/** The unit as a word, for prices: "a litre", "a piece". */
export const unitWord = (u: Unit) => t(`unitw.${u}` as MessageKey);

export function deliveryKind(key: DeliveryKind) {
	return DELIVERY_KINDS.find((k) => k.key === key) ?? DELIVERY_KINDS[DELIVERY_KINDS.length - 1];
}

/** The +/− step for a unit: half litres and kilos, whole everything else. */
export const stepOf = (u: Unit) => (u === 'litre' || u === 'kg' ? 500 : 1000);

/** 1500 → "1½", 2250 → "2.25", 1000 → "1". */
export function qtyText(qty: number): string {
	const whole = Math.floor(qty / 1000);
	const rest = qty % 1000;
	if (rest === 0) return String(whole);
	if (rest === 500) return whole ? `${whole}½` : '½';
	return String(qty / 1000);
}

/** "1½ L", "2 packets", in the app's language. */
export const qtyWithUnit = (qty: number, u: Unit) => t('dqty', { n: qtyText(qty), unit: unitLabel(u) });

/** "2.5", "1,5" or "१.५" typed by a person → thousandths, or null. */
export function parseQty(raw: string): number | null {
	let s = raw.trim().replace(',', '.');
	const dev = '०१२३४५६७८९';
	for (let i = 0; i < 10; i++) s = s.replaceAll(dev[i], String(i));
	s = s.replace('½', '.5');
	if (!/^\d{0,3}(\.\d{1,3})?$/.test(s) || s === '' || s === '.') return null;
	const n = Math.round(Number(s) * 1000);
	return n >= 0 && n <= 100_000 ? n : null;
}

export const ALL_DAYS = 0b111_1111;
export const delivers = (bits: number, day: number) => (bits & (1 << day)) !== 0;

/** "Every day", "Mon–Sat" style, or the days listed. */
export function daysLabel(bits: number): string {
	if (bits === ALL_DAYS) return t('ddays.daily');
	const on = WEEKDAYS.filter((d) => delivers(bits, d));
	if (on.length === 6) return t('ddays.except', { day: weekdayName(WEEKDAYS.find((d) => !delivers(bits, d))!) });
	return on.map((d) => weekdayName(d)).join(', ');
}

/** "₹62 a litre" or "₹300 a month". */
export function priceLabel(d: Pick<Delivery, 'price_kind' | 'unit'>, price: number, currency = 'INR'): string {
	const amount = formatMoney(price, currency);
	return d.price_kind === 'monthly' ? t('helpers.perMonth', { amount }) : t('dprice.perUnit', { amount, unit: unitWord(d.unit) });
}

/** The line under an item's name: "1 L every day · ₹62 a litre". */
export function usualLine(d: Delivery, currency = 'INR'): string {
	const parts = [];
	if (d.price_kind === 'per_unit' || d.usual.qty !== 1000) parts.push(`${qtyWithUnit(d.usual.qty, d.unit)} · ${daysLabel(d.usual.days)}`);
	else parts.push(daysLabel(d.usual.days));
	parts.push(priceLabel(d, d.usual.price, currency));
	return parts.join(' · ');
}

const dayRange = (from: string, to: string) => {
	const a = Number(from.slice(8)), b = Number(to.slice(8));
	return a === b ? String(a) : `${a}–${b}`;
};

export interface BillRow {
	label: string;
	detail: string;
	amount: number;
}

export function billRows(d: Pick<Delivery, 'price_kind' | 'unit'>, b: Bill, currency = 'INR'): BillRow[] {
	const month = monthLabel(b.month, 'short').replace(/\s*\d{4}$/, '');
	return b.runs.map((r) => ({
		label: `${dayRange(r.from, r.to)} ${month}`,
		detail:
			b.price_kind === 'monthly'
				? t('dbill.monthlyRun', { n: r.days, price: priceLabel(d, r.price, currency) })
				: r.days > 1
					? t('dbill.run', { qty: qtyWithUnit(r.qty, d.unit), n: r.days, price: formatMoney(r.price, currency) })
					: t('dbill.one', { qty: qtyWithUnit(r.qty, d.unit), price: formatMoney(r.price, currency) }),
		amount: r.amount
	}));
}

/** The bill as a WhatsApp message to the vendor. */
export function billText(d: Delivery, b: Bill, payment: DeliveryPayment | null, household: string | null, currency = 'INR'): string {
	const lines = [`*${d.name} · ${monthLabel(b.month)}*`, ''];
	for (const r of billRows(d, b, currency)) lines.push(`${r.label}: ${r.detail} = ${formatMoney(r.amount, currency)}`);
	if (b.price_kind === 'per_unit') lines.push('', t('dbill.totalUnits', { qty: qtyWithUnit(b.units, d.unit) }));
	if (b.paused_days) lines.push(t('dbill.pausedN', { n: b.paused_days }));
	if (b.rounding) lines.push(`${t('slip.rounding')}: ${formatMoney(b.rounding, currency)}`);
	lines.push('', `*${t('dbill.total')}: ${formatMoney(b.total, currency)}*`);
	if (payment) lines.push(t('slip.paidOn', { date: formatDate(payment.paid_on), method: methodLabel(payment.method) }) + ' ✓');
	if (household) lines.push('', `— ${household}`);
	return localDigits(lines.join('\n'));
}
