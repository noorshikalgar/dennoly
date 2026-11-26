<script lang="ts">
	// Advances, loans, bonuses and deductions of one helper, with what is still
	// to come back. An admin adds and removes them.
	import { BadgeIndianRupee, Gift, HandCoins, Landmark, MinusCircle, Plus, Trash } from '@lucide/svelte';
	import type { Component } from 'svelte';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import { formatDate, formatMoney, monthLabel, parseAmount, shiftMonth, thisMonth, today } from '$lib/format';
	import { uuid } from '$lib/id';
	import { t, type MessageKey } from '$lib/i18n/index.svelte';
	import { currentMe, toast } from '$lib/stores.svelte';
	import type { Helper, MoneyItem, MoneyKind } from '$lib/types';
	import { confirmDialog } from '$lib/ui.svelte';
	import Modal from './Modal.svelte';

	let { helper, onchange }: { helper: Helper; onchange: () => void } = $props();

	const me = $derived(currentMe());
	const isAdmin = $derived(me.role === 'admin');
	let items = $state<MoneyItem[]>([]);
	let adding = $state(false);

	const KINDS: { kind: MoneyKind; icon: Component; label: MessageKey; hint: MessageKey }[] = [
		{ kind: 'advance', icon: HandCoins, label: 'money.advance', hint: 'money.advanceHint' },
		{ kind: 'loan', icon: Landmark, label: 'money.loan', hint: 'money.loanHint' },
		{ kind: 'bonus', icon: Gift, label: 'money.bonus', hint: 'money.bonusHint' },
		{ kind: 'deduction', icon: MinusCircle, label: 'money.deduction', hint: 'money.deductionHint' }
	];
	const kindOf = (k: MoneyKind) => KINDS.find((x) => x.kind === k)!;

	async function load() {
		try {
			items = await api.money(helper.id);
		} catch (e) {
			reportError(e);
		}
	}
	$effect(() => {
		void helper.id;
		load();
	});

	// The add form.
	let kind = $state<MoneyKind>('advance');
	let amount = $state('');
	let date = $state(today());
	let later = $state(false);
	let instalment = $state('');
	let note = $state('');
	let error = $state('');
	let busy = $state(false);

	function start(k: MoneyKind = 'advance') {
		kind = k;
		amount = '';
		date = today();
		later = false;
		instalment = '';
		note = '';
		error = '';
		adding = true;
	}

	async function save(e: SubmitEvent) {
		e.preventDefault();
		error = '';
		const paise = parseAmount(amount);
		if (paise === null) return void (error = t('helpers.amountInvalid'));
		let inst: number | undefined;
		if (kind === 'loan') {
			inst = parseAmount(instalment) ?? undefined;
			if (!inst) return void (error = t('money.instalmentInvalid'));
			if (inst > paise) return void (error = t('money.instalmentTooBig'));
		}
		busy = true;
		try {
			await api.saveMoney(helper.id, uuid(), {
				kind,
				date,
				amount: paise,
				month: later ? shiftMonth(date.slice(0, 7), 1) : undefined,
				instalment: inst,
				note: note.trim() || null
			});
			adding = false;
			toast(t('money.added'), 'success');
			await load();
			onchange();
		} catch (err) {
			reportError(err);
		} finally {
			busy = false;
		}
	}

	async function remove(m: MoneyItem) {
		const ok = await confirmDialog({
			title: t('money.remove'),
			message: t('money.removeConfirm', { what: t(kindOf(m.kind).label), amount: formatMoney(m.amount, me.currency) }),
			confirmLabel: t('common.delete'),
			danger: true
		});
		if (!ok) return;
		try {
			await api.deleteMoney(helper.id, m.id);
			await load();
			onchange();
		} catch (e) {
			reportError(e);
		}
	}

	const months = $derived.by(() => {
		const a = parseAmount(amount), i = parseAmount(instalment);
		return a && i ? Math.ceil(a / i) : null;
	});
	const owed = $derived(items.filter((m) => (m.kind === 'advance' || m.kind === 'loan') && m.remaining > 0).reduce((s, m) => s + m.remaining, 0));
</script>

