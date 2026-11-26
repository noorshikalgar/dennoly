<script lang="ts">
	// The month's slip for one helper: every line, the total, and whether it
	// is paid. An admin marks it paid (which locks the month) or reopens it.
	import { CircleCheck, Lock, MessageCircle, ReceiptIndianRupee, RotateCcw, Wallet } from '@lucide/svelte';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import { formatDate, formatMoney, monthLabel, thisMonth, today } from '$lib/format';
	import { t } from '$lib/i18n/index.svelte';
	import { methodLabel, slipRows, slipText } from '$lib/slip';
	import { currentMe, toast } from '$lib/stores.svelte';
	import type { DayMark, Helper, PaidBy, SlipView } from '$lib/types';
	import { confirmDialog } from '$lib/ui.svelte';
	import Modal from './Modal.svelte';
	import ShareSheet from './ShareSheet.svelte';

	let {
		helper,
		month,
		marks,
		version = 0,
		onpaid
	}: { helper: Helper; month: string; marks: DayMark[]; version?: number; onpaid: (paid: boolean) => void } = $props();

	const me = $derived(currentMe());
	let view = $state<SlipView | null>(null);
	let error = $state(false);
	let paying = $state(false);
	let sharing = $state(false);
	let paidOn = $state(today());
	let method = $state<PaidBy>('upi');
	let busy = $state(false);

	// Reload whenever the month, its marks, or the helper's money change.
	const key = $derived(`${helper.id}|${month}|${version}|${marks.map((m) => m.date + m.kind).join(',')}`);
	$effect(() => {
		void key;
		error = false;
		api.slip(helper.id, month).then(
			(v) => {
				view = v;
				onpaid(!!v.payout);
			},
			() => {
				view = null;
				error = true;
			}
		);
	});

	const rows = $derived(view ? slipRows(view.slip, me.currency) : []);
	const monthMarks = $derived(marks.filter((m) => m.helper_id === helper.id && m.date.startsWith(month)));
	const canPay = $derived(me.role === 'admin' && !view?.payout && month <= thisMonth());

	async function pay() {
		busy = true;
		try {
			view = await api.pay(helper.id, month, { paid_on: paidOn, method });
			paying = false;
			onpaid(true);
			toast(t('pay.done', { name: helper.name, month: monthLabel(month) }), 'success');
		} catch (e) {
			reportError(e);
		} finally {
			busy = false;
		}
	}

	async function reopen() {
		const ok = await confirmDialog({
			title: t('pay.reopen'),
			message: t('pay.reopenConfirm', { month: monthLabel(month) }),
			confirmLabel: t('pay.reopen')
		});
		if (!ok) return;
		try {
			view = await api.reopen(helper.id, month);
			onpaid(false);
		} catch (e) {
			reportError(e);
		}
	}
</script>

