<script lang="ts">
	// Adds a delivery, or edits one. A new delivery's usual quantity, days and
	// price are part of the form; afterwards they change from a date onwards.
	import { Minus, Plus } from '@lucide/svelte';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import { ALL_DAYS, DELIVERY_KINDS, UNITS, deliveryKind, delivers, parseQty, qtyText, stepOf, unitLabel, unitWord } from '$lib/deliveries';
	import { amountInputValue, parseAmount, today } from '$lib/format';
	import { WEEKDAYS, formatPhone, weekdayName } from '$lib/helpers';
	import { uuid } from '$lib/id';
	import { LANGUAGES, t } from '$lib/i18n/index.svelte';
	import { toast } from '$lib/stores.svelte';
	import type { Delivery, DeliveryKind, Locale, PriceKind, Unit } from '$lib/types';
	import Modal from './Modal.svelte';

	let { item = null, onsaved, onclose }: { item?: Delivery | null; onsaved: (d: Delivery) => void; onclose: () => void } = $props();

	const initial = (() => item)();
	const editsUsual = !initial || (initial.history?.length ?? 1) === 1;
	const first = initial?.history?.[0] ?? initial?.usual;
	let kind = $state<DeliveryKind>(initial?.kind ?? 'milk');
	let name = $state(initial?.name ?? '');
	let unit = $state<Unit>(initial?.unit ?? 'litre');
	let priceKind = $state<PriceKind>(initial?.price_kind ?? 'per_unit');
	let qty = $state(first ? qtyText(first.qty).replace('½', '.5') : '1');
	let days = $state(first?.days ?? ALL_DAYS);
	let price = $state(first ? amountInputValue(first.price) : '');
	let vendor = $state(initial?.vendor ?? '');
	let phone = $state(initial?.vendor_phone ? formatPhone(initial.vendor_phone) : '');
	let start = $state(initial?.start_date ?? today());
	let stopped = $state(!!initial?.end_date);
	let end = $state(initial?.end_date ?? today());
	let note = $state(initial?.note ?? '');
	let language = $state<string>(initial?.language ?? '');
	let error = $state('');
	let busy = $state(false);
	let nameTouched = $state(!!initial);

	function pickKind(k: DeliveryKind) {
		kind = k;
		const d = deliveryKind(k);
		if (!initial) {
			unit = d.unit;
			priceKind = d.price;
		}
		if (!nameTouched) name = t(d.label);
	}
	if (!initial) pickKind('milk');

	function bump(n: number) {
		const q = parseQty(qty) ?? 0;
		qty = qtyText(Math.max(stepOf(unit), q + n * stepOf(unit))).replace('½', '.5');
	}

	async function save(e: SubmitEvent) {
		e.preventDefault();
		error = '';
		let usual;
		if (editsUsual) {
			const q = parseQty(qty);
			const p = parseAmount(price);
			if (!q) return void (error = t('dform.qtyInvalid'));
			if (p === null) return void (error = t('helpers.amountInvalid'));
			if (!days) return void (error = t('dform.noDays'));
			usual = { qty: q, days, price: p };
		}
		if (stopped && end < start) return void (error = t('helpers.endBeforeStart'));
		busy = true;
		try {
			const saved = await api.saveDelivery(initial?.id ?? uuid(), {
				name,
				kind,
				unit,
				vendor: vendor.trim() || null,
				vendor_phone: phone.trim() || null,
				price_kind: priceKind,
				start_date: start,
				end_date: stopped ? end : null,
				note: note.trim() || null,
				language: (language || null) as Locale | null,
				usual
			});
			toast(initial ? t('helpers.saved', { name: saved.name }) : t('helpers.added', { name: saved.name }), 'success');
			onsaved(saved);
		} catch (err) {
			reportError(err);
		} finally {
			busy = false;
		}
	}
</script>

