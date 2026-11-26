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
	terms?: Terms;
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
