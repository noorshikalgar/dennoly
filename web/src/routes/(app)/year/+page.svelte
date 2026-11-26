<script lang="ts">
	import { ChevronDown, ChevronLeft, ChevronRight, CircleCheck } from '@lucide/svelte';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import Avatar from '$lib/components/Avatar.svelte';
	import { deliveryKind, qtyWithUnit } from '$lib/deliveries';
	import { formatMoney, monthName, thisMonth } from '$lib/format';
	import { t } from '$lib/i18n/index.svelte';
	import { currentMe } from '$lib/stores.svelte';
	import type { YearView } from '$lib/types';

	const me = $derived(currentMe());
	const nowYear = Number(thisMonth().slice(0, 4));
	let year = $state(nowYear);
	let view = $state<YearView | null>(null);
	let open = $state<Record<string, boolean>>({});

	$effect(() => {
		const y = year;
		view = null;
		api.year(y).then((v) => (view = v), reportError);
	});

	const helpersTotal = $derived(view?.helpers.reduce((s, h) => s + h.total, 0) ?? 0);
	const deliveriesTotal = $derived(view?.deliveries.reduce((s, d) => s + d.total, 0) ?? 0);
</script>

<svelte:head><title>{t('year.title', { year })} · Dennoly</title></svelte:head>

<div class="pt-3 lg:pt-1 max-w-3xl space-y-4">
	<div>
		<h1 class="text-xl sm:text-2xl font-bold tracking-tight">{t('year.heading')}</h1>
		<p class="text-muted text-sm mt-1">{t('year.subtitle')}</p>
	</div>
	<div class="card p-4 flex items-center gap-2">
		<button class="icon-btn" aria-label={t('today.previous')} onclick={() => year--}><ChevronLeft size={20} /></button>
		<h2 class="flex-1 text-center font-semibold tabular-nums">{year}</h2>
		<button class="icon-btn" aria-label={t('today.next')} disabled={year >= nowYear} onclick={() => year++}><ChevronRight size={20} /></button>
	</div>

	{#if !view}
		<div class="card h-48 animate-pulse" aria-hidden="true"></div>
	{:else if view.helpers.length === 0 && view.deliveries.length === 0}
		<div class="card p-8 text-center text-muted">{t('year.empty')}</div>
	{:else}
		<div class="grid grid-cols-2 gap-3">
			<div class="card p-4"><div class="text-sm text-muted">{t('nav.helpers')}</div><div class="text-2xl font-bold tabular-nums">{formatMoney(helpersTotal, me.currency)}</div></div>
			<div class="card p-4"><div class="text-sm text-muted">{t('nav.deliveries')}</div><div class="text-2xl font-bold tabular-nums">{formatMoney(deliveriesTotal, me.currency)}</div></div>
		</div>

		{#each view.helpers as h (h.id)}
			<section class="card overflow-hidden">
				<button class="w-full p-4 flex items-center gap-3 text-left hover:bg-surface-2" aria-expanded={!!open[h.id]} onclick={() => (open[h.id] = !open[h.id])}>
					<Avatar name={h.name} color={h.color} size={40} />
					<span class="flex-1 min-w-0">
						<span class="block font-semibold truncate">{h.name}</span>
						<span class="block text-xs text-muted">{t('year.leave', { absent: h.absent, half: h.half, extra: h.extra })}</span>
					</span>
					<span class="text-right">
						<span class="block font-semibold tabular-nums">{formatMoney(h.total, me.currency)}</span>
						<span class="block text-xs text-muted">{t('year.paidOf', { paid: formatMoney(h.paid, me.currency) })}</span>
					</span>
					<ChevronDown size={18} class="text-muted transition-transform {open[h.id] ? 'rotate-180' : ''}" />
				</button>
				{#if open[h.id]}
					<table class="w-full text-sm border-t border-border">
						<thead class="text-xs text-muted"><tr><th class="text-left font-medium px-4 py-2">{t('year.month')}</th><th class="font-medium">{t('days.absentShort')}</th><th class="font-medium">{t('days.halfShort')}</th><th class="font-medium">{t('days.extraShort')}</th><th class="text-right font-medium px-4">{t('year.amount')}</th></tr></thead>
						<tbody class="divide-y divide-border">
							{#each h.months as m (m.month)}
								<tr>
									<td class="px-4 py-2"><a class="hover:underline" href="/helpers/{h.id}">{monthName(m.month, 'long')}</a></td>
									<td class="text-center tabular-nums {m.absent ? 'text-danger' : 'text-muted'}">{m.absent}</td>
									<td class="text-center tabular-nums {m.half ? 'text-warning' : 'text-muted'}">{m.half}</td>
									<td class="text-center tabular-nums {m.extra ? 'text-primary' : 'text-muted'}">{m.extra}</td>
									<td class="text-right px-4 tabular-nums"><span class="inline-flex items-center gap-1">{#if m.paid}<CircleCheck size={13} class="text-success" aria-label={t('pay.paid')} />{/if}{formatMoney(m.total, me.currency)}</span></td>
								</tr>
							{/each}
						</tbody>
					</table>
				{/if}
			</section>
		{/each}

		{#each view.deliveries as d (d.id)}
			{@const k = deliveryKind(d.kind)}
			<section class="card overflow-hidden">
				<button class="w-full p-4 flex items-center gap-3 text-left hover:bg-surface-2" aria-expanded={!!open[d.id]} onclick={() => (open[d.id] = !open[d.id])}>
					<span class="size-10 rounded-xl bg-primary-soft text-primary flex items-center justify-center shrink-0"><k.icon size={20} /></span>
					<span class="flex-1 min-w-0">
						<span class="block font-semibold truncate">{d.name}</span>
						<span class="block text-xs text-muted">{t('dbill.totalUnits', { qty: qtyWithUnit(d.units, d.unit) })}</span>
					</span>
					<span class="font-semibold tabular-nums">{formatMoney(d.total, me.currency)}</span>
					<ChevronDown size={18} class="text-muted transition-transform {open[d.id] ? 'rotate-180' : ''}" />
				</button>
				{#if open[d.id]}
					<table class="w-full text-sm border-t border-border">
						<tbody class="divide-y divide-border">
							{#each d.months as m (m.month)}
								<tr>
									<td class="px-4 py-2"><a class="hover:underline" href="/deliveries/{d.id}">{monthName(m.month, 'long')}</a></td>
									<td class="text-muted tabular-nums">{qtyWithUnit(m.units, d.unit)}</td>
									<td class="text-right px-4 tabular-nums"><span class="inline-flex items-center gap-1">{#if m.paid}<CircleCheck size={13} class="text-success" aria-label={t('pay.paid')} />{/if}{formatMoney(m.total, me.currency)}</span></td>
								</tr>
							{/each}
						</tbody>
					</table>
				{/if}
			</section>
		{/each}
	{/if}
</div>