<Modal title={initial ? t('dform.edit') : t('dform.add')} {onclose}>
	<form id="delivery-form" class="space-y-5" onsubmit={save}>
		<div class="grid grid-cols-3 gap-2" role="radiogroup" aria-label={t('dform.kind')}>
			{#each DELIVERY_KINDS as k (k.key)}
				<button
					type="button"
					role="radio"
					aria-checked={kind === k.key}
					class="flex flex-col items-center gap-1 rounded-xl border px-1 py-2.5 text-xs font-medium transition-colors {kind === k.key
						? 'border-primary bg-primary-soft text-primary'
						: 'border-border bg-surface hover:bg-surface-2'}"
					onclick={() => pickKind(k.key)}
				>
					<k.icon size={20} /><span class="text-center leading-tight">{t(k.label)}</span>
				</button>
			{/each}
		</div>

		<div class="grid sm:grid-cols-2 gap-4">
			<div>
				<label class="label" for="d-name">{t('helpers.name')}</label>
				<input id="d-name" class="input" bind:value={name} oninput={() => (nameTouched = true)} maxlength="60" required />
			</div>
			<div>
				<label class="label" for="d-unit">{t('dform.unit')}</label>
				<select id="d-unit" class="input" bind:value={unit} disabled={!editsUsual && !!initial}>
					{#each UNITS as u (u)}<option value={u}>{unitLabel(u)}</option>{/each}
				</select>
			</div>
		</div>

		{#if editsUsual}
			<div class="rounded-2xl bg-surface-2 p-4 space-y-4">
				<div class="grid grid-cols-2 gap-2" role="radiogroup" aria-label={t('dform.priceKind')}>
					{#each [['per_unit', 'dform.perUnit', 'dform.perUnitHint'], ['monthly', 'dform.monthly', 'dform.monthlyHint']] as const as [k, label, hint] (k)}
						<button
							type="button"
							role="radio"
							aria-checked={priceKind === k}
							disabled={!!initial?.payment}
							class="rounded-xl border p-3 text-left transition-colors {priceKind === k ? 'border-primary bg-primary-soft' : 'border-border bg-surface hover:bg-surface-2'}"
							onclick={() => (priceKind = k)}
						>
							<span class="block text-sm font-semibold {priceKind === k ? 'text-primary' : ''}">{t(label)}</span>
							<span class="block text-xs text-muted mt-0.5">{t(hint)}</span>
						</button>
					{/each}
				</div>
				<div class="grid grid-cols-2 gap-3">
					<div>
						<label class="label" for="d-qty">{t('dform.usualQty', { unit: unitLabel(unit) })}</label>
						<div class="flex items-center gap-1">
							<button type="button" class="icon-btn border border-border shrink-0" aria-label={t('common.less')} onclick={() => bump(-1)}><Minus size={16} /></button>
							<input id="d-qty" class="input text-center tabular-nums" inputmode="decimal" bind:value={qty} required />
							<button type="button" class="icon-btn border border-border shrink-0" aria-label={t('common.more')} onclick={() => bump(1)}><Plus size={16} /></button>
						</div>
					</div>
					<div>
						<label class="label" for="d-price">{priceKind === 'monthly' ? t('dform.pricePerMonth') : t('dform.pricePerUnit', { unit: unitWord(unit) })}</label>
						<div class="relative">
							<span class="absolute left-3.5 top-1/2 -translate-y-1/2 text-muted">₹</span>
							<input id="d-price" class="input pl-8 tabular-nums" inputmode="decimal" autocomplete="off" bind:value={price} required />
						</div>
					</div>
				</div>
				<div>
					<span class="label" id="d-days">{t('dform.days')}</span>
					<div class="grid grid-cols-7 gap-1.5" role="group" aria-labelledby="d-days">
						{#each WEEKDAYS as d (d)}
							<button
								type="button"
								class="h-10 rounded-xl border text-sm font-medium transition-colors {delivers(days, d) ? 'border-primary bg-primary-soft text-primary' : 'border-border bg-surface text-muted hover:bg-surface-2'}"
								aria-pressed={delivers(days, d)}
								aria-label={weekdayName(d, 'long')}
								onclick={() => (days ^= 1 << d)}>{weekdayName(d, 'narrow')}</button
							>
						{/each}
					</div>
				</div>
			</div>
		{:else}
			<p class="text-sm text-muted rounded-2xl bg-surface-2 p-4">{t('dform.usualElsewhere')}</p>
		{/if}

		<div class="grid sm:grid-cols-2 gap-4">
			<div>
				<label class="label" for="d-vendor">{t('dform.vendor')}</label>
				<input id="d-vendor" class="input" bind:value={vendor} maxlength="60" placeholder={t('dform.vendorPlaceholder')} />
			</div>
			<div>
				<label class="label" for="d-phone">{t('dform.vendorPhone')}</label>
				<input id="d-phone" class="input" type="tel" inputmode="tel" bind:value={phone} placeholder="98765 43210" />
			</div>
		</div>
		<div>
			<label class="label" for="d-start">{t('dform.start')}</label>
			<input id="d-start" class="input" type="date" bind:value={start} required />
		</div>
		{#if initial}
			<label class="flex items-center gap-3 text-sm font-medium">
				<input type="checkbox" class="size-4 accent-[var(--primary)]" bind:checked={stopped} />{t('dform.stopped')}
			</label>
			{#if stopped}
				<div>
					<label class="label" for="d-end">{t('dform.lastDay')}</label>
					<input id="d-end" class="input" type="date" bind:value={end} min={start} required />
				</div>
			{/if}
		{/if}
		<div>
			<label class="label" for="d-lang">{t('share.billLanguage')}</label>
			<select id="d-lang" class="input" bind:value={language}>
				<option value="">{t('share.sameAsMine')}</option>
				{#each LANGUAGES as l (l.code)}<option value={l.code}>{l.label}</option>{/each}
			</select>
		</div>
		<div>
			<label class="label" for="d-note">{t('helpers.note')}</label>
			<input id="d-note" class="input" maxlength="300" bind:value={note} placeholder={t('dform.notePlaceholder')} />
		</div>
		{#if error}<p class="text-sm text-danger" role="alert">{error}</p>{/if}
	</form>
	{#snippet footer()}
		<button class="btn-ghost" type="button" onclick={onclose}>{t('common.cancel')}</button>
		<button class="btn-primary" type="submit" form="delivery-form" disabled={busy}>{initial ? t('common.save') : t('dform.add')}</button>
	{/snippet}
</Modal>
