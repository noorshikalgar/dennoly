import type { AdminUser, BackupFile, BackupInfo, DayMark, Delivery, DeliveryInput, Helper, HelperInput, Me, Member, MoneyItem, MoneyKind, PaidBy, Progress, SlipView, Terms, Usual, YearView } from './types';

export class ApiError extends Error {
	constructor(
		public status: number,
		public code: string,
		message: string
	) {
		super(message);
	}
}

export async function request<T>(method: string, path: string, body?: unknown): Promise<T> {
	const res = await fetch(`/api${path}`, {
		method,
		headers: body !== undefined ? { 'content-type': 'application/json' } : undefined,
		body: body !== undefined ? JSON.stringify(body) : undefined,
		credentials: 'same-origin'
	});
	if (!res.ok) {
		let code = 'error';
		let message = res.statusText;
		try {
			const data = await res.json();
			code = data.error ?? code;
			message = data.message ?? message;
		} catch {
			/* not JSON */
		}
		throw new ApiError(res.status, code, message);
	}
	return res.status === 204 ? (undefined as T) : res.json();
}

export const get = <T>(p: string) => request<T>('GET', p);
export const post = <T>(p: string, b?: unknown) => request<T>('POST', p, b ?? {});
export const patch = <T>(p: string, b: unknown) => request<T>('PATCH', p, b);
export const put = <T>(p: string, b?: unknown) => request<T>('PUT', p, b ?? {});
export const del = <T>(p: string) => request<T>('DELETE', p);

export const api = {
	setupStatus: () => get<{ needs_setup: boolean; version: string }>('/setup'),
	setup: (b: { username: string; display_name: string; password: string; locale: string; household?: string }) =>
		post<Me>('/setup', b),
	login: (username: string, password: string) => post<Me>('/auth/login', { username, password }),
	logout: () => post('/auth/logout'),
	me: () => get<Me>('/me'),
	updateMe: (b: Partial<Pick<Me, 'display_name' | 'locale' | 'theme' | 'tour_seen' | 'checklist_hidden'>>) => patch<Me>('/me', b),
	progress: () => get<Progress>('/me/progress'),
	changePassword: (current: string, next: string) => post('/me/password', { current, new: next }),
	members: () => get<Member[]>('/members'),

	helpers: (month?: string) => get<Helper[]>(`/helpers?${query({ month })}`),
	helper: (id: string, month?: string) => get<Helper>(`/helpers/${id}?${query({ month })}`),
	saveHelper: (id: string, b: HelperInput) => put<Helper>(`/helpers/${id}`, b),
	deleteHelper: (id: string) => del(`/helpers/${id}`),
	saveTerms: (id: string, month: string, b: Terms) => put<Helper>(`/helpers/${id}/terms/${month}`, b),
	deleteTerms: (id: string, month: string) => del<Helper>(`/helpers/${id}/terms/${month}`),

	attendance: (month: string, helper?: string) => get<DayMark[]>(`/attendance?${query({ month, helper })}`),

	money: (id: string) => get<MoneyItem[]>(`/helpers/${id}/money`),
	saveMoney: (id: string, mid: string, b: { kind: MoneyKind; date: string; amount: number; month?: string; instalment?: number; note?: string | null }) =>
		put<MoneyItem>(`/helpers/${id}/money/${mid}`, b),
	deleteMoney: (id: string, mid: string) => del(`/helpers/${id}/money/${mid}`),
	slip: (id: string, month: string) => get<SlipView>(`/helpers/${id}/slip?${query({ month })}`),
	slips: (month: string) => get<SlipView[]>(`/slips?${query({ month })}`),
	pay: (id: string, month: string, b: { paid_on: string; method: PaidBy }) => put<SlipView>(`/helpers/${id}/payouts/${month}`, b),
	reopen: (id: string, month: string) => del<SlipView>(`/helpers/${id}/payouts/${month}`),

	deliveries: (month?: string) => get<Delivery[]>(`/deliveries?${query({ month })}`),
	delivery: (id: string, month?: string) => get<Delivery>(`/deliveries/${id}?${query({ month })}`),
	saveDelivery: (id: string, b: DeliveryInput) => put<Delivery>(`/deliveries/${id}`, b),
	deleteDelivery: (id: string) => del(`/deliveries/${id}`),
	saveUsual: (id: string, from: string, b: Usual) => put<Delivery>(`/deliveries/${id}/usual/${from}`, b),
	deleteUsual: (id: string, from: string) => del<Delivery>(`/deliveries/${id}/usual/${from}`),
	payDelivery: (id: string, month: string, b: { paid_on: string; method: PaidBy }) => put<Delivery>(`/deliveries/${id}/payments/${month}`, b),
	reopenDelivery: (id: string, month: string) => del<Delivery>(`/deliveries/${id}/payments/${month}`),
	year: (year: number) => get<YearView>(`/year?${query({ year })}`),
	bills: (month: string) => get<Delivery[]>(`/bills?${query({ month })}`),

	adminUsers: () => get<AdminUser[]>('/admin/users'),
	adminCreate: (b: { username: string; display_name: string; password: string; role: string; locale?: string }) =>
		post<AdminUser>('/admin/users', b),
	adminUpdate: (id: string, b: Record<string, unknown>) => patch<AdminUser>(`/admin/users/${id}`, b),
	adminDelete: (id: string) => del(`/admin/users/${id}`),
	adminSettings: (b: { household?: string }) => patch('/admin/settings', b),

	backups: () => get<BackupInfo>('/admin/backups'),
	backupNow: () => post<BackupFile>('/admin/backups'),
	backupUrl: (name: string) => `/api/admin/backups/${encodeURIComponent(name)}`
};

/** A query string from the defined values of an object. */
export function query(params: Record<string, string | number | undefined | null>): string {
	const q = new URLSearchParams();
	for (const [k, v] of Object.entries(params)) if (v !== undefined && v !== null && v !== '') q.set(k, String(v));
	return q.toString();
}
