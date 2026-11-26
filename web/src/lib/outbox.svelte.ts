// Changes made without a connection wait here and are sent, in order, when
// the network is back.
//
// Only requests that are safe to repeat go through the outbox: they carry
// ids made by the app (PUT /entries/{id}, PUT /lists/{l}/items/{i}, ...), so
// sending one twice changes nothing. The queue lives in IndexedDB, so it
// survives closing the app, and each change remembers who made it.

import { ApiError, request } from './api';

export interface QueuedOp {
	seq?: number;
	user: string;
	method: 'PUT' | 'DELETE';
	path: string;
	body?: unknown;
	/** What the person sees in the waiting list ("₹250 · Groceries"). */
	label: string;
	at: number;
}

export const outbox = $state({
	/** This person's waiting changes, oldest first. */
	ops: [] as QueuedOp[],
	online: typeof navigator === 'undefined' ? true : navigator.onLine,
	syncing: false
});

let user: string | null = null;
let onSynced: () => void = () => {};
let onDropped: (op: QueuedOp, e: ApiError) => void = () => {};

// ---- IndexedDB ------------------------------------------------------------------------

const DB = 'dennoly';
const STORE = 'outbox';
let dbPromise: Promise<IDBDatabase> | null = null;

function db(): Promise<IDBDatabase> {
	dbPromise ??= new Promise((resolve, reject) => {
		const req = indexedDB.open(DB, 1);
		req.onupgradeneeded = () => req.result.createObjectStore(STORE, { keyPath: 'seq', autoIncrement: true });
		req.onsuccess = () => resolve(req.result);
		req.onerror = () => reject(req.error);
	});
	return dbPromise;
}

async function tx<T>(mode: IDBTransactionMode, run: (store: IDBObjectStore) => IDBRequest<T> | void): Promise<T | undefined> {
	const d = await db();
	return new Promise((resolve, reject) => {
		const t = d.transaction(STORE, mode);
		const req = run(t.objectStore(STORE));
		t.oncomplete = () => resolve(req ? req.result : undefined);
		t.onerror = () => reject(t.error);
	});
}

async function all(): Promise<QueuedOp[]> {
	return ((await tx('readonly', (s) => s.getAll())) as QueuedOp[] | undefined) ?? [];
}

async function refresh() {
	const ops = await all();
	outbox.ops = ops.filter((o) => o.user === user).sort((a, b) => (a.seq ?? 0) - (b.seq ?? 0));
}

// ---- sending ----------------------------------------------------------------------------

/** No connection (fetch itself failed), as opposed to the server saying no. */
export function isOffline(e: unknown): boolean {
	return e instanceof TypeError;
}

/**
 * Sends a change now, or keeps it for later when there is no connection.
 * The server's answer is returned when it was sent; `null` when it waits.
 */
export async function send<T>(method: 'PUT' | 'DELETE', path: string, body: unknown, label: string): Promise<T | null> {
	try {
		const result = await request<T>(method, path, body);
		outbox.online = true;
		return result;
	} catch (e) {
		if (!isOffline(e) || !user) throw e;
		outbox.online = false;
		await enqueue({ user, method, path, body, label, at: Date.now() });
		return null;
	}
}

async function enqueue(op: QueuedOp) {
	// A newer change to the same thing replaces the waiting one.
	const old = (await all()).filter((o) => o.user === op.user && o.path === op.path);
	await tx('readwrite', (s) => {
		for (const o of old) s.delete(o.seq!);
		s.add(op);
	});
	await refresh();
}

/** Sends what is waiting, oldest first. Stops at the first sign of no connection. */
export async function flush(): Promise<void> {
	if (outbox.syncing || !user || outbox.ops.length === 0) return;
	outbox.syncing = true;
	let sent = 0;
	try {
		for (const op of [...outbox.ops]) {
			try {
				await request(op.method, op.path, op.body);
				sent++;
			} catch (e) {
				if (isOffline(e)) {
					outbox.online = false;
					break;
				}
				// Signed out meanwhile: keep everything for after signing in.
				if (e instanceof ApiError && e.status === 401) break;
				// The server will never take it (deleted meanwhile, no longer
				// allowed...): drop it and say so. A 5xx might pass later.
				if (e instanceof ApiError && e.status >= 500) break;
				// Deleting what is already gone is what was wanted.
				const gone = op.method === 'DELETE' && e instanceof ApiError && e.status === 404;
				if (e instanceof ApiError && !gone) onDropped(op, e);
			}
			await tx('readwrite', (s) => s.delete(op.seq!));
		}
		if (sent) outbox.online = true;
	} finally {
		await refresh();
		outbox.syncing = false;
	}
	if (sent) onSynced();
}

/** Waiting changes under a path ("/lists/<id>/items/"), oldest first. */
export function pendingUnder(prefix: string): QueuedOp[] {
	return outbox.ops.filter((o) => o.path.startsWith(prefix));
}

// ---- lifetime -----------------------------------------------------------------------------

let timer: ReturnType<typeof setInterval> | null = null;

/** Starts the outbox for the signed-in person. */
export async function startOutbox(userId: string, hooks: { synced: () => void; dropped: (op: QueuedOp, e: ApiError) => void }) {
	user = userId;
	onSynced = hooks.synced;
	onDropped = hooks.dropped;
	try {
		await refresh();
	} catch {
		return; // no IndexedDB (private mode in some browsers): writes simply need a connection
	}
	if (!timer) {
		window.addEventListener('online', () => {
			outbox.online = true;
			flush();
		});
		window.addEventListener('offline', () => (outbox.online = false));
		// Phones do not always say when the network comes back.
		timer = setInterval(() => outbox.ops.length && flush(), 20_000);
	}
	flush();
}

/** Forgets this person's waiting changes (on signing out). */
export async function clearOutbox() {
	const mine = outbox.ops.map((o) => o.seq!);
	try {
		await tx('readwrite', (s) => mine.forEach((seq) => s.delete(seq)));
	} catch {
		/* nothing stored */
	}
	outbox.ops = [];
	user = null;
}

/** Drops the service worker's copy of API answers, so nothing of one person stays for the next. */
export async function clearApiCache() {
	try {
		await caches.delete('dennoly-api');
	} catch {
		/* no Cache Storage */
	}
}
