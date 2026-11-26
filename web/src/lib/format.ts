import { INTL_LOCALE, currentLocale } from './i18n/index.svelte';
import type { Paise } from './types';

const intl = () => INTL_LOCALE[currentLocale()];

// ---- money -----------------------------------------------------------------

/** ₹1,23,456.50 (Indian grouping in every language). Whole rupees drop the paise. */
export function formatMoney(paise: Paise, currency = 'INR', opts: { sign?: boolean } = {}): string {
	const value = paise / 100;
	const whole = Number.isInteger(value);
	const text = new Intl.NumberFormat(intl(), {
		style: 'currency',
		currency,
		minimumFractionDigits: whole ? 0 : 2,
		maximumFractionDigits: 2,
		signDisplay: opts.sign ? 'exceptZero' : 'auto'
	}).format(value);
	return text;
}

/** ₹1.2L, ₹45K: for chart labels and tight spaces. */
export function formatMoneyShort(paise: Paise, currency = 'INR'): string {
	return new Intl.NumberFormat(intl(), {
		style: 'currency',
		currency,
		notation: 'compact',
		maximumFractionDigits: 1
	}).format(paise / 100);
}

const DEVANAGARI_DIGITS = '०१२३४५६७८९';

/**
 * Reads an amount typed by a person: "1,234.50", "₹ 500", "500.5", also with
 * Devanagari digits (५००). Returns paise, or null when it is not a valid
 * positive amount with at most two decimals.
 */
export function parseAmount(raw: string): Paise | null {
	let text = raw.trim();
	for (let d = 0; d < 10; d++) text = text.replaceAll(DEVANAGARI_DIGITS[d], String(d));
	text = text.replace(/[₹,\s]/g, '').replace(/^rs\.?/i, '');
	if (!/^(\d{1,10}(\.\d{0,2})?|\.\d{1,2})$/.test(text)) return null;
	const [rupees, fraction = ''] = text.split('.');
	const paise = Number(rupees || '0') * 100 + Number((fraction + '00').slice(0, 2));
	return paise > 0 ? paise : null;
}

/** Paise as plain text for an input box: 12345650 → "123456.5". */
export function amountInputValue(paise: Paise): string {
	const rupees = Math.trunc(paise / 100);
	const rest = paise % 100;
	return rest ? `${rupees}.${String(rest).padStart(2, '0').replace(/0$/, '')}` : String(rupees);
}

/**
 * A message in the digits of the language in use: Marathi writes numbers in
 * Devanagari (₹४,७००), so "6, 7 Nov" must become "६, ७" there too.
 */
export function localDigits(text: string): string {
	const zero = new Intl.NumberFormat(intl()).format(0);
	if (zero === '0') return text;
	const base = zero.codePointAt(0)!;
	return text.replace(/[0-9]/g, (d) => String.fromCodePoint(base + Number(d)));
}

// ---- dates and months --------------------------------------------------------

/** Today as YYYY-MM-DD in the device's own time zone. */
export function today(): string {
	const d = new Date();
	return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
}

/** This month as YYYY-MM. */
export function thisMonth(): string {
	return today().slice(0, 7);
}

export function shiftMonth(month: string, n: number): string {
	const [y, m] = month.split('-').map(Number);
	const index = y * 12 + (m - 1) + n;
	return `${Math.floor(index / 12)}-${String((index % 12) + 1).padStart(2, '0')}`;
}

export function isMonth(s: string | null | undefined): s is string {
	return !!s && /^\d{4}-(0[1-9]|1[0-2])$/.test(s);
}

/** "November 2026" (or "नवंबर 2026"). */
export function monthLabel(month: string, style: 'long' | 'short' = 'long'): string {
	const [y, m] = month.split('-').map(Number);
	return new Intl.DateTimeFormat(intl(), { month: style, year: 'numeric' }).format(new Date(y, m - 1, 1));
}

/** Just the month's name ("Nov"), for lists that show the year apart. */
export function monthName(month: string, style: 'long' | 'short' = 'short'): string {
	const [y, m] = month.split('-').map(Number);
	return new Intl.DateTimeFormat(intl(), { month: style }).format(new Date(y, m - 1, 1));
}

/** A YYYY-MM-DD date as a local date (no time zone shift). */
export function localDate(ymd: string): Date {
	const [y, m, d] = ymd.split('-').map(Number);
	return new Date(y, m - 1, d);
}

/** "Mon, 24 Nov" */
export function dayLabel(ymd: string): string {
	return new Intl.DateTimeFormat(intl(), { weekday: 'short', day: 'numeric', month: 'short' }).format(localDate(ymd));
}

/** "10 Nov", or "10 Nov 2025" for a date in another year. */
export function formatDate(iso: string): string {
	const date = iso.length === 10 ? localDate(iso) : new Date(iso);
	const sameYear = date.getFullYear() === new Date().getFullYear();
	return new Intl.DateTimeFormat(intl(), { day: 'numeric', month: 'short', year: sameYear ? undefined : 'numeric' }).format(date);
}

export function formatDateTime(iso: string): string {
	return new Intl.DateTimeFormat(intl(), { dateStyle: 'medium', timeStyle: 'short' }).format(new Date(iso));
}

/** "2 hours ago", "yesterday", or a date for anything older than a week. */
export function relativeTime(iso: string, style: 'long' | 'short' = 'long'): string {
	const diff = (Date.parse(iso) - Date.now()) / 1000;
	const rtf = new Intl.RelativeTimeFormat(intl(), { numeric: 'auto', style });
	const abs = Math.abs(diff);
	if (abs < 45) return rtf.format(0, 'second');
	if (abs < 3600) return rtf.format(Math.round(diff / 60), 'minute');
	if (abs < 86400) return rtf.format(Math.round(diff / 3600), 'hour');
	if (abs < 7 * 86400) return rtf.format(Math.round(diff / 86400), 'day');
	return formatDate(iso);
}
