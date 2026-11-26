<script lang="ts">
	import { ChevronRight, Phone, UserPlus, Users } from '@lucide/svelte';
	import { goto } from '$app/navigation';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import Avatar from '$lib/components/Avatar.svelte';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import HelperSheet from '$lib/components/HelperSheet.svelte';
	import { halves } from '$lib/attendance.svelte';
	import { changed, changes } from '$lib/data.svelte';
	import { formatDate, formatMoney, monthLabel, thisMonth, today } from '$lib/format';
	import { hasLeft, notYetJoined, payLabel, telLink, termsLine, work } from '$lib/helpers';
	import { t } from '$lib/i18n/index.svelte';
	import { currentMe } from '$lib/stores.svelte';
	import type { Helper } from '$lib/types';

	const me = $derived(currentMe());
	const isAdmin = $derived(me.role === 'admin');
	let helpers = $state<Helper[] | null>(null);
	let adding = $state(false);
	const month = thisMonth();
	const day = today();

	$effect(() => {
		void changes.version;
		api.helpers(month).then((h) => (helpers = h), reportError);
	});

	const current = $derived((helpers ?? []).filter((h) => !hasLeft(h, day) && !notYetJoined(h, day)));
	const upcoming = $derived((helpers ?? []).filter((h) => notYetJoined(h, day)));
	const former = $derived((helpers ?? []).filter((h) => hasLeft(h, day)));
	const total = $derived((helpers ?? []).reduce((sum, h) => sum + h.estimate.amount, 0));
</script>

<svelte:head><title>{t('nav.helpers')} · Dennoly</title></svelte:head>

{#snippet row(h: Helper, muted = false)}
	{@const w = work(h.work)}
	<li class="card flex items-center gap-3 p-3.5 sm:p-4 {muted ? 'opacity-70' : ''}">
		<a href="/helpers/{h.id}" class="flex items-center gap-3 flex-1 min-w-0">
			<span class="relative">
				<Avatar name={h.name} color={h.color} size={46} />
				<span class="absolute -bottom-1 -right-1 size-6 rounded-full bg-surface border border-border text-muted flex items-center justify-center"
					><w.icon size={13} /></span
				>
			</span>
			<span class="flex-1 min-w-0">
				<span class="flex items-baseline gap-2 flex-wrap">
					<span class="font-semibold truncate">{h.name}</span>
					<span class="text-xs text-muted">{t(w.label)}</span>
				</span>
				<span class="block text-sm truncate">{payLabel(h.terms, me.currency)}</span>
				<span class="block text-xs text-muted truncate">
					{#if notYetJoined(h, day)}{t('helpers.startsOn', { date: formatDate(h.start_date) })}
					{:else if hasLeft(h, day)}{t('helpers.leftOn', { date: formatDate(h.end_date!) })}
					{:else}{termsLine(h.terms)}{#if h.days.leave_halves}<span class="text-warning font-medium"> · {t('days.leaveSoFar', { n: halves(h.days.leave_halves) })}</span>{/if}{/if}
				</span>
			</span>
			{#if h.estimate.amount > 0}
				<span class="text-right shrink-0 hidden sm:block">
					<span class="block text-xs text-muted">{t('helpers.thisMonth')}</span>
					<span class="block font-semibold tabular-nums">{formatMoney(h.estimate.amount, me.currency)}</span>
				</span>
			{/if}
			<ChevronRight size={18} class="text-muted shrink-0" />
		</a>
		{#if h.phone && !muted}
			<a class="icon-btn border border-border shrink-0" href={telLink(h.phone)} aria-label={t('helpers.call', { name: h.name })}><Phone size={16} /></a>
		{/if}
	</li>
{/snippet}

<div class="pt-3 lg:pt-1 max-w-3xl">
	<div class="flex items-start gap-3 mb-5">
		<div class="flex-1">
			<h1 class="text-xl sm:text-2xl font-bold tracking-tight">{t('helpers.title')}</h1>
			<p class="text-muted text-sm mt-1">{t('helpers.subtitle')}</p>
		</div>
		{#if isAdmin && helpers?.length}
			<button class="btn-primary" onclick={() => (adding = true)}><UserPlus size={18} /><span class="hidden sm:inline">{t('helpers.add')}</span></button>
		{/if}
	</div>

	{#if helpers === null}
		<ul class="space-y-3" aria-hidden="true">
			{#each [1, 2, 3] as i (i)}<li class="card h-20 animate-pulse"></li>{/each}
		</ul>
	{:else if helpers.length === 0}
		<div class="card">
			<EmptyState title={t('helpers.emptyTitle')} body={isAdmin ? t('helpers.emptyBody') : t('helpers.emptyMember')}>
				{#snippet icon()}<Users size={34} />{/snippet}
				{#if isAdmin}<button class="btn-primary" onclick={() => (adding = true)}><UserPlus size={18} />{t('helpers.addFirst')}</button>{/if}
			</EmptyState>
		</div>
	{:else}
		{#if current.length}
			<div class="card p-4 mb-4 flex items-center gap-4 bg-primary-soft border-transparent">
				<div class="flex-1">
					<div class="text-sm text-muted">{t('helpers.expected', { month: monthLabel(month) })}</div>
					<div class="text-2xl font-bold tabular-nums tracking-tight">{formatMoney(total, me.currency)}</div>
				</div>
				<div class="text-sm text-muted text-right">{t('helpers.countN', { n: current.length })}</div>
			</div>
			<ul class="space-y-2.5">
				{#each current as h (h.id)}{@render row(h)}{/each}
			</ul>
		{/if}
		{#if upcoming.length}
			<h2 class="text-sm font-semibold text-muted mt-7 mb-2.5">{t('helpers.upcoming')}</h2>
			<ul class="space-y-2.5">
				{#each upcoming as h (h.id)}{@render row(h)}{/each}
			</ul>
		{/if}
		{#if former.length}
			<h2 class="text-sm font-semibold text-muted mt-7 mb-2.5">{t('helpers.former')}</h2>
			<ul class="space-y-2.5">
				{#each former as h (h.id)}{@render row(h, true)}{/each}
			</ul>
		{/if}
	{/if}
</div>

{#if adding}
	<HelperSheet
		onclose={() => (adding = false)}
		onsaved={(h) => {
			adding = false;
			changed();
			goto(`/helpers/${h.id}`);
		}}
	/>
{/if}
