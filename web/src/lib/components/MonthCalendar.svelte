<script lang="ts">
	// One helper's month: week offs greyed, marked days coloured, tap a day
	// to change it. The counts below are worked out here the same way the
	// server does, so they stay right while offline.
	import { ChevronLeft, ChevronRight } from '@lucide/svelte';
	import { MARKS, applyMark, employedOn, halves, isWeekOff, markOf, sendMark } from '$lib/attendance.svelte';
	import { reportError } from '$lib/actions';
	import { toast } from '$lib/stores.svelte';
	import { monthLabel, shiftMonth, today } from '$lib/format';
	import { WEEKDAYS, weekdayName } from '$lib/helpers';
	import { INTL_LOCALE, i18n, t } from '$lib/i18n/index.svelte';
	import type { DayMark, Helper, MarkKind } from '$lib/types';
	import Modal from './Modal.svelte';

	let {
		helper,
		month,
		marks = $bindable(),
		locked = false,
		onmonth
	}: { helper: Helper; month: string; marks: DayMark[]; locked?: boolean; onmonth: (m: string) => void } = $props();

	const todayYmd = today();
	const [y, m] = $derived(month.split('-').map(Number));
	const daysIn = $derived(new Date(y, m, 0).getDate());
	const lead = $derived((new Date(y, m - 1, 1).getDay() + 6) % 7);
	const dates = $derived(Array.from({ length: daysIn }, (_, i) => `${month}-${String(i + 1).padStart(2, '0')}`));

	const counts = $derived.by(() => {
		let absent = 0, half = 0, extra = 0, working = 0;
		for (const d of dates) {
			if (!employedOn(helper, d)) continue;
			const off = isWeekOff(helper, d);
			if (!off) working++;
			const k = markOf(marks, helper.id, d)?.kind;
			if (k === 'extra') extra++;
			else if (k === 'absent' && !off) absent++;
			else if (k === 'half' && !off) half++;
		}
		const leave = absent * 2 + half;
		const paid = Math.min(leave, helper.terms.paid_leaves * 2);
		return { absent, half, extra, working, leave, paid, unpaid: leave - paid, visits: Math.max(0, working * 2 - leave) + extra * 2 };
	});

	let picking = $state<string | null>(null);
	let choice = $state<MarkKind | null>(null);
	let note = $state('');

	function open(d: string) {
		if (locked) return void toast(t('days.locked'), 'info');
		const mk = markOf(marks, helper.id, d);
		choice = mk?.kind ?? null;
		note = mk?.note ?? '';
		picking = d;
	}

	async function save() {
		const d = picking!;
		const before = marks;
		const n = choice ? note.trim() || null : null;
		marks = applyMark(before, helper.id, d, choice, n);
		picking = null;
		try {
			await sendMark(helper, d, choice, n);
		} catch (e) {
			marks = before;
			reportError(e);
		}
	}

	const tone: Record<MarkKind, string> = {
		absent: 'bg-danger-soft text-danger border-danger/40',
		half: 'bg-warning-soft text-warning border-warning/40',
		extra: 'bg-primary-soft text-primary border-primary/40'
	};
	const longDay = (d: string) => new Date(d + 'T00:00').toLocaleDateString(INTL_LOCALE[i18n.locale], { weekday: 'long', day: 'numeric', month: 'long' });
</script>

