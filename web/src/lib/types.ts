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