<section class="card p-5" aria-labelledby="slip-title">
	<div class="flex items-center gap-2">
		<h2 id="slip-title" class="font-semibold flex-1 flex items-center gap-2"><ReceiptIndianRupee size={18} class="text-primary" />{t('slip.title', { month: monthLabel(month) })}</h2>
		{#if view?.payout}<span class="chip h-7 px-2.5 text-xs border-transparent bg-success-soft text-success"><CircleCheck size={14} />{t('pay.paid')}</span>{/if}
	</div>

	{#if error}
		<p class="text-sm text-muted mt-3">{t('slip.none')}</p>
	{:else if !view}
		<div class="h-32 mt-3 rounded-xl bg-surface-2 animate-pulse" aria-hidden="true"></div>
	{:else}
		<dl class="mt-3 divide-y divide-border">
			{#each rows as r, i (i)}
				<div class="py-2.5 flex items-start gap-3">
					<dt class="flex-1 min-w-0">
						<span class="block text-sm">{r.label}</span>
						{#if r.detail}<span class="block text-xs text-muted">{r.detail}</span>{/if}
					</dt>
					<dd class="text-sm font-medium tabular-nums {r.amount < 0 ? 'text-danger' : ''}">
						{r.amount < 0 ? '−' : i > 0 ? '+' : ''}{formatMoney(Math.abs(r.amount), me.currency)}
					</dd>
				</div>
			{/each}
			<div class="pt-3 flex items-baseline gap-3">
				<dt class="flex-1 font-semibold">{view.slip.total >= 0 ? t('slip.toPay') : t('slip.owed')}</dt>
				<dd class="text-2xl font-bold tabular-nums tracking-tight {view.slip.total < 0 ? 'text-danger' : ''}">{formatMoney(Math.abs(view.slip.total), me.currency)}</dd>
			</div>
		</dl>

		{#if view.payout}
			<p class="mt-3 text-sm rounded-xl bg-success-soft text-success px-3.5 py-2.5 flex items-center gap-2">
				<Lock size={15} />{t('slip.paidOn', { date: formatDate(view.payout.paid_on), method: methodLabel(view.payout.method) })}
			</p>
			{#if view.payout.carried}<p class="mt-2 text-xs text-muted">{t('pay.carried', { amount: formatMoney(view.payout.carried, me.currency) })}</p>{/if}
		{:else if month === thisMonth()}
			<p class="mt-3 text-xs text-muted">{t('slip.soFar')}</p>
		{/if}

		<div class="mt-4 flex flex-wrap gap-2">
			{#if canPay}<button class="btn-primary" onclick={() => ((paidOn = today()), (paying = true))}><Wallet size={17} />{t('pay.markPaid')}</button>{/if}
			<button class="btn-outline" onclick={() => (sharing = true)}><MessageCircle size={17} />{t('slip.send')}</button>
			{#if view.payout && me.role === 'admin'}<button class="btn-ghost" onclick={reopen}><RotateCcw size={16} />{t('pay.reopen')}</button>{/if}
		</div>
	{/if}
</section>

{#if paying && view}
	<Modal title={t('pay.title', { name: helper.name })} onclose={() => (paying = false)} size="sm">
		<div class="space-y-4">
			<div class="rounded-2xl bg-primary-soft p-4 text-center">
				<div class="text-sm text-muted">{monthLabel(month)}</div>
				<div class="text-3xl font-bold tabular-nums">{formatMoney(Math.max(0, view.slip.total), me.currency)}</div>
			</div>
			{#if view.slip.total < 0}<p class="text-sm text-warning">{t('pay.negative', { amount: formatMoney(-view.slip.total, me.currency) })}</p>{/if}
			<div>
				<label class="label" for="paid-on">{t('pay.paidOn')}</label>
				<input id="paid-on" class="input" type="date" bind:value={paidOn} min="{month}-01" max={today()} />
			</div>
			<div>
				<span class="label" id="pay-method">{t('pay.method')}</span>
				<div class="grid grid-cols-3 gap-2" role="radiogroup" aria-labelledby="pay-method">
					{#each ['cash', 'upi', 'bank'] as const as m (m)}
						<button type="button" role="radio" aria-checked={method === m} class="chip justify-center {method === m ? 'chip-on' : ''}" onclick={() => (method = m)}>{methodLabel(m)}</button>
					{/each}
				</div>
			</div>
			<p class="text-xs text-muted">{t('pay.locks')}</p>
		</div>
		{#snippet footer()}
			<button class="btn-ghost" onclick={() => (paying = false)}>{t('common.cancel')}</button>
			<button class="btn-primary" disabled={busy || !paidOn} onclick={pay}>{t('pay.confirm')}</button>
		{/snippet}
	</Modal>
{/if}

{#if sharing && view}
	<ShareSheet
		title={t('slip.send')}
		compose={() => slipText(helper.name, view!.slip, monthMarks, view!.payout, me.household, me.currency)}
		lang={helper.language}
		name={helper.name}
		phone={helper.phone}
		onclose={() => (sharing = false)}
	/>
{/if}
