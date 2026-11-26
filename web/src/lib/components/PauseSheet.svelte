<script lang="ts">
	// Pauses one delivery, or all of them at once (going away). Each pause
	// is its own request through the outbox, so this works offline too.
	import { reportError } from '$lib/actions';
	import { sendPause } from '$lib/delivery-sends';
	import { localDate, today } from '$lib/format';
	import { uuid } from '$lib/id';
	import { t } from '$lib/i18n/index.svelte';
	import { toast } from '$lib/stores.svelte';
	import type { Delivery } from '$lib/types';
	import Modal from './Modal.svelte';

	let { items, onsaved, onclose }: { items: Delivery[]; onsaved: () => void; onclose: () => void } = $props();

	const all = (() => items.length > 1)();
	let from = $state(today());
	let to = $state(today());
	let note = $state('');
	let busy = $state(false);
	let error = $state('');
	const nights = $derived(Math.round((localDate(to).getTime() - localDate(from).getTime()) / 86400000) + 1);

	async function save(e: SubmitEvent) {
		e.preventDefault();
		error = '';
		if (to < from) return void (error = t('dpause.endBeforeStart'));
		busy = true;
		let done = 0;
		try {
			for (const d of items) {
				if (from < d.start_date || (d.end_date && from > d.end_date)) continue;
				await sendPause(d, uuid(), from, to, note.trim() || null);
				done++;
			}
			toast(t('dpause.saved', { n: done }), 'success');
			onsaved();
		} catch (err) {
			reportError(err);
			if (done) onsaved();
		} finally {
			busy = false;
		}
	}
</script>

<Modal title={all ? t('dpause.allTitle') : t('dpause.title')} {onclose} size="sm">
	<form id="pause-form" class="space-y-4" onsubmit={save}>
		<p class="text-sm text-muted">{all ? t('dpause.allIntro', { n: items.length }) : t('dpause.intro', { name: items[0]?.name ?? '' })}</p>
		<div class="grid grid-cols-2 gap-3">
			<div>
				<label class="label" for="p-from">{t('dpause.from')}</label>
				<input id="p-from" class="input" type="date" bind:value={from} oninput={() => to < from && (to = from)} required />
			</div>
			<div>
				<label class="label" for="p-to">{t('dpause.to')}</label>
				<input id="p-to" class="input" type="date" bind:value={to} min={from} required />
			</div>
		</div>
		{#if nights > 0}<p class="text-sm">{t('dpause.days', { n: nights })}</p>{/if}
		<div>
			<label class="label" for="p-note">{t('helpers.note')}</label>
			<input id="p-note" class="input" maxlength="200" bind:value={note} placeholder={t('dpause.notePlaceholder')} />
		</div>
		{#if error}<p class="text-sm text-danger" role="alert">{error}</p>{/if}
	</form>
	{#snippet footer()}
		<button class="btn-ghost" type="button" onclick={onclose}>{t('common.cancel')}</button>
		<button class="btn-primary" type="submit" form="pause-form" disabled={busy}>{t('dpause.save')}</button>
	{/snippet}
</Modal>
