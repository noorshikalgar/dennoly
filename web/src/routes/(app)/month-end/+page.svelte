<script lang="ts">
	import { ChevronLeft, ChevronRight, CircleCheck, Download, MessageCircle, Wallet } from '@lucide/svelte';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import Avatar from '$lib/components/Avatar.svelte';
	import PayDialog from '$lib/components/PayDialog.svelte';
	import ShareSheet from '$lib/components/ShareSheet.svelte';
	import { changed, changes } from '$lib/data.svelte';
	import { billText, deliveryKind } from '$lib/deliveries';
	import { formatDate, formatMoney, monthLabel, shiftMonth, thisMonth, today } from '$lib/format';
	import { t } from '$lib/i18n/index.svelte';
	import { methodLabel, slipText } from '$lib/slip';
	import { currentMe, toast } from '$lib/stores.svelte';
	import type { DayMark, Delivery, Helper, Locale, PaidBy, SlipView } from '$lib/types';

	const me = $derived(currentMe());
	const isAdmin = $derived(me.role === 'admin');
	// Early in the month, families settle the month before.
	let month = $state(Number(today().slice(8)) <= 10 ? shiftMonth(thisMonth(), -1) : thisMonth());
	let slips = $state<SlipView[]>([]);
	let bills = $state<Delivery[]>([]);
	let helpers = $state<Helper[]>([]);
	let marks = $state<DayMark[]>([]);
	let loaded = $state(false);

	$effect(() => {
		const m = month;
		void changes.version;
		loaded = false;
		Promise.all([api.slips(m), api.bills(m), api.helpers(m), api.attendance(m)]).then(([s, b, h, a]) => {
			slips = s;
			bills = b;
			helpers = h;
			marks = a;
			loaded = true;
		}, reportError);
	});

	const helperOf = (id: string) => helpers.find((h) => h.id === id);
	const due = $derived(
		slips.filter((s) => !s.payout).reduce((n, s) => n + Math.max(0, s.slip.total), 0) + bills.filter((b) => !b.payment).reduce((n, b) => n + b.bill.total, 0)
	);
	const paid = $derived(slips.reduce((n, s) => n + (s.payout?.amount ?? 0), 0) + bills.reduce((n, b) => n + (b.payment?.amount ?? 0), 0));
	const open = $derived(slips.filter((s) => !s.payout).length + bills.filter((b) => !b.payment && b.bill.total > 0).length);

	let paying = $state<{ title: string; subtitle: string; amount: number; run: (on: string, m: PaidBy) => Promise<unknown> } | null>(null);
	let sharing = $state<{ title: string; name: string; phone: string | null; lang: Locale | null; compose: () => string } | null>(null);

	function paySlip(s: SlipView) {
		const h = helperOf(s.helper_id)!;
		paying = { title: t('pay.title', { name: h.name }), subtitle: h.name, amount: s.slip.total, run: (on, m) => api.pay(h.id, month, { paid_on: on, method: m }) };
	}
	function payBill(b: Delivery) {
		paying = { title: t('pay.title', { name: b.vendor || b.name }), subtitle: b.name, amount: b.bill.total, run: (on, m) => api.payDelivery(b.id, month, { paid_on: on, method: m }) };
	}
	async function doPay(on: string, m: PaidBy) {
		try {
			await paying!.run(on, m);
			toast(t('pay.done', { name: paying!.subtitle, month: monthLabel(month) }), 'success');
			paying = null;
			changed();
		} catch (e) {
			reportError(e);
		}
	}
	function sendSlip(s: SlipView) {
		const h = helperOf(s.helper_id)!;
		const own = marks.filter((x) => x.helper_id === h.id);
		sharing = { title: t('slip.send'), name: h.name, phone: h.phone, lang: h.language, compose: () => slipText(h.name, s.slip, own, s.payout, me.household, me.currency) };
	}
	function sendBill(b: Delivery) {
		sharing = { title: t('dbill.send'), name: b.vendor || b.name, phone: b.vendor_phone, lang: b.language, compose: () => billText(b, b.bill, b.payment, me.household, me.currency) };
	}
	const year = $derived(month.slice(0, 4));
</script>

<svelte:head><title>{t('nav.monthEnd')} · Dennoly</title></svelte:head>

