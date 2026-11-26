<script lang="ts">
	import { ChevronLeft, ChevronRight } from '@lucide/svelte';
	import { setMonth, view } from '$lib/data.svelte';
	import { monthLabel, shiftMonth, thisMonth } from '$lib/format';
	import { t } from '$lib/i18n/index.svelte';

	const current = $derived(view.month === thisMonth());
</script>

<div class="inline-flex items-center gap-1 rounded-2xl bg-surface border border-border p-1 shadow-card">
	<button class="icon-btn size-9" aria-label={t('month.previous')} onclick={() => setMonth(shiftMonth(view.month, -1))}>
		<ChevronLeft size={19} />
	</button>
	<span class="min-w-[9.5rem] text-center font-semibold text-[0.95rem] tabular-nums px-1" aria-live="polite">{monthLabel(view.month)}</span>
	<button class="icon-btn size-9" aria-label={t('month.next')} onclick={() => setMonth(shiftMonth(view.month, 1))}>
		<ChevronRight size={19} />
	</button>
</div>
{#if !current}
	<button class="text-sm font-medium text-primary hover:underline ml-2" onclick={() => setMonth(thisMonth())}>{t('month.thisMonth')}</button>
{/if}
