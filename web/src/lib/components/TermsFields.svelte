<script lang="ts" module>
	/** What the fields edit: the amounts as typed, so half-typed text is kept. */
	export interface TermsDraft {
		pay_kind: 'monthly' | 'per_visit';
		amount: string;
		week_offs: number;
		paid_leaves: number;
		extra: string;
	}
</script>

<script lang="ts">
	// The pay part of a helper: monthly or per visit, the amount, week offs,
	// paid leaves and (tucked away) the pay for an extra visit.
	import { Minus, Plus } from '@lucide/svelte';
	import { WEEKDAYS, isOff, toggleOff, weekdayName } from '$lib/helpers';
	import { t } from '$lib/i18n/index.svelte';

	let { draft = $bindable(), idPrefix = 'terms' }: { draft: TermsDraft; idPrefix?: string } = $props();
	let showExtra = $state(false);
	$effect.pre(() => {
		if (draft.extra) showExtra = true;
	});

	const allOff = $derived(draft.week_offs === 0b111_1111);
</script>

<fieldset class="space-y-4">
	<div class="grid grid-cols-2 gap-2" role="radiogroup" aria-label={t('helpers.payKind')}>
		{#each [['monthly', 'helpers.monthly', 'helpers.monthlyHint'], ['per_visit', 'helpers.perVisitKind', 'helpers.perVisitHint']] as const as [kind, label, hint] (kind)}
			<button
				type="button"
				role="radio"
				aria-checked={draft.pay_kind === kind}
				class="rounded-xl border p-3 text-left transition-colors {draft.pay_kind === kind
					? 'border-primary bg-primary-soft'
					: 'border-border bg-surface hover:bg-surface-2'}"
				onclick={() => {
					draft.pay_kind = kind;
					if (kind === 'per_visit') draft.paid_leaves = 0;
				}}
			>
				<span class="block text-sm font-semibold {draft.pay_kind === kind ? 'text-primary' : ''}">{t(label)}</span>
				<span class="block text-xs text-muted mt-0.5">{t(hint)}</span>
			</button>
		{/each}
	</div>

	<div>
		<label class="label" for="{idPrefix}-amount">{draft.pay_kind === 'monthly' ? t('helpers.salary') : t('helpers.visitRate')}</label>
		<div class="relative">
			<span class="absolute left-3.5 top-1/2 -translate-y-1/2 text-muted">₹</span>
			<input
				id="{idPrefix}-amount"
				class="input pl-8 tabular-nums"
				inputmode="decimal"
				autocomplete="off"
				placeholder={draft.pay_kind === 'monthly' ? '6000' : '300'}
				bind:value={draft.amount}
				required
			/>
		</div>
	</div>

	<div>
		<span class="label" id="{idPrefix}-offs">{t('helpers.weekOffs')}</span>
		<div class="grid grid-cols-7 gap-1.5" role="group" aria-labelledby="{idPrefix}-offs">
			{#each WEEKDAYS as d (d)}
				<button
					type="button"
					class="h-10 rounded-xl border text-sm font-medium transition-colors {isOff(draft.week_offs, d)
						? 'border-primary bg-primary-soft text-primary'
						: 'border-border bg-surface hover:bg-surface-2'}"
					aria-pressed={isOff(draft.week_offs, d)}
					aria-label={weekdayName(d, 'long')}
					onclick={() => (draft.week_offs = toggleOff(draft.week_offs, d))}>{weekdayName(d, 'narrow')}</button
				>
			{/each}
		</div>
		<p class="text-xs mt-1.5 {allOff ? 'text-danger' : 'text-muted'}">{allOff ? t('helpers.allOff') : t('helpers.weekOffsHint')}</p>
	</div>

	{#if draft.pay_kind === 'monthly'}
		<div class="flex items-center gap-3">
			<div class="flex-1">
				<span class="label mb-0" id="{idPrefix}-leaves">{t('helpers.paidLeaves')}</span>
				<span class="block text-xs text-muted">{t('helpers.paidLeavesHint')}</span>
			</div>
			<div class="flex items-center gap-1" role="group" aria-labelledby="{idPrefix}-leaves">
				<button type="button" class="icon-btn border border-border" aria-label={t('common.less')} disabled={draft.paid_leaves <= 0} onclick={() => draft.paid_leaves--}
					><Minus size={16} /></button
				>
				<output class="w-8 text-center font-semibold tabular-nums" aria-live="polite">{draft.paid_leaves}</output>
				<button type="button" class="icon-btn border border-border" aria-label={t('common.more')} disabled={draft.paid_leaves >= 10} onclick={() => draft.paid_leaves++}
					><Plus size={16} /></button
				>
			</div>
		</div>
	{/if}

	{#if showExtra}
		<div>
			<label class="label" for="{idPrefix}-extra">{t('helpers.extraRate')}</label>
			<div class="relative">
				<span class="absolute left-3.5 top-1/2 -translate-y-1/2 text-muted">₹</span>
				<input id="{idPrefix}-extra" class="input pl-8 tabular-nums" inputmode="decimal" autocomplete="off" placeholder={t('helpers.extraRateAuto')} bind:value={draft.extra} />
			</div>
			<p class="text-xs text-muted mt-1.5">{t('helpers.extraRateHint')}</p>
		</div>
	{:else}
		<button type="button" class="text-sm font-medium text-primary hover:underline" onclick={() => (showExtra = true)}>{t('helpers.setExtraRate')}</button>
	{/if}
</fieldset>
