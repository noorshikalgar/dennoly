// Data many screens share: the family's members, which month is being
// looked at, a signal that something changed, and what needs attention.

import { api } from './api';
import { isMonth, shiftMonth, thisMonth } from './format';
import type { Member } from './types';

export const data = $state<{ members: Member[]; loaded: boolean }>({
	members: [],
	loaded: false
});

/** Loads what every screen needs (once after sign-in, again after edits). */
export async function loadShared() {
	data.members = await api.members();
	data.loaded = true;
}

export function member(id: string | null | undefined): Member | undefined {
	return id ? data.members.find((m) => m.id === id) : undefined;
}

// ---- what is being looked at --------------------------------------------------

export const view = $state<{ month: string }>({ month: thisMonth() });

export function setMonth(month: string) {
	if (isMonth(month)) view.month = month;
}

/** Bumped after something is added, changed or deleted; pages reload. */
export const changes = $state({ version: 0 });

export function changed() {
	changes.version++;
}

// ---- what needs attention -----------------------------------------------------

/** Counts shown as badges in the navigation, by section. */
export const alerts = $state<Record<string, number>>({});

/** What is still unpaid from last month (slips and bills with something due). */
export async function refreshAlerts() {
	const last = shiftMonth(thisMonth(), -1);
	try {
		const [slips, bills] = await Promise.all([api.slips(last), api.bills(last)]);
		alerts.monthEnd =
			slips.filter((s) => !s.payout && s.slip.total > 0).length + bills.filter((b) => !b.payment && b.bill.total > 0).length;
	} catch {
		/* offline: keep what was shown */
	}
}
