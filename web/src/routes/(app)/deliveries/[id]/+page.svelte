<script lang="ts">
	import { ArrowLeft, MessageCircle, PauseCircle, Pencil, Phone, Trash, TrendingUp, X } from '@lucide/svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { api, ApiError } from '$lib/api';
	import { reportError } from '$lib/actions';
	import DeliveryBillCard from '$lib/components/DeliveryBillCard.svelte';
	import DeliveryCalendar from '$lib/components/DeliveryCalendar.svelte';
	import DeliverySheet from '$lib/components/DeliverySheet.svelte';
	import Modal from '$lib/components/Modal.svelte';
	import PauseSheet from '$lib/components/PauseSheet.svelte';
	import { changed } from '$lib/data.svelte';
	import { ALL_DAYS, deliveryKind, daysLabel, delivers, parseQty, priceLabel, qtyText, qtyWithUnit, unitLabel, unitWord } from '$lib/deliveries';
	import { sendUnpause } from '$lib/delivery-sends';
	import { amountInputValue, formatDate, formatMoney, parseAmount, thisMonth, today } from '$lib/format';
	import { WEEKDAYS, formatPhone, telLink, weekdayName, whatsappChat } from '$lib/helpers';
	import { t } from '$lib/i18n/index.svelte';
	import { currentMe, toast } from '$lib/stores.svelte';
	import type { Delivery, UsualFrom } from '$lib/types';
	import { confirmDialog } from '$lib/ui.svelte';

	const me = $derived(currentMe());
	const isAdmin = $derived(me.role === 'admin');
	const id = $derived(page.params.id ?? '');
	let month = $state(thisMonth());
	let item = $state<Delivery | null>(null);
	let missing = $state(false);
	let editing = $state(false);
	let pausing = $state(false);
	let reload = $state(0);

	$effect(() => {
		const want = id;
		const m = month;
		void reload;
		api.delivery(want, m).then(
			(d) => ((item = d), (missing = false)),
			(e) => {
				if (e instanceof ApiError && (e.status === 404 || e.status === 400)) missing = true;
				else reportError(e);
			}
		);
	});
	const refresh = () => {
		reload++;
		changed();
	};

	// A new usual quantity or price from a date onwards.
	let changing = $state<UsualFrom | null>(null);
	let uFrom = $state(today());
	let uQty = $state('1');
	let uDays = $state(ALL_DAYS);
	let uPrice = $state('');
	let uError = $state('');
	function startChange(entry: UsualFrom | null) {
		const base = entry ?? item!.usual;
		changing = entry ?? { ...base, from: '' };
		uFrom = entry?.from ?? today();
		uQty = qtyText(base.qty).replace('½', '.5');
		uDays = base.days;
		uPrice = amountInputValue(base.price);
		uError = '';
	}
	async function saveChange(e: SubmitEvent) {
		e.preventDefault();
		const qty = parseQty(uQty), price = parseAmount(uPrice);
		if (!qty) return void (uError = t('dform.qtyInvalid'));
		if (price === null) return void (uError = t('helpers.amountInvalid'));
		if (!uDays) return void (uError = t('dform.noDays'));
		try {
			item = await api.saveUsual(item!.id, uFrom, { qty, days: uDays, price });
			changing = null;
			toast(t('dusual.saved', { date: formatDate(uFrom) }), 'success');
			refresh();
		} catch (err) {
			reportError(err);
		}
	}
	async function undoChange(entry: UsualFrom) {
		const ok = await confirmDialog({ title: t('helpers.undoChange'), message: t('dusual.undoConfirm', { date: formatDate(entry.from) }), confirmLabel: t('helpers.undoChange'), danger: true });
		if (!ok) return;
		try {
			item = await api.deleteUsual(item!.id, entry.from);
			refresh();
		} catch (e) {
			reportError(e);
		}
	}
	async function unpause(pid: string) {
		try {
			await sendUnpause(item!, pid);
			refresh();
		} catch (e) {
			reportError(e);
		}
	}
	async function remove() {
		const ok = await confirmDialog({ title: t('ddel.remove'), message: t('ddel.removeConfirm', { name: item!.name }), confirmLabel: t('common.deleteForever'), danger: true });
		if (!ok) return;
		try {
			await api.deleteDelivery(item!.id);
			changed();
			goto('/deliveries');
		} catch (e) {
			reportError(e);
		}
	}

	const k = $derived(item ? deliveryKind(item.kind) : null);
	const upcomingPauses = $derived((item?.pauses ?? []).filter((p) => p.to >= `${month}-01`));
