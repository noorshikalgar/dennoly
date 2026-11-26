<script lang="ts">
	// Marks something paid: the date and how. Remembers the last way of paying
	// on this device, since most families always pay the same way.
	import { formatMoney, monthLabel, today } from '$lib/format';
	import { t } from '$lib/i18n/index.svelte';
	import { methodLabel } from '$lib/slip';
	import type { PaidBy } from '$lib/types';
	import Modal from './Modal.svelte';

	let {
		title,
		subtitle,
		amount,
		month,
		onpay,
		onclose
	}: { title: string; subtitle: string; amount: number; month: string; onpay: (paidOn: string, method: PaidBy) => Promise<void>; onclose: () => void } = $props();

	const KEY = 'dennoly-pay-method';
	let method = $state<PaidBy>(
		(() => {
			try {
				const m = localStorage.getItem(KEY);
				return m === 'cash' || m === 'upi' || m === 'bank' ? m : 'upi';
			} catch {
				return 'upi';
			}
		})()
	);
	let paidOn = $state(today());
	let busy = $state(false);

	async function pay() {
		busy = true;
		try {
			localStorage.setItem(KEY, method);
		} catch {
			/* ignore */
		}
		try {
			await onpay(paidOn, method);
		} finally {
			busy = false;
		}
	}
</script>

<Modal {title} {onclose} size="sm">
	<div class="space-y-4">
		<div class="rounded-2xl bg-primary-soft p-4 text-center">
			<div class="text-sm text-muted">{subtitle} · {monthLabel(month)}</div>
			<div class="text-3xl font-bold tabular-nums">{formatMoney(Math.max(0, amount))}</div>
		</div>
		{#if amount < 0}<p class="text-sm text-warning">{t('pay.negative', { amount: formatMoney(-amount) })}</p>{/if}
		<div>
			<label class="label" for="pd-on">{t('pay.paidOn')}</label>
			<input id="pd-on" class="input" type="date" bind:value={paidOn} min="{month}-01" max={today()} />
		</div>
		<div>
			<span class="label" id="pd-method">{t('pay.method')}</span>
			<div class="grid grid-cols-3 gap-2" role="radiogroup" aria-labelledby="pd-method">
				{#each ['cash', 'upi', 'bank'] as const as m (m)}
					<button type="button" role="radio" aria-checked={method === m} class="chip justify-center {method === m ? 'chip-on' : ''}" onclick={() => (method = m)}>{methodLabel(m)}</button>
				{/each}
			</div>
		</div>
		<p class="text-xs text-muted">{t('pay.locks')}</p>
	</div>
	{#snippet footer()}
		<button class="btn-ghost" onclick={onclose}>{t('common.cancel')}</button>
		<button class="btn-primary" disabled={busy || !paidOn} onclick={pay}>{t('pay.confirm')}</button>
	{/snippet}
</Modal>
