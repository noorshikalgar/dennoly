<script lang="ts">
	// Who is expected on a day, with one tap for anything unusual. A normal
	// day needs no taps at all: everyone counts as present.
	import { CalendarCheck, ChevronLeft, ChevronRight, CloudOff } from '@lucide/svelte';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import { MARKS, applyMark, employedOn, isWeekOff, markOf, sendMark, withPending } from '$lib/attendance.svelte';
	import { changes } from '$lib/data.svelte';
	import { dayLabel, localDate, today } from '$lib/format';
	import { work } from '$lib/helpers';
	import { t } from '$lib/i18n/index.svelte';
	import { outbox } from '$lib/outbox.svelte';
	import type { DayMark, Helper, MarkKind } from '$lib/types';
	import Avatar from './Avatar.svelte';

	const todayYmd = today();
	let date = $state(todayYmd);
	let helpers = $state<Helper[]>([]);
	let serverMarks = $state<DayMark[]>([]);
	let local = $state<DayMark[] | null>(null);
	let loaded = $state(false);
	const month = $derived(date.slice(0, 7));

	$effect(() => {
		const m = month;
		void changes.version;
		Promise.all([api.helpers(m), api.attendance(m)]).then(([h, a]) => {
			helpers = h;
			serverMarks = a;
			local = null;
			loaded = true;
		}, reportError);
	});

	const marks = $derived(local ?? withPending(serverMarks));
	const people = $derived(helpers.filter((h) => employedOn(h, date)));
	const working = $derived(people.filter((h) => !isWeekOff(h, date)));
	const off = $derived(people.filter((h) => isWeekOff(h, date)));
	const missing = $derived(working.filter((h) => ['absent', 'half'].includes(markOf(marks, h.id, date)?.kind ?? '')).length);

	function shift(days: number) {
		const d = localDate(date);
		d.setDate(d.getDate() + days);
		date = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
	}
	const diff = $derived(Math.round((localDate(date).getTime() - localDate(todayYmd).getTime()) / 86400000));
	const title = $derived(diff === 0 ? t('today.today') : diff === -1 ? t('today.yesterday') : diff === 1 ? t('today.tomorrow') : dayLabel(date));

	async function toggle(h: Helper, kind: MarkKind) {
		const before = marks;
		const next = markOf(before, h.id, date)?.kind === kind ? null : kind;
		local = applyMark(before, h.id, date, next);
		try {
			await sendMark(h, date, next);
		} catch (e) {
			local = before;
			reportError(e);
		}
	}
</script>

<section class="card overflow-hidden" aria-labelledby="today-title">
	<div class="flex items-center gap-2 px-4 pt-4 pb-3">
		<button class="icon-btn" aria-label={t('today.previous')} onclick={() => shift(-1)}><ChevronLeft size={20} /></button>
		<div class="flex-1 text-center min-w-0">
			<h2 id="today-title" class="font-semibold">{title}</h2>
			{#if diff !== 0}
				<p class="text-xs text-muted">{dayLabel(date)} · <button class="text-primary font-medium hover:underline" onclick={() => (date = todayYmd)}>{t('today.backToToday')}</button></p>
			{:else}
				<p class="text-xs text-muted">{dayLabel(date)}</p>
			{/if}
		</div>
		<button class="icon-btn" aria-label={t('today.next')} disabled={diff >= 90} onclick={() => shift(1)}><ChevronRight size={20} /></button>
	</div>

	{#if !loaded}
		<div class="h-28 mx-4 mb-4 rounded-xl bg-surface-2 animate-pulse" aria-hidden="true"></div>
	{:else if people.length === 0}
		<p class="px-5 pb-5 text-sm text-muted text-center">{helpers.length ? t('today.nobody') : t('today.noHelpers')}</p>
	{:else}
		<p class="px-5 pb-2 text-sm flex items-center gap-2 {missing ? 'text-warning' : 'text-success'}">
			<CalendarCheck size={16} />
			{working.length === 0 ? t('today.allOff') : missing ? t('today.missingN', { n: missing, of: working.length }) : t('today.allPresent')}
		</p>
		{#if !outbox.online}<p class="px-5 pb-2 text-xs text-muted flex items-center gap-1.5"><CloudOff size={14} />{t('today.offline')}</p>{/if}
		<ul class="divide-y divide-border">
			{#each working as h (h.id)}
				{@const mark = markOf(marks, h.id, date)?.kind}
				{@const w = work(h.work)}
				<li class="px-4 py-3 flex flex-wrap items-center gap-x-3 gap-y-2">
					<a href="/helpers/{h.id}" class="flex items-center gap-3 flex-1 min-w-[10rem]">
						<Avatar name={h.name} color={h.color} size={38} />
						<span class="min-w-0">
							<span class="block font-medium truncate">{h.name}</span>
							<span class="block text-xs {mark === 'absent' ? 'text-danger' : mark === 'half' ? 'text-warning' : mark === 'extra' ? 'text-primary' : 'text-muted'}">
								{mark ? t(MARKS.find((m) => m.kind === mark)!.label) : t(w.label)}
							</span>
						</span>
					</a>
					<div class="flex gap-1.5" role="group" aria-label={t('today.markFor', { name: h.name })}>
						{#each MARKS as m (m.kind)}
							<button
								class="h-9 px-3 rounded-xl border text-sm font-medium transition-colors {mark === m.kind
									? m.kind === 'absent'
										? 'border-danger bg-danger-soft text-danger'
										: m.kind === 'half'
											? 'border-warning bg-warning-soft text-warning'
											: 'border-primary bg-primary-soft text-primary'
									: 'border-border bg-surface hover:bg-surface-2 text-muted'}"
								aria-pressed={mark === m.kind}
								onclick={() => toggle(h, m.kind)}>{t(m.short)}</button
							>
						{/each}
					</div>
				</li>
			{/each}
			{#each off as h (h.id)}
				{@const came = markOf(marks, h.id, date)?.kind === 'extra'}
				<li class="px-4 py-3 flex items-center gap-3 {came ? '' : 'opacity-75'}">
					<a href="/helpers/{h.id}" class="flex items-center gap-3 flex-1 min-w-0">
						<Avatar name={h.name} color={h.color} size={38} />
						<span class="min-w-0">
							<span class="block font-medium truncate">{h.name}</span>
							<span class="block text-xs {came ? 'text-primary' : 'text-muted'}">{came ? t('today.cameOnOff') : t('today.weekOff')}</span>
						</span>
					</a>
					<button
						class="h-9 px-3 rounded-xl border text-sm font-medium transition-colors {came ? 'border-primary bg-primary-soft text-primary' : 'border-border bg-surface hover:bg-surface-2 text-muted'}"
						aria-pressed={came}
						onclick={() => toggle(h, 'extra')}>{t('today.came')}</button
					>
				</li>
			{/each}
		</ul>
	{/if}
</section>