<section class="card p-5" aria-labelledby="cal-title">
	<div class="flex items-center gap-2 mb-4">
		<button class="icon-btn" aria-label={t('today.previous')} onclick={() => onmonth(shiftMonth(month, -1))}><ChevronLeft size={20} /></button>
		<h2 id="cal-title" class="flex-1 text-center font-semibold">{monthLabel(month)}</h2>
		<button class="icon-btn" aria-label={t('today.next')} onclick={() => onmonth(shiftMonth(month, 1))}><ChevronRight size={20} /></button>
	</div>

	<div class="grid grid-cols-7 gap-1 text-center text-xs text-muted mb-1" aria-hidden="true">
		{#each WEEKDAYS as d (d)}<span>{weekdayName(d, 'narrow')}</span>{/each}
	</div>
	<div class="grid grid-cols-7 gap-1">
		{#each { length: lead } as _, i (i)}<span></span>{/each}
		{#each dates as d (d)}
			{@const employed = employedOn(helper, d)}
			{@const off = employed && isWeekOff(helper, d)}
			{@const mk = markOf(marks, helper.id, d)}
			{@const day = Number(d.slice(8))}
			{#if !employed}
				<span class="aspect-square sm:aspect-auto sm:h-14 rounded-lg flex items-center justify-center text-sm text-muted/40">{day}</span>
			{:else}
				<button
					class="aspect-square sm:aspect-auto sm:h-14 rounded-lg border text-sm font-medium flex flex-col items-center justify-center leading-none transition-colors
						{mk ? tone[mk.kind] : off ? 'bg-surface-2 text-muted border-transparent' : 'border-border hover:bg-surface-2'}
						{d === todayYmd ? 'ring-2 ring-primary ring-offset-1 ring-offset-surface' : ''} {d > todayYmd && !mk ? 'opacity-50' : ''}"
					aria-label="{longDay(d)}: {mk ? t(MARKS.find((x) => x.kind === mk.kind)!.label) : off ? t('today.weekOff') : t('days.normal')}"
					onclick={() => open(d)}
				>
					{day}
					{#if mk}<span class="text-[0.6rem] mt-0.5 font-semibold">{t(MARKS.find((x) => x.kind === mk.kind)!.short)}</span>{/if}
					{#if mk?.note}<span class="sr-only">{mk.note}</span>{/if}
				</button>
			{/if}
		{/each}
	</div>

	<dl class="grid grid-cols-3 gap-2 mt-4 text-center">
		<div class="rounded-xl bg-danger-soft py-2"><dt class="text-xs text-muted">{t('days.absent')}</dt><dd class="font-bold tabular-nums text-danger">{counts.absent}</dd></div>
		<div class="rounded-xl bg-warning-soft py-2"><dt class="text-xs text-muted">{t('days.half')}</dt><dd class="font-bold tabular-nums text-warning">{counts.half}</dd></div>
		<div class="rounded-xl bg-primary-soft py-2"><dt class="text-xs text-muted">{t('days.extra')}</dt><dd class="font-bold tabular-nums text-primary">{counts.extra}</dd></div>
	</dl>
	<p class="text-sm mt-3">
		{#if helper.terms.pay_kind === 'monthly'}
			{t('days.leaveSummary', { taken: halves(counts.leave), paid: helper.terms.paid_leaves })}
			{#if counts.unpaid}<span class="font-semibold text-danger"> · {t('days.unpaidN', { n: halves(counts.unpaid) })}</span>{/if}
		{:else}
			{t('days.visitsN', { n: halves(counts.visits) })}
		{/if}
	</p>
	<p class="text-xs text-muted mt-1">{locked ? t('days.locked') : t('days.tapHint')}</p>
</section>

{#if picking}
	{@const off = isWeekOff(helper, picking)}
	<Modal title={longDay(picking)} onclose={() => (picking = null)} size="sm">
		<div class="space-y-3">
			<div class="grid gap-2" role="radiogroup" aria-label={t('days.whatHappened')}>
				{#each [{ kind: null, label: off ? 'today.weekOff' : 'days.normal' } as const, ...MARKS.filter((x) => !off || x.kind === 'extra')] as opt (opt.kind ?? 'normal')}
					<button
						type="button"
						role="radio"
						aria-checked={choice === opt.kind}
						class="h-11 rounded-xl border px-4 text-left text-sm font-medium transition-colors {choice === opt.kind
							? opt.kind
								? tone[opt.kind]
								: 'border-primary bg-primary-soft text-primary'
							: 'border-border hover:bg-surface-2'}"
						onclick={() => (choice = opt.kind)}>{opt.kind === 'extra' && off ? t('today.cameOnOff') : t(opt.label)}</button
					>
				{/each}
			</div>
			{#if choice}
				<div>
					<label class="label" for="day-note">{t('days.note')}</label>
					<input id="day-note" class="input" maxlength="200" bind:value={note} placeholder={t('days.notePlaceholder')} />
				</div>
			{/if}
		</div>
		{#snippet footer()}
			<button class="btn-ghost" onclick={() => (picking = null)}>{t('common.cancel')}</button>
			<button class="btn-primary" onclick={save}>{t('common.save')}</button>
		{/snippet}
	</Modal>
{/if}
