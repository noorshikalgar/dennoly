<script lang="ts">
	// The month's bill for one delivery: its runs of days, the total, and
	// paying it (an admin), which locks the month. Sent to the vendor on WhatsApp.
	import { CircleCheck, Lock, MessageCircle, ReceiptIndianRupee, RotateCcw, Wallet } from '@lucide/svelte';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import { billRows, billText, qtyWithUnit } from '$lib/deliveries';
	import { formatDate, formatMoney, monthLabel, thisMonth, today } from '$lib/format';
	import { t } from '$lib/i18n/index.svelte';
	import { methodLabel } from '$lib/slip';
	import { currentMe, toast } from '$lib/stores.svelte';
	import type { Delivery, PaidBy } from '$lib/types';
	import { confirmDialog } from '$lib/ui.svelte';
	import Modal from './Modal.svelte';
	import ShareSheet from './ShareSheet.svelte';

	let { item, month, onupdated }: { item: Delivery; month: string; onupdated: (d: Delivery) => void } = $props();

	const me = $derived(currentMe());
	const b = $derived(item.bill);
	const rows = $derived(billRows(item, b, me.currency));
	const canPay = $derived(me.role === 'admin' && !item.payment && month <= thisMonth());
	let paying = $state(false);
	let sharing = $state(false);
	let paidOn = $state(today());
	let method = $state<PaidBy>('cash');
	let busy = $state(false);

	async function pay() {
		busy = true;
		try {
			onupdated(await api.payDelivery(item.id, month, { paid_on: paidOn, method }));
			paying = false;
			toast(t('pay.done', { name: item.name, month: monthLabel(month) }), 'success');
		} catch (e) {
			reportError(e);
		} finally {
			busy = false;
		}
	}

	async function reopen() {
		const ok = await confirmDialog({ title: t('pay.reopen'), message: t('pay.reopenConfirm', { month: monthLabel(month) }), confirmLabel: t('pay.reopen') });
		if (!ok) return;
		try {
			onupdated(await api.reopenDelivery(item.id, month));
		} catch (e) {
			reportError(e);
		}
	}
</script>

<section class="card p-5" aria-labelledby="bill-title">
	<div class="flex items-center gap-2">
		<h2 id="bill-title" class="font-semibold flex-1 flex items-center gap-2"><ReceiptIndianRupee size={18} class="text-primary" />{t('dbill.title', { month: monthLabel(month) })}</h2>
		{#if item.payment}<span class="chip h-7 px-2.5 text-xs border-transparent bg-success-soft text-success"><CircleCheck size={14} />{t('pay.paid')}</span>{/if}
	</div>
	{#if rows.length === 0}
		<p class="text-sm text-muted mt-3">{t('dbill.empty')}</p>
	{:else}
		<dl class="mt-3 divide-y divide-border">
			{#each rows as r, i (i)}
				<div class="py-2.5 flex items-start gap-3">
					<dt class="flex-1 min-w-0"><span class="block text-sm">{r.label}</span><span class="block text-xs text-muted">{r.detail}</span></dt>
					<dd class="text-sm font-medium tabular-nums">{formatMoney(r.amount, me.currency)}</dd>
				</div>
			{/each}
			{#if b.rounding}
				<div class="py-2 flex gap-3 text-sm text-muted"><dt class="flex-1">{t('slip.rounding')}</dt><dd class="tabular-nums">{formatMoney(b.rounding, me.currency)}</dd></div>
			{/if}
			<div class="pt-3 flex items-baseline gap-3">
				<dt class="flex-1 font-semibold">{t('dbill.total')}</dt>
				<dd class="text-2xl font-bold tabular-nums tracking-tight">{formatMoney(b.total, me.currency)}</dd>
			</div>
		</dl>
		<p class="text-xs text-muted mt-2">
			{#if item.price_kind === 'per_unit'}{t('dbill.totalUnits', { qty: qtyWithUnit(b.units, item.unit) })}{/if}
			{#if b.paused_days} · {t('dbill.pausedN', { n: b.paused_days })}{/if}
			{#if b.changed_days} · {t('dbill.changedN', { n: b.changed_days })}{/if}
		</p>
	{/if}
	{#if item.payment}
		<p class="mt-3 text-sm rounded-xl bg-success-soft text-success px-3.5 py-2.5 flex items-center gap-2">
			<Lock size={15} />{t('slip.paidOn', { date: formatDate(item.payment.paid_on), method: methodLabel(item.payment.method) })}
		</p>
	{:else if month === thisMonth()}
		<p class="mt-3 text-xs text-muted">{t('dbill.soFar')}</p>
	{/if}
	<div class="mt-4 flex flex-wrap gap-2">
		{#if canPay && rows.length}<button class="btn-primary" onclick={() => ((paidOn = today()), (paying = true))}><Wallet size={17} />{t('pay.markPaid')}</button>{/if}
		{#if rows.length}<button class="btn-outline" onclick={() => (sharing = true)}><MessageCircle size={17} />{t('dbill.send')}</button>{/if}
		{#if item.payment && me.role === 'admin'}<button class="btn-ghost" onclick={reopen}><RotateCcw size={16} />{t('pay.reopen')}</button>{/if}
	</div>
</section>

{#if paying}
	<Modal title={t('pay.title', { name: item.vendor || item.name })} onclose={() => (paying = false)} size="sm">
		<div class="space-y-4">
			<div class="rounded-2xl bg-primary-soft p-4 text-center">
				<div class="text-sm text-muted">{item.name} · {monthLabel(month)}</div>
				<div class="text-3xl font-bold tabular-nums">{formatMoney(b.total, me.currency)}</div>
			</div>
			<div>
				<label class="label" for="dpaid-on">{t('pay.paidOn')}</label>
				<input id="dpaid-on" class="input" type="date" bind:value={paidOn} min="{month}-01" max={today()} />
			</div>
			<div>
				<span class="label" id="dpay-method">{t('pay.method')}</span>
				<div class="grid grid-cols-3 gap-2" role="radiogroup" aria-labelledby="dpay-method">
					{#each ['cash', 'upi', 'bank'] as const as m (m)}
						<button type="button" role="radio" aria-checked={method === m} class="chip justify-center {method === m ? 'chip-on' : ''}" onclick={() => (method = m)}>{methodLabel(m)}</button>
					{/each}
				</div>
			</div>
			<p class="text-xs text-muted">{t('dbill.locks')}</p>
		</div>
		{#snippet footer()}
			<button class="btn-ghost" onclick={() => (paying = false)}>{t('common.cancel')}</button>
			<button class="btn-primary" disabled={busy || !paidOn} onclick={pay}>{t('pay.confirm')}</button>
		{/snippet}
	</Modal>
{/if}

{#if sharing}
	<ShareSheet
		title={t('dbill.send')}
		compose={() => billText(item, b, item.payment, me.household, me.currency)}
		lang={item.language}
		name={item.vendor || item.name}
		phone={item.vendor_phone}
		onclose={() => (sharing = false)}
	/>
{/if}
