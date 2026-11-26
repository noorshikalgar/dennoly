<script lang="ts">
	// A pay change from a month onwards, or a correction of one already made.
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import { formatMoney, monthLabel, shiftMonth, thisMonth } from '$lib/format';
	import { draftFrom, payLabel, termsFrom } from '$lib/helpers';
	import { t } from '$lib/i18n/index.svelte';
	import { toast } from '$lib/stores.svelte';
	import type { Helper, TermsFrom } from '$lib/types';
	import Modal from './Modal.svelte';
	import MonthField from './MonthField.svelte';
	import TermsFields from './TermsFields.svelte';

	let {
		helper,
		entry = null,
		onsaved,
		onclose
	}: { helper: Helper; entry?: TermsFrom | null; onsaved: (h: Helper) => void; onclose: () => void } = $props();

	const initial = (() => ({ helper, entry }))();
	const history = initial.helper.history ?? [initial.helper.terms];
	const startMonth = initial.helper.start_date.slice(0, 7);
	const latest = history[history.length - 1];
	// A raise usually starts next month; never before they joined.
	const suggested = shiftMonth(thisMonth(), 1) > startMonth ? shiftMonth(thisMonth(), 1) : startMonth;
	let month = $state<string | null>(initial.entry?.from_month ?? suggested);
	let draft = $state(draftFrom(initial.entry ?? latest));
	let busy = $state(false);
	let error = $state('');

	/** The terms before the chosen month, to compare against. */
	const before = $derived(month ? [...history].reverse().find((h) => h.from_month < month!) : undefined);
	const change = $derived.by(() => {
		const parsed = termsFrom(draft);
		if ('error' in parsed || !before || before.pay_kind !== parsed.pay_kind) return null;
		const diff = parsed.amount - before.amount;
		return diff === 0 ? null : { diff, pct: Math.round((diff / before.amount) * 1000) / 10 };
	});

	async function save(e: SubmitEvent) {
		e.preventDefault();
		error = '';
		const parsed = termsFrom(draft);
		if ('error' in parsed) {
			error = t(parsed.error);
			return;
		}
		if (!month || month < startMonth) {
			error = t('helpers.changeBeforeStart');
			return;
		}
		busy = true;
		try {
			const saved = await api.saveTerms(initial.helper.id, month, parsed);
			toast(t('helpers.payChanged', { month: monthLabel(month) }), 'success');
			onsaved(saved);
		} catch (err) {
			reportError(err);
		} finally {
			busy = false;
		}
	}
</script>

<Modal title={initial.entry ? t('helpers.editChange') : t('helpers.payChange')} {onclose}>
	<form id="terms-form" class="space-y-5" onsubmit={save}>
		<p class="text-sm text-muted">{t('helpers.payChangeIntro', { name: initial.helper.name })}</p>
		<MonthField bind:value={month} id="t-month" label={t('helpers.fromMonth')} />
		{#if before}
			<p class="text-sm rounded-xl bg-surface-2 px-3.5 py-2.5">
				{t('helpers.until', { pay: payLabel(before) })}
				{#if change}
					<span class="font-semibold {change.diff > 0 ? 'text-success' : 'text-danger'}">
						· {formatMoney(change.diff, 'INR', { sign: true })} ({change.pct > 0 ? '+' : ''}{change.pct}%)</span
					>
				{/if}
			</p>
		{/if}
		<TermsFields bind:draft idPrefix="t" />
		{#if error}<p class="text-sm text-danger" role="alert">{error}</p>{/if}
	</form>
	{#snippet footer()}
		<button class="btn-ghost" type="button" onclick={onclose}>{t('common.cancel')}</button>
		<button class="btn-primary" type="submit" form="terms-form" disabled={busy}>{t('common.save')}</button>
	{/snippet}
</Modal>
