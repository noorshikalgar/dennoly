export type Locale = 'en' | 'hi' | 'mr';
export type ThemeChoice = 'system' | 'light' | 'dark' | 'saffron';
export type Role = 'admin' | 'member';

export interface Me {
	id: string;
	username: string;
	display_name: string;
	role: Role;
	locale: Locale;
	theme: ThemeChoice;
	avatar_color: string;
	household: string | null;
	currency: string;
	/** The welcome tour has been seen or skipped. */
	tour_seen: boolean;
	/** The getting-started checklist was put away. */
	checklist_hidden: boolean;
}

/** How far the family has got, for the getting-started checklist. */
export interface Progress {
	members: number;
	helpers: number;
	deliveries: number;
}

export interface Member {
	id: string;
	username: string;
	display_name: string;
	avatar_color: string;
}

export interface AdminUser {
	id: string;
	username: string;
	display_name: string;
	role: Role;
	avatar_color: string;
	disabled: boolean;
	created_at: string;
	last_seen_at: string | null;
}

/** Money is always whole paise (100 = ₹1). */
export type Paise = number;

export type PayMethod = 'cash' | 'upi' | 'card' | 'bank';

// ---- Helpers -----------------------------------------------------------------

export type Work = 'maid' | 'cook' | 'cook_clean' | 'driver' | 'cleaner' | 'nanny' | 'gardener' | 'watchman' | 'other';
export type PayKind = 'monthly' | 'per_visit';

export interface Terms {
	pay_kind: PayKind;
	/** The month's salary, or the rate per visit. */
	amount: Paise;
	/** Days off each week as bits: Monday is 1, Tuesday 2, ... Sunday 64. */
	week_offs: number;
	paid_leaves: number;
	/** Pay for an extra visit; null means a day's pay. */
	extra_rate: Paise | null;
}

export interface TermsFrom extends Terms {
	from_month: string;
}

export interface Estimate {
	employed_days: number;
	working_days: number;
	amount: Paise;
}

/** A month's days for one helper; leave and visits in half days. */
export interface MonthDays {
	employed_days: number;
	working_days: number;
	absent: number;
	half: number;
	extra: number;
	leave_halves: number;
	paid_halves: number;
	unpaid_halves: number;
	visit_halves: number;
}

export type MarkKind = 'absent' | 'half' | 'extra';

/** A day that was not a normal working day. */
export interface DayMark {
	helper_id: string;
	date: string;
	kind: MarkKind;
	note: string | null;
	marked_by: string | null;
	marked_at: string;
}

export interface Helper {
	id: string;
	name: string;
	work: Work;
	/** Digits with the country code, for wa.me and tel: links. */
	phone: string | null;
	color: string;
	start_date: string;
	end_date: string | null;
	note: string | null;
	/** The language their slip is sent in; null: the sender's. */
	language: Locale | null;
	active: boolean;
	terms: TermsFrom;
	estimate: Estimate;
	/** The asked month's attendance, counted. */
	days: MonthDays;
	history?: TermsFrom[];
	created_at: string;
	updated_at: string;
}

export interface HelperInput {
	name: string;
	work: Work;
	phone: string | null;
	start_date: string;
	end_date: string | null;
	note: string | null;
	language?: Locale | null;
	terms?: Terms;
}

// ---- Money and slips ------------------------------------------------------------

export type MoneyKind = 'advance' | 'loan' | 'bonus' | 'deduction';

export interface MoneyItem {
	id: string;
	date: string;
	kind: MoneyKind;
	amount: Paise;
	/** The month it counts in, or (advances, loans) starts coming back. */
	month: string;
	instalment: Paise;
	note: string | null;
	/** Advances and loans: still to come back after this month. */
	remaining: Paise;
	last_month: string;
}

export interface SlipLine {
	id: string;
	kind: MoneyKind;
	date: string;
	amount: Paise;
	note: string | null;
	remaining: Paise;
}

