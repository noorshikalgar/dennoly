// The app's sections. The sidebar, the mobile drawer and the bottom bar all
// read this list, so a new section is added in one place.

import { CalendarRange, ContactRound, House, ReceiptIndianRupee, Settings, Truck, Users } from '@lucide/svelte';
import type { Component } from 'svelte';
import type { MessageKey } from './i18n/index.svelte';

export interface NavItem {
	href: string;
	label: MessageKey;
	/** Shorter label for the phone's bottom bar. */
	short?: MessageKey;
	icon: Component;
	/** Shown in the phone's bottom bar (at most five). */
	bottom?: boolean;
	adminOnly?: boolean;
	/** In the lower group of the sidebar. */
	secondary?: boolean;
	/** Shows a count from `alerts`. */
	badge?: string;
}

export const NAV: NavItem[] = [
	{ href: '/', label: 'nav.home', icon: House, bottom: true },
	{ href: '/helpers', label: 'nav.helpers', icon: ContactRound, bottom: true },
	{ href: '/deliveries', label: 'nav.deliveries', icon: Truck, bottom: true },
	{ href: '/month-end', label: 'nav.monthEnd', short: 'nav.monthEndShort', icon: ReceiptIndianRupee, bottom: true, badge: 'monthEnd' },
	{ href: '/year', label: 'nav.year', icon: CalendarRange, secondary: true },
	{ href: '/admin', label: 'nav.members', icon: Users, adminOnly: true, secondary: true },
	{ href: '/settings', label: 'nav.settings', icon: Settings, bottom: true, secondary: true }
];

export function isActive(href: string, path: string): boolean {
	return href === '/' ? path === '/' : path === href || path.startsWith(href + '/');
}