<section class="card p-5" aria-labelledby="money-title">
	<div class="flex items-center gap-3">
		<h2 id="money-title" class="font-semibold flex-1 flex items-center gap-2"><BadgeIndianRupee size={18} class="text-primary" />{t('money.title')}</h2>
		{#if isAdmin}<button class="btn-outline h-9" onclick={() => start()}><Plus size={16} />{t('money.add')}</button>{/if}
	</div>
	{#if owed}<p class="text-sm mt-2">{t('money.owedTotal', { amount: formatMoney(owed, me.currency) })}</p>{/if}
	{#if items.length === 0}
		<p class="text-sm text-muted mt-3">{t('money.empty')}</p>
	{:else}
		<ul class="mt-3 divide-y divide-border">
			{#each [...items].reverse() as m (m.id)}
				{@const k = kindOf(m.kind)}
				{@const recovered = m.kind === 'advance' || m.kind === 'loan'}
				<li class="py-3 flex items-start gap-3">
					<span class="size-9 rounded-xl flex items-center justify-center shrink-0 {m.kind === 'bonus' ? 'bg-success-soft text-success' : 'bg-surface-2 text-muted'}"><k.icon size={18} /></span>
					<div class="flex-1 min-w-0">
						<div class="flex items-baseline gap-2 flex-wrap">
							<span class="font-medium">{t(k.label)}</span>
							<span class="font-semibold tabular-nums">{formatMoney(m.amount, me.currency)}</span>
						</div>
						<div class="text-xs text-muted">
							{formatDate(m.date)}{#if m.note} · {m.note}{/if}
						</div>
						{#if recovered}
							<div class="text-xs mt-1 {m.remaining ? 'text-warning' : 'text-success'}">
								{#if m.kind === 'loan'}{t('money.instalmentOf', { amount: formatMoney(m.instalment, me.currency), from: monthLabel(m.month) })} · {/if}
								{m.remaining ? t('slip.left', { amount: formatMoney(m.remaining, me.currency) }) : m.last_month >= thisMonth() ? t('money.comesOff', { month: monthLabel(m.last_month) }) : t('money.repaid')}
							</div>
							{#if m.kind === 'loan'}
								<div class="h-1.5 rounded-full bg-surface-3 mt-1.5 overflow-hidden"><div class="h-full bg-success rounded-full" style="width:{((m.amount - m.remaining) / m.amount) * 100}%"></div></div>
							{/if}
						{:else}
							<div class="text-xs text-muted mt-1">{t('money.inMonth', { month: monthLabel(m.month) })}</div>
						{/if}
					</div>
					{#if isAdmin}<button class="icon-btn" aria-label={t('money.remove')} onclick={() => remove(m)}><Trash size={15} /></button>{/if}
				</li>
			{/each}
		</ul>
	{/if}
</section>

{#if adding}
	<Modal title={t('money.addFor', { name: helper.name })} onclose={() => (adding = false)}>
		<form id="money-form" class="space-y-4" onsubmit={save}>
			<div class="grid grid-cols-2 gap-2" role="radiogroup" aria-label={t('money.kind')}>
				{#each KINDS as k (k.kind)}
					<button
						type="button"
						role="radio"
						aria-checked={kind === k.kind}
						class="rounded-xl border p-3 text-left transition-colors {kind === k.kind ? 'border-primary bg-primary-soft' : 'border-border hover:bg-surface-2'}"
						onclick={() => (kind = k.kind)}
					>
						<span class="flex items-center gap-2 text-sm font-semibold {kind === k.kind ? 'text-primary' : ''}"><k.icon size={16} />{t(k.label)}</span>
						<span class="block text-xs text-muted mt-0.5">{t(k.hint)}</span>
					</button>
				{/each}
			</div>
			<div class="grid grid-cols-2 gap-3">
				<div>
					<label class="label" for="m-amount">{t('money.amount')}</label>
					<div class="relative">
						<span class="absolute left-3.5 top-1/2 -translate-y-1/2 text-muted">₹</span>
						<input id="m-amount" class="input pl-8 tabular-nums" inputmode="decimal" autocomplete="off" bind:value={amount} required />
					</div>
				</div>
				<div>
					<label class="label" for="m-date">{t('money.date')}</label>
					<input id="m-date" class="input" type="date" bind:value={date} min={helper.start_date} max={helper.end_date ?? undefined} required />
				</div>
			</div>
			{#if kind === 'loan'}
				<div>
					<label class="label" for="m-inst">{t('money.instalment')}</label>
					<div class="relative">
						<span class="absolute left-3.5 top-1/2 -translate-y-1/2 text-muted">₹</span>
						<input id="m-inst" class="input pl-8 tabular-nums" inputmode="decimal" autocomplete="off" bind:value={instalment} required />
					</div>
					{#if months}<p class="text-xs text-muted mt-1.5">{t('money.monthsN', { n: months })}</p>{/if}
				</div>
			{/if}
			{#if kind === 'advance' || kind === 'loan'}
				<label class="flex items-center gap-3 text-sm">
					<input type="checkbox" class="size-4 accent-[var(--primary)]" bind:checked={later} />
					{t('money.fromNextMonth', { month: monthLabel(shiftMonth(date.slice(0, 7), 1)) })}
				</label>
			{/if}
			<div>
				<label class="label" for="m-note">{t('helpers.note')}</label>
				<input id="m-note" class="input" maxlength="200" bind:value={note} placeholder={t('money.notePlaceholder')} />
			</div>
			{#if error}<p class="text-sm text-danger" role="alert">{error}</p>{/if}
		</form>
		{#snippet footer()}
			<button class="btn-ghost" type="button" onclick={() => (adding = false)}>{t('common.cancel')}</button>
			<button class="btn-primary" type="submit" form="money-form" disabled={busy}>{t('common.save')}</button>
		{/snippet}
	</Modal>
{/if}
