// What the app needs to show helpers: the kinds of work with their icons,
// week offs as days, and pay in words.

import { Baby, Car, ChefHat, CookingPot, Shield, Sparkles, SprayCan, Sprout, UserRound } from '@lucide/svelte';
import type { Component } from 'svelte';
import type { TermsDraft } from './components/TermsFields.svelte';
import { amountInputValue, formatMoney, parseAmount } from './format';
import { INTL_LOCALE, currentLocale, t, type MessageKey } from './i18n/index.svelte';
import type { Helper, Terms, Work } from './types';

export const WORKS: { key: Work; icon: Component; label: MessageKey }[] = [
	{ key: 'maid', icon: Sparkles, label: 'work.maid' },
	{ key: 'cook', icon: ChefHat, label: 'work.cook' },
	{ key: 'cook_clean', icon: CookingPot, label: 'work.cookClean' },
	{ key: 'driver', icon: Car, label: 'work.driver' },
	{ key: 'cleaner', icon: SprayCan, label: 'work.cleaner' },
	{ key: 'nanny', icon: Baby, label: 'work.nanny' },
	{ key: 'gardener', icon: Sprout, label: 'work.gardener' },
	{ key: 'watchman', icon: Shield, label: 'work.watchman' },
	{ key: 'other', icon: UserRound, label: 'work.other' }
];

export function work(key: Work) {
	return WORKS.find((w) => w.key === key) ?? WORKS[WORKS.length - 1];
}

/** Monday first, as Indian calendars and the server's bits are. */
export const WEEKDAYS = [0, 1, 2, 3, 4, 5, 6];

/** The name of a weekday (0 = Monday) in the app's language. */
export function weekdayName(day: number, style: 'short' | 'long' | 'narrow' = 'short'): string {
	// 2 Nov 2026 was a Monday.
	return new Intl.DateTimeFormat(INTL_LOCALE[currentLocale()], { weekday: style }).format(new Date(2026, 10, 2 + day));
}

export const isOff = (bits: number, day: number) => (bits & (1 << day)) !== 0;
export const toggleOff = (bits: number, day: number) => bits ^ (1 << day);

/** "Off on Sun" / "Off on Sat, Sun" / "Comes on Wed, Sat" / "No weekly off". */
export function weekOffsLabel(bits: number): string {
	const days = WEEKDAYS.filter((d) => isOff(bits, d));
	if (!days.length) return t('helpers.noWeekOff');
	// Off most of the week (a cleaner who comes twice): say when they come.
	if (days.length > 3) return t('helpers.comesOn', { days: WEEKDAYS.filter((d) => !isOff(bits, d)).map((d) => weekdayName(d)).join(', ') });
	return t('helpers.offOn', { days: days.map((d) => weekdayName(d)).join(', ') });
}

/** "₹6,000 a month" or "₹300 a visit". */
export function payLabel(terms: Pick<Terms, 'pay_kind' | 'amount'>, currency = 'INR'): string {
	const amount = formatMoney(terms.amount, currency);
	return terms.pay_kind === 'monthly' ? t('helpers.perMonth', { amount }) : t('helpers.perVisit', { amount });
}

/** The details under a helper's name: week offs and paid leaves. */
export function termsLine(terms: Terms): string {
	const parts = [weekOffsLabel(terms.week_offs)];
	if (terms.pay_kind === 'monthly') parts.push(t('helpers.paidLeavesN', { n: terms.paid_leaves }));
	return parts.join(' · ');
}

/** Joined in the future: not with the household yet. */
export const notYetJoined = (h: Helper, todayYmd: string) => h.start_date > todayYmd;
/** Has an end date that has passed. */
export const hasLeft = (h: Helper, todayYmd: string) => !!h.end_date && h.end_date < todayYmd;

/** A WhatsApp chat with the helper (no message). */
export const whatsappChat = (phone: string) => `https://wa.me/${phone}`;
export const telLink = (phone: string) => `tel:+${phone}`;

/** +91 98765 43210, for showing a stored number. */
export function formatPhone(digits: string): string {
	if (digits.length === 12 && digits.startsWith('91')) return `+91 ${digits.slice(2, 7)} ${digits.slice(7)}`;
	return `+${digits}`;
}

// ---- the pay form ------------------------------------------------------------------


export function draftFrom(terms: Terms | null): TermsDraft {
	return terms
		? {
				pay_kind: terms.pay_kind,
				amount: amountInputValue(terms.amount),
				week_offs: terms.week_offs,
				paid_leaves: terms.paid_leaves,
				extra: terms.extra_rate ? amountInputValue(terms.extra_rate) : ''
			}
		: // A new helper: monthly, Sunday off, two paid leaves (the usual).
			{ pay_kind: 'monthly', amount: '', week_offs: 64, paid_leaves: 2, extra: '' };
}

/** The terms a draft describes, or the message saying what is wrong. */
export function termsFrom(draft: TermsDraft): Terms | { error: MessageKey } {
	const amount = parseAmount(draft.amount);
	if (amount === null) return { error: 'helpers.amountInvalid' };
	if (draft.week_offs === 0b111_1111) return { error: 'helpers.allOff' };
	let extra_rate: number | null = null;
	if (draft.extra.trim()) {
		extra_rate = parseAmount(draft.extra);
		if (extra_rate === null) return { error: 'helpers.amountInvalid' };
	}
	return {
		pay_kind: draft.pay_kind,
		amount,
		week_offs: draft.week_offs,
		paid_leaves: draft.pay_kind === 'monthly' ? draft.paid_leaves : 0,
		extra_rate
	};
}