{#snippet status(p: { paid_on: string; method: PaidBy } | null, total: number)}
	{#if p}
		<span class="text-xs text-success flex items-center gap-1"><CircleCheck size={13} />{t('slip.paidOn', { date: formatDate(p.paid_on), method: methodLabel(p.method) })}</span>
	{:else if total > 0}
		<span class="text-xs text-warning">{t('mend.pending')}</span>
	{:else}
		<span class="text-xs text-muted">{t('mend.nothing')}</span>
	{/if}
{/snippet}

<div class="pt-3 lg:pt-1 max-w-3xl space-y-4">
	<div>
		<h1 class="text-xl sm:text-2xl font-bold tracking-tight">{t('mend.title')}</h1>
		<p class="text-muted text-sm mt-1">{t('mend.subtitle')}</p>
	</div>

	<div class="card p-4 flex items-center gap-2">
		<button class="icon-btn" aria-label={t('today.previous')} onclick={() => (month = shiftMonth(month, -1))}><ChevronLeft size={20} /></button>
		<h2 class="flex-1 text-center font-semibold">{monthLabel(month)}</h2>
		<button class="icon-btn" aria-label={t('today.next')} disabled={month >= thisMonth()} onclick={() => (month = shiftMonth(month, 1))}><ChevronRight size={20} /></button>
	</div>

	{#if !loaded}
		<div class="card h-48 animate-pulse" aria-hidden="true"></div>
	{:else if slips.length === 0 && bills.length === 0}
		<div class="card p-8 text-center text-muted">{t('mend.empty')}</div>
	{:else}
		<div class="grid grid-cols-2 gap-3">
			<div class="card p-4 {due ? 'bg-warning-soft border-transparent' : ''}">
				<div class="text-sm text-muted">{t('mend.toPay')}</div>
				<div class="text-2xl font-bold tabular-nums">{formatMoney(due, me.currency)}</div>
				<div class="text-xs text-muted">{open ? t('mend.openN', { n: open }) : t('mend.allPaid')}</div>
			</div>
			<div class="card p-4">
				<div class="text-sm text-muted">{t('mend.paid')}</div>
				<div class="text-2xl font-bold tabular-nums">{formatMoney(paid, me.currency)}</div>
			</div>
		</div>

		{#if slips.length}
			<section class="card overflow-hidden" aria-labelledby="mend-helpers">
				<h2 id="mend-helpers" class="font-semibold px-5 pt-4 pb-2">{t('nav.helpers')}</h2>
				<ul class="divide-y divide-border">
					{#each slips as s (s.helper_id)}
						{@const h = helperOf(s.helper_id)}
						{#if h}
							<li class="px-4 py-3 flex flex-wrap items-center gap-x-3 gap-y-2">
								<a href="/helpers/{h.id}" class="flex items-center gap-3 flex-1 min-w-[11rem]">
									<Avatar name={h.name} color={h.color} size={38} />
									<span class="min-w-0">
										<span class="block font-medium truncate">{h.name}</span>
										{@render status(s.payout, s.slip.total)}
									</span>
								</a>
								<span class="font-semibold tabular-nums {s.slip.total < 0 ? 'text-danger' : ''}">{formatMoney(s.payout ? s.payout.amount : s.slip.total, me.currency)}</span>
								<div class="flex gap-1.5">
									<button class="icon-btn border border-border" aria-label={t('mend.sendTo', { name: h.name })} onclick={() => sendSlip(s)}><MessageCircle size={16} /></button>
									{#if isAdmin && !s.payout}<button class="btn-primary h-9 px-3" onclick={() => paySlip(s)}><Wallet size={15} />{t('mend.pay')}</button>{/if}
								</div>
							</li>
						{/if}
					{/each}
				</ul>
			</section>
		{/if}

		{#if bills.length}
			<section class="card overflow-hidden" aria-labelledby="mend-bills">
				<h2 id="mend-bills" class="font-semibold px-5 pt-4 pb-2">{t('nav.deliveries')}</h2>
				<ul class="divide-y divide-border">
					{#each bills as b (b.id)}
						{@const k = deliveryKind(b.kind)}
						<li class="px-4 py-3 flex flex-wrap items-center gap-x-3 gap-y-2">
							<a href="/deliveries/{b.id}" class="flex items-center gap-3 flex-1 min-w-[11rem]">
								<span class="size-[38px] rounded-xl bg-primary-soft text-primary flex items-center justify-center shrink-0"><k.icon size={18} /></span>
								<span class="min-w-0">
									<span class="block font-medium truncate">{b.name}{#if b.vendor}<span class="text-muted font-normal"> · {b.vendor}</span>{/if}</span>
									{@render status(b.payment, b.bill.total)}
								</span>
							</a>
							<span class="font-semibold tabular-nums">{formatMoney(b.bill.total, me.currency)}</span>
							<div class="flex gap-1.5">
								<button class="icon-btn border border-border" aria-label={t('mend.sendTo', { name: b.vendor || b.name })} onclick={() => sendBill(b)}><MessageCircle size={16} /></button>
								{#if isAdmin && !b.payment && b.bill.total > 0}<button class="btn-primary h-9 px-3" onclick={() => payBill(b)}><Wallet size={15} />{t('mend.pay')}</button>{/if}
							</div>
						</li>
					{/each}
				</ul>
			</section>
		{/if}

		<section class="card p-5">
			<h2 class="font-semibold">{t('mend.export')}</h2>
			<p class="text-sm text-muted mt-1">{t('mend.exportHint')}</p>
			<div class="flex flex-wrap gap-2 mt-3">
				<a class="btn-outline" href="/api/export/payments.csv?from={month}&to={month}" download><Download size={16} />{monthLabel(month)}</a>
				<a class="btn-outline" href="/api/export/payments.csv?from={year}-01&to={year}-12" download><Download size={16} />{t('mend.wholeYear', { year })}</a>
				<a class="btn-ghost" href="/year">{t('year.see')}</a>
			</div>
		</section>
	{/if}
</div>

{#if paying}
	<PayDialog title={paying.title} subtitle={paying.subtitle} amount={paying.amount} {month} onpay={doPay} onclose={() => (paying = null)} />
{/if}
{#if sharing}
	<ShareSheet title={sharing.title} compose={sharing.compose} lang={sharing.lang} name={sharing.name} phone={sharing.phone} onclose={() => (sharing = null)} />
{/if}