</script>

<svelte:head><title>{item?.name ?? t('nav.deliveries')} · Dennoly</title></svelte:head>

<div class="pt-3 lg:pt-1 max-w-3xl space-y-4">
	<a href="/deliveries" class="inline-flex items-center gap-1.5 text-sm text-muted hover:text-text"><ArrowLeft size={16} />{t('nav.deliveries')}</a>

	{#if missing}
		<div class="card p-8 text-center"><p class="font-semibold">{t('ddel.notFound')}</p><a class="btn-outline mt-4" href="/deliveries">{t('nav.deliveries')}</a></div>
	{:else if !item || !k}
		<div class="card h-40 animate-pulse" aria-hidden="true"></div>
	{:else}
		<section class="card p-5">
			<div class="flex items-start gap-4">
				<span class="size-14 rounded-2xl bg-primary-soft text-primary flex items-center justify-center shrink-0"><k.icon size={28} /></span>
				<div class="flex-1 min-w-0">
					<h1 class="text-xl font-bold tracking-tight break-words">{item.name}</h1>
					<p class="text-sm text-muted">{t(k.label)}{#if item.vendor} · {item.vendor}{/if}</p>
					<p class="text-sm mt-1">{qtyWithUnit(item.usual.qty, item.unit)} · {daysLabel(item.usual.days)} · {priceLabel(item, item.usual.price, me.currency)}</p>
				</div>
				{#if isAdmin}<button class="icon-btn border border-border" aria-label={t('dform.edit')} onclick={() => (editing = true)}><Pencil size={16} /></button>{/if}
			</div>
			{#if item.vendor_phone}
				<div class="grid grid-cols-2 gap-2 mt-4">
					<a class="btn-outline" href={telLink(item.vendor_phone)}><Phone size={17} />{t('helpers.callShort')}</a>
					<a class="btn-outline" href={whatsappChat(item.vendor_phone)} target="_blank" rel="noopener noreferrer"><MessageCircle size={17} />WhatsApp</a>
				</div>
				<p class="text-xs text-muted mt-2 text-center tabular-nums">{formatPhone(item.vendor_phone)}</p>
			{/if}
			{#if item.note}<p class="mt-4 text-sm rounded-xl bg-surface-2 px-3.5 py-2.5">{item.note}</p>{/if}
		</section>

		<DeliveryCalendar {item} {month} locked={!!item.payment} onmonth={(m) => (month = m)} onchange={refresh} />
		<DeliveryBillCard {item} {month} onupdated={(d) => ((item = d), changed())} />

		<section class="card p-5">
			<div class="flex items-center gap-3">
				<h2 class="font-semibold flex-1">{t('dpause.list')}</h2>
				<button class="btn-outline h-9" onclick={() => (pausing = true)}><PauseCircle size={16} />{t('dpause.add')}</button>
			</div>
			{#if upcomingPauses.length === 0}
				<p class="text-sm text-muted mt-2">{t('dpause.none')}</p>
			{:else}
				<ul class="mt-2 divide-y divide-border">
					{#each upcomingPauses as p (p.id)}
						<li class="py-2.5 flex items-center gap-3">
							<span class="flex-1 text-sm">{formatDate(p.from)} – {formatDate(p.to)}{#if p.note}<span class="text-muted"> · {p.note}</span>{/if}</span>
							<button class="icon-btn" aria-label={t('dpause.remove')} onclick={() => unpause(p.id)}><X size={16} /></button>
						</li>
					{/each}
				</ul>
			{/if}
		</section>

		<section class="card p-5">
			<div class="flex items-center gap-3">
				<h2 class="font-semibold flex-1">{t('dusual.title')}</h2>
				{#if isAdmin && (!item.end_date || item.end_date >= today())}<button class="btn-outline h-9" onclick={() => startChange(null)}><TrendingUp size={16} />{t('dusual.change')}</button>{/if}
			</div>
			<ol class="mt-3 divide-y divide-border">
				{#each [...(item.history ?? [])].reverse() as entry, i (entry.from)}
					{@const first = i === (item.history?.length ?? 1) - 1}
					<li class="py-3 flex items-start gap-3">
						<span class="mt-1.5 size-2.5 rounded-full shrink-0 {entry.from === item.usual.from ? 'bg-primary' : 'bg-border'}"></span>
						<div class="flex-1 min-w-0">
							<div class="font-semibold">{qtyWithUnit(entry.qty, item.unit)} · {priceLabel(item, entry.price, me.currency)}</div>
							<div class="text-sm text-muted">{daysLabel(entry.days)}</div>
							<div class="text-xs text-muted mt-0.5">{first ? t('dusual.since', { date: formatDate(entry.from) }) : t('dusual.from', { date: formatDate(entry.from) })}{#if entry.from === item.usual.from} · <span class="text-primary font-medium">{t('helpers.now')}</span>{/if}</div>
						</div>
						{#if isAdmin}
							<button class="icon-btn" aria-label={t('helpers.editChange')} onclick={() => startChange(entry)}><Pencil size={15} /></button>
							{#if !first}<button class="icon-btn" aria-label={t('helpers.undoChange')} onclick={() => undoChange(entry)}><Trash size={15} /></button>{/if}
						{/if}
					</li>
				{/each}
			</ol>
		</section>

		{#if isAdmin}
			<div class="flex justify-end"><button class="btn-ghost text-danger" onclick={remove}><Trash size={16} />{t('ddel.remove')}</button></div>
		{/if}
	{/if}
</div>

{#if editing && item}
	<DeliverySheet {item} onclose={() => (editing = false)} onsaved={(d) => ((item = d), (editing = false), refresh())} />
{/if}
{#if pausing && item}
	<PauseSheet items={[item]} onclose={() => (pausing = false)} onsaved={() => ((pausing = false), refresh())} />
{/if}
{#if changing && item}
	<Modal title={changing.from ? t('helpers.editChange') : t('dusual.change')} onclose={() => (changing = null)}>
		<form id="usual-form" class="space-y-4" onsubmit={saveChange}>
			<p class="text-sm text-muted">{t('dusual.intro')}</p>
			<div>
				<label class="label" for="u-from">{t('dusual.fromLabel')}</label>
				<input id="u-from" class="input" type="date" bind:value={uFrom} min={item.start_date} max={item.end_date ?? undefined} disabled={!!changing.from} required />
			</div>
			<div class="grid grid-cols-2 gap-3">
				<div>
					<label class="label" for="u-qty">{t('dform.usualQty', { unit: unitLabel(item.unit) })}</label>
					<input id="u-qty" class="input tabular-nums" inputmode="decimal" bind:value={uQty} required />
				</div>
				<div>
					<label class="label" for="u-price">{item.price_kind === 'monthly' ? t('dform.pricePerMonth') : t('dform.pricePerUnit', { unit: unitWord(item.unit) })}</label>
					<div class="relative">
						<span class="absolute left-3.5 top-1/2 -translate-y-1/2 text-muted">₹</span>
						<input id="u-price" class="input pl-8 tabular-nums" inputmode="decimal" bind:value={uPrice} required />
					</div>
				</div>
			</div>
			<div>
				<span class="label" id="u-days">{t('dform.days')}</span>
				<div class="grid grid-cols-7 gap-1.5" role="group" aria-labelledby="u-days">
					{#each WEEKDAYS as d (d)}
						<button type="button" class="h-10 rounded-xl border text-sm font-medium {delivers(uDays, d) ? 'border-primary bg-primary-soft text-primary' : 'border-border text-muted'}" aria-pressed={delivers(uDays, d)} aria-label={weekdayName(d, 'long')} onclick={() => (uDays ^= 1 << d)}>{weekdayName(d, 'narrow')}</button>
					{/each}
				</div>
			</div>
			{#if parseAmount(uPrice) && item.usual.price !== parseAmount(uPrice)}
				<p class="text-sm">{t('helpers.until', { pay: priceLabel(item, item.usual.price, me.currency) })} · <span class="font-semibold">{formatMoney(parseAmount(uPrice)! - item.usual.price, me.currency, { sign: true })}</span></p>
			{/if}
			{#if uError}<p class="text-sm text-danger" role="alert">{uError}</p>{/if}
		</form>
		{#snippet footer()}
			<button class="btn-ghost" type="button" onclick={() => (changing = null)}>{t('common.cancel')}</button>
			<button class="btn-primary" type="submit" form="usual-form">{t('common.save')}</button>
		{/snippet}
	</Modal>
{/if}
