<script lang="ts">
	// Today's deliveries on Home, with − and + for today's quantity (guests
	// came, or not needed today). Works offline through the outbox.
	import { Minus, Plus } from '@lucide/svelte';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import { deliveryKind, delivers, qtyText, qtyWithUnit, stepOf } from '$lib/deliveries';
	import { sendDay } from '$lib/delivery-sends';
	import { changes } from '$lib/data.svelte';
	import { thisMonth, today } from '$lib/format';
	import { t } from '$lib/i18n/index.svelte';
	import type { Delivery } from '$lib/types';

	const day = today();
	let items = $state<Delivery[]>([]);
	let local = $state<Record<string, number>>({});

	$effect(() => {
		void changes.version;
		api.deliveries(thisMonth()).then((d) => ((items = d), (local = {})), () => {});
	});

	const todays = $derived(items.filter((d) => d.today));
	const weekday = (new Date().getDay() + 6) % 7;
	const usualToday = (d: Delivery) => (delivers(d.usual.days, weekday) ? d.usual.qty : 0);
	const qtyOf = (d: Delivery) => local[d.id] ?? d.today?.qty ?? 0;

	async function bump(d: Delivery, n: number) {
		const before = qtyOf(d);
		const next = Math.max(0, Math.min(100000, before + n * stepOf(d.unit)));
		if (next === before) return;
		local[d.id] = next;
		try {
			await sendDay(d, day, next === usualToday(d) ? null : next);
		} catch (e) {
			local[d.id] = before;
			reportError(e);
		}
	}
</script>

{#if todays.length}
	<section class="card overflow-hidden" aria-labelledby="dtoday-title">
		<div class="flex items-center px-5 pt-4 pb-2">
			<h2 id="dtoday-title" class="font-semibold flex-1">{t('ddel.todayTitle')}</h2>
			<a href="/deliveries" class="text-sm text-primary font-medium hover:underline">{t('ddel.all')}</a>
		</div>
		<ul class="divide-y divide-border">
			{#each todays as d (d.id)}
				{@const k = deliveryKind(d.kind)}
				{@const q = qtyOf(d)}
				{@const differs = q !== usualToday(d)}
				<li class="px-4 py-3 flex items-center gap-3">
					<a href="/deliveries/{d.id}" class="flex items-center gap-3 flex-1 min-w-0">
						<span class="size-9 rounded-xl bg-primary-soft text-primary flex items-center justify-center shrink-0"><k.icon size={18} /></span>
						<span class="min-w-0">
							<span class="block font-medium truncate">{d.name}</span>
							<span class="block text-xs {d.today?.paused ? 'text-warning' : differs ? 'text-primary' : 'text-muted'}">
								{d.today?.paused ? t('ddel.pausedToday') : q ? qtyWithUnit(q, d.unit) : t('dday.skipped')}{#if differs && !d.today?.paused} · {t('ddel.notUsual')}{/if}
							</span>
						</span>
					</a>
					{#if !d.today?.paused && !d.payment}
						<div class="flex items-center gap-1" role="group" aria-label={t('ddel.todayFor', { name: d.name })}>
							<button class="icon-btn border border-border" aria-label={t('common.less')} disabled={q <= 0} onclick={() => bump(d, -1)}><Minus size={16} /></button>
							<output class="w-9 text-center font-semibold tabular-nums">{qtyText(q)}</output>
							<button class="icon-btn border border-border" aria-label={t('common.more')} onclick={() => bump(d, 1)}><Plus size={16} /></button>
						</div>
					{/if}
				</li>
			{/each}
		</ul>
	</section>
{/if}