export interface Slip {
	month: string;
	pay_kind: PayKind;
	rate: Paise;
	days: MonthDays;
	paid_leaves: number;
	base: Paise;
	leave_deduction: Paise;
	extra_rate: Paise;
	extras: Paise;
	bonuses: SlipLine[];
	deductions: SlipLine[];
	recoveries: SlipLine[];
	exact: Paise;
	rounding: Paise;
	total: Paise;
}

export type PaidBy = 'cash' | 'upi' | 'bank';

export interface Payout {
	amount: Paise;
	paid_on: string;
	method: PaidBy;
	paid_by: string | null;
	paid_at: string;
	/** What was still owed and became next month's advance. */
	carried: Paise | null;
}

export interface SlipView {
	helper_id: string;
	slip: Slip;
	payout: Payout | null;
}

// ---- Deliveries -------------------------------------------------------------------

export type DeliveryKind = 'milk' | 'curd' | 'newspaper' | 'ironing' | 'water' | 'flowers' | 'eggs' | 'bread' | 'other';
export type Unit = 'litre' | 'kg' | 'packet' | 'piece' | 'can' | 'bunch';
export type PriceKind = 'per_unit' | 'monthly';

/** Quantity (thousandths of the unit), delivery days (bits, Monday = 1) and price, from a date. */
export interface Usual {
	qty: number;
	days: number;
	price: Paise;
}

export interface UsualFrom extends Usual {
	from: string;
}

export interface BillRun {
	from: string;
	to: string;
	days: number;
	qty: number;
	price: Paise;
	amount: Paise;
}

export interface Bill {
	month: string;
	price_kind: PriceKind;
	runs: BillRun[];
	units: number;
	delivered_days: number;
	paused_days: number;
	skipped_days: number;
	changed_days: number;
	exact: Paise;
	rounding: Paise;
	total: Paise;
}

export interface DeliveryPause {
	id: string;
	from: string;
	to: string;
	note: string | null;
}

export interface DeliveryPayment {
	amount: Paise;
	paid_on: string;
	method: PaidBy;
	paid_by: string | null;
	paid_at: string;
}

export interface Delivery {
	id: string;
	name: string;
	kind: DeliveryKind;
	unit: Unit;
	vendor: string | null;
	vendor_phone: string | null;
	price_kind: PriceKind;
	start_date: string;
	end_date: string | null;
	note: string | null;
	language: Locale | null;
	usual: UsualFrom;
	today: { date: string; qty: number; paused: boolean; changed: boolean } | null;
	bill: Bill;
	payment: DeliveryPayment | null;
	history?: UsualFrom[];
	pauses?: DeliveryPause[];
	/** [date, qty] for the asked month's changed days. */
	changes?: [string, number][];
	updated_at: string;
}

export interface DeliveryInput {
	name: string;
	kind: DeliveryKind;
	unit: Unit;
	vendor: string | null;
	vendor_phone: string | null;
	price_kind: PriceKind;
	start_date: string;
	end_date: string | null;
	note: string | null;
	language?: Locale | null;
	usual?: Usual;
}

// ---- The year -------------------------------------------------------------------

export interface YearView {
	year: number;
	months: string[];
	helpers: {
		id: string;
		name: string;
		color: string;
		total: Paise;
		paid: Paise;
		absent: number;
		half: number;
		extra: number;
		months: { month: string; total: Paise; paid: boolean; absent: number; half: number; extra: number }[];
	}[];
	deliveries: {
		id: string;
		name: string;
		kind: DeliveryKind;
		unit: Unit;
		total: Paise;
		units: number;
		months: { month: string; total: Paise; units: number; paid: boolean }[];
	}[];
}

// ---- Backups -----------------------------------------------------------------

export interface BackupFile {
	name: string;
	size: number;
	created_at: string;
}

export interface BackupInfo {
	every_hours: number;
	keep: number;
	items: BackupFile[];
}
