<script lang="ts">
	import { ChevronRight, PauseCircle, Plus, Truck } from '@lucide/svelte';
	import { goto } from '$app/navigation';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import DeliverySheet from '$lib/components/DeliverySheet.svelte';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import PauseSheet from '$lib/components/PauseSheet.svelte';
	import { changed, changes } from '$lib/data.svelte';
	import { deliveryKind, qtyWithUnit, usualLine } from '$lib/deliveries';
	import { formatDate, formatMoney, monthLabel, thisMonth, today } from '$lib/format';
	import { t } from '$lib/i18n/index.svelte';
	import { currentMe } from '$lib/stores.svelte';
	import type { Delivery } from '$lib/types';

	const me = $derived(currentMe());
	const isAdmin = $derived(me.role === 'admin');
	const month = thisMonth();
	const day = today();
	let items = $state<Delivery[] | null>(null);
	let adding = $state(false);
	let pausing = $state(false);

	$effect(() => {
		void changes.version;
		api.deliveries(month).then((d) => (items = d), reportError);
	});

	const current = $derived((items ?? []).filter((d) => !d.end_date || d.end_date >= day));
	const stopped = $derived((items ?? []).filter((d) => d.end_date && d.end_date < day));
	const total = $derived(current.reduce((s, d) => s + d.bill.total, 0));
</script>

<svelte:head><title>{t('nav.deliveries')} · Dennoly</title></svelte:head>

{#snippet row(d: Delivery, muted = false)}
	{@const k = deliveryKind(d.kind)}
	<li>
		<a href="/deliveries/{d.id}" class="card flex items-center gap-3 p-3.5 sm:p-4 hover:bg-surface-2 transition-colors {muted ? 'opacity-70' : ''}">
			<span class="size-11 rounded-2xl bg-primary-soft text-primary flex items-center justify-center shrink-0"><k.icon size={22} /></span>
			<span class="flex-1 min-w-0">
				<span class="flex items-baseline gap-2 flex-wrap">
					<span class="font-semibold truncate">{d.name}</span>
					{#if d.vendor}<span class="text-xs text-muted truncate">{d.vendor}</span>{/if}
				</span>
				<span class="block text-sm truncate">{usualLine(d, me.currency)}</span>
				<span class="block text-xs truncate {d.today?.paused ? 'text-warning' : 'text-muted'}">
					{#if muted}{t('ddel.stoppedOn', { date: formatDate(d.end_date!) })}
					{:else if d.start_date > day}{t('helpers.startsOn', { date: formatDate(d.start_date) })}
					{:else if d.today?.paused}{t('ddel.pausedToday')}
					{:else if d.today}{t('ddel.today', { qty: d.today.qty ? qtyWithUnit(d.today.qty, d.unit) : t('dday.none') })}{/if}
				</span>
			</span>
			{#if !muted}
				<span class="text-right shrink-0">
					<span class="block text-xs text-muted">{t('helpers.thisMonth')}</span>
					<span class="block font-semibold tabular-nums">{formatMoney(d.bill.total, me.currency)}</span>
				</span>
			{/if}
			<ChevronRight size={18} class="text-muted shrink-0" />
		</a>
	</li>
{/snippet}

<div class="pt-3 lg:pt-1 max-w-3xl">
	<div class="flex items-start gap-3 mb-5">
		<div class="flex-1">
			<h1 class="text-xl sm:text-2xl font-bold tracking-tight">{t('ddel.title')}</h1>
			<p class="text-muted text-sm mt-1">{t('ddel.subtitle')}</p>
		</div>
		{#if current.length > 0}
			<button class="btn-outline" onclick={() => (pausing = true)} aria-label={t('dpause.allTitle')}><PauseCircle size={18} /><span class="hidden sm:inline">{t('dpause.allShort')}</span></button>
		{/if}
		{#if isAdmin && items?.length}
			<button class="btn-primary" onclick={() => (adding = true)} aria-label={t('dform.add')}><Plus size={18} /><span class="hidden sm:inline">{t('dform.add')}</span></button>
		{/if}
	</div>

	{#if items === null}
		<ul class="space-y-3" aria-hidden="true">{#each [1, 2, 3] as i (i)}<li class="card h-20 animate-pulse"></li>{/each}</ul>
	{:else if items.length === 0}
		<div class="card">
			<EmptyState title={t('ddel.emptyTitle')} body={isAdmin ? t('ddel.emptyBody') : t('ddel.emptyMember')}>
				{#snippet icon()}<Truck size={34} />{/snippet}
				{#if isAdmin}<button class="btn-primary" onclick={() => (adding = true)}><Plus size={18} />{t('ddel.addFirst')}</button>{/if}
			</EmptyState>
		</div>
	{:else}
		{#if current.length}
			<div class="card p-4 mb-4 flex items-center gap-4 bg-primary-soft border-transparent">
				<div class="flex-1">
					<div class="text-sm text-muted">{t('ddel.soFar', { month: monthLabel(month) })}</div>
					<div class="text-2xl font-bold tabular-nums tracking-tight">{formatMoney(total, me.currency)}</div>
				</div>
			</div>
			<ul class="space-y-2.5">{#each current as d (d.id)}{@render row(d)}{/each}</ul>
		{/if}
		{#if stopped.length}
			<h2 class="text-sm font-semibold text-muted mt-7 mb-2.5">{t('ddel.stopped')}</h2>
			<ul class="space-y-2.5">{#each stopped as d (d.id)}{@render row(d, true)}{/each}</ul>
		{/if}
	{/if}
</div>

{#if adding}
	<DeliverySheet
		onclose={() => (adding = false)}
		onsaved={(d) => {
			adding = false;
			changed();
			goto(`/deliveries/${d.id}`);
		}}
	/>
{/if}
{#if pausing}
	<PauseSheet
		items={current}
		onclose={() => (pausing = false)}
		onsaved={() => {
			pausing = false;
			changed();
		}}
	/>
{/if}
