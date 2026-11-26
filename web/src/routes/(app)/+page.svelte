<script lang="ts">
	import { ChevronRight } from '@lucide/svelte';
	import { api } from '$lib/api';
	import Avatar from '$lib/components/Avatar.svelte';
	import GettingStarted from '$lib/components/GettingStarted.svelte';
	import TodayCard from '$lib/components/TodayCard.svelte';
	import DeliveriesToday from '$lib/components/DeliveriesToday.svelte';
	import { changes } from '$lib/data.svelte';
	import { formatMoney, monthLabel, thisMonth, today } from '$lib/format';
	import { hasLeft, notYetJoined } from '$lib/helpers';
	import { t } from '$lib/i18n/index.svelte';
	import { currentMe } from '$lib/stores.svelte';
	import type { Helper } from '$lib/types';

	const me = $derived(currentMe());
	const hour = new Date().getHours();
	const greeting = $derived(hour < 12 ? t('home.morning') : hour < 17 ? t('home.afternoon') : t('home.evening'));
	const month = thisMonth();
	const day = today();
	let helpers = $state<Helper[]>([]);

	$effect(() => {
		void changes.version;
		api.helpers(month).then((h) => (helpers = h)).catch(() => {});
	});

	const current = $derived(helpers.filter((h) => !hasLeft(h, day) && !notYetJoined(h, day)));
	const total = $derived(helpers.reduce((sum, h) => sum + h.estimate.amount, 0));
</script>

<svelte:head><title>{t('nav.home')} · Dennoly</title></svelte:head>

<div class="pt-3 lg:pt-1 space-y-6 max-w-3xl">
	<div>
		<p class="text-muted text-sm">{greeting}, {me.display_name.split(' ')[0]}</p>
		<h1 class="text-xl sm:text-2xl font-bold tracking-tight mt-1">{t('home.title')}</h1>
	</div>
	{#if helpers.length}<TodayCard />{/if}
	<DeliveriesToday />
	{#if me.role === 'admin' && !me.checklist_hidden}<GettingStarted />{/if}
	{#if current.length}
		<a href="/helpers" class="card p-5 flex items-center gap-4 hover:bg-surface-2 transition-colors">
			<div class="flex-1 min-w-0">
				<div class="text-sm text-muted">{t('helpers.expected', { month: monthLabel(month) })}</div>
				<div class="text-2xl font-bold tabular-nums tracking-tight mt-0.5">{formatMoney(total, me.currency)}</div>
				<div class="flex items-center mt-3 -space-x-2">
					{#each current.slice(0, 6) as h (h.id)}
						<span class="rounded-full ring-2 ring-surface"><Avatar name={h.name} color={h.color} size={30} /></span>
					{/each}
					<span class="pl-4 text-sm text-muted">{t('helpers.countN', { n: current.length })}</span>
				</div>
			</div>
			<ChevronRight size={20} class="text-muted" />
		</a>
	{/if}
</div>
