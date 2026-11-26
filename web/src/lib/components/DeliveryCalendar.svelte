<script lang="ts">
	// One delivery's month: each day's quantity, changed days highlighted,
	// paused days marked. Tap a day to change it (works offline).
	import { ChevronLeft, ChevronRight, Minus, Plus } from '@lucide/svelte';
	import { reportError } from '$lib/actions';
	import { delivers, qtyText, qtyWithUnit, stepOf } from '$lib/deliveries';
	import { sendDay } from '$lib/delivery-sends';
	import { monthLabel, shiftMonth, today } from '$lib/format';
	import { WEEKDAYS, weekdayName } from '$lib/helpers';
	import { INTL_LOCALE, i18n, t } from '$lib/i18n/index.svelte';
	import { toast } from '$lib/stores.svelte';
	import type { Delivery } from '$lib/types';
	import Modal from './Modal.svelte';

	let {
		item,
		month,
		locked = false,
		onmonth,
		onchange
	}: { item: Delivery; month: string; locked?: boolean; onmonth: (m: string) => void; onchange: () => void } = $props();

	const todayYmd = today();
	const [y, m] = $derived(month.split('-').map(Number));
	const daysIn = $derived(new Date(y, m, 0).getDate());
	const lead = $derived((new Date(y, m - 1, 1).getDay() + 6) % 7);
	const dates = $derived(Array.from({ length: daysIn }, (_, i) => `${month}-${String(i + 1).padStart(2, '0')}`));

	/** Day changes made here, before the page reloads them. */
	let local = $state<Record<string, number | null>>({});
	$effect(() => {
		void item.updated_at;
		void month;
		local = {};
	});
	const changes = $derived.by(() => {
		const c = new Map(item.changes ?? []);
		for (const [d, q] of Object.entries(local)) {
			if (q === null) c.delete(d);
			else c.set(d, q);
		}
		return c;
	});

	const usualOn = (d: string) => [...(item.history ?? [item.usual])].reverse().find((u) => u.from <= d) ?? item.usual;
	const active = (d: string) => d >= item.start_date && (!item.end_date || d <= item.end_date);
	const paused = (d: string) => (item.pauses ?? []).some((p) => p.from <= d && d <= p.to);
	const weekday = (d: string) => (new Date(d + 'T00:00').getDay() + 6) % 7;
	function qtyOn(d: string): number {
		if (changes.has(d)) return changes.get(d)!;
		const u = usualOn(d);
		return delivers(u.days, weekday(d)) ? u.qty : 0;
	}

	let picking = $state<string | null>(null);
	let qty = $state(0);
	const longDay = (d: string) => new Date(d + 'T00:00').toLocaleDateString(INTL_LOCALE[i18n.locale], { weekday: 'long', day: 'numeric', month: 'long' });

	function open(d: string) {
		if (locked) return void toast(t('dday.locked'), 'info');
		if (paused(d)) return void toast(t('dday.paused'), 'info');
		qty = qtyOn(d);
		picking = d;
	}

	async function set(value: number | null) {
		const d = picking!;
		picking = null;
		const before = local[d];
		local[d] = value;
		try {
			await sendDay(item, d, value);
			onchange();
		} catch (e) {
			if (before === undefined) delete local[d];
			else local[d] = before;
			reportError(e);
		}
	}
</script>

<section class="card p-5" aria-labelledby="dcal-title">
	<div class="flex items-center gap-2 mb-4">
		<button class="icon-btn" aria-label={t('today.previous')} onclick={() => onmonth(shiftMonth(month, -1))}><ChevronLeft size={20} /></button>
		<h2 id="dcal-title" class="flex-1 text-center font-semibold">{monthLabel(month)}</h2>
		<button class="icon-btn" aria-label={t('today.next')} onclick={() => onmonth(shiftMonth(month, 1))}><ChevronRight size={20} /></button>
	</div>
	<div class="grid grid-cols-7 gap-1 text-center text-xs text-muted mb-1" aria-hidden="true">
		{#each WEEKDAYS as d (d)}<span>{weekdayName(d, 'narrow')}</span>{/each}
	</div>
	<div class="grid grid-cols-7 gap-1">
		{#each { length: lead } as _, i (i)}<span></span>{/each}
		{#each dates as d (d)}
			{@const day = Number(d.slice(8))}
			{#if !active(d)}
				<span class="aspect-square sm:aspect-auto sm:h-14 rounded-lg flex items-center justify-center text-sm text-muted/40">{day}</span>
			{:else}
				{@const p = paused(d)}
				{@const q = p ? 0 : qtyOn(d)}
				{@const changed = !p && changes.has(d)}
				<button
					class="aspect-square sm:aspect-auto sm:h-14 rounded-lg border text-sm font-medium flex flex-col items-center justify-center leading-none transition-colors
						{p ? 'bg-surface-2 text-muted border-dashed border-border' : changed ? (q === 0 ? 'bg-danger-soft text-danger border-danger/40' : 'bg-primary-soft text-primary border-primary/40') : q ? 'border-border hover:bg-surface-2' : 'bg-surface-2 text-muted border-transparent'}
						{d === todayYmd ? 'ring-2 ring-primary ring-offset-1 ring-offset-surface' : ''} {d > todayYmd ? 'opacity-60' : ''}"
					aria-label="{longDay(d)}: {p ? t('dday.pausedShort') : q ? qtyWithUnit(q, item.unit) : t('dday.none')}"
					onclick={() => open(d)}
				>
					{day}
					<span class="text-[0.65rem] mt-0.5 font-semibold tabular-nums">{p ? '‖' : q ? qtyText(q) : '–'}</span>
				</button>
			{/if}
		{/each}
	</div>
	<p class="text-xs text-muted mt-3">{locked ? t('dday.locked') : t('dday.tapHint')}</p>
</section>

{#if picking}
	{@const usual = delivers(usualOn(picking).days, weekday(picking)) ? usualOn(picking).qty : 0}
	<Modal title={longDay(picking)} onclose={() => (picking = null)} size="sm">
		<div class="space-y-4">
			<div class="flex items-center justify-center gap-4">
				<button class="icon-btn size-12 border border-border" aria-label={t('common.less')} disabled={qty <= 0} onclick={() => (qty = Math.max(0, qty - stepOf(item.unit)))}><Minus size={20} /></button>
				<output class="text-3xl font-bold tabular-nums min-w-24 text-center" aria-live="polite">{qtyText(qty)}</output>
				<button class="icon-btn size-12 border border-border" aria-label={t('common.more')} disabled={qty >= 100000} onclick={() => (qty += stepOf(item.unit))}><Plus size={20} /></button>
			</div>
			<p class="text-center text-sm text-muted">{qtyWithUnit(qty, item.unit)} · {t('dday.usualIs', { qty: usual ? qtyWithUnit(usual, item.unit) : t('dday.none') })}</p>
			<div class="grid grid-cols-2 gap-2">
				<button class="btn-outline" onclick={() => set(null)}>{t('dday.usual')}</button>
				<button class="btn-outline text-danger" onclick={() => set(0)}>{t('dday.skip')}</button>
			</div>
		</div>
		{#snippet footer()}
			<button class="btn-ghost" onclick={() => (picking = null)}>{t('common.cancel')}</button>
			<button class="btn-primary" onclick={() => set(qty === usual ? null : qty)}>{t('common.save')}</button>
		{/snippet}
	</Modal>
{/if}
