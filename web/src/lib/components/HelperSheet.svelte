<script lang="ts">
	// Adds a helper, or edits one. A new helper's pay is part of the form; an
	// existing helper's pay is edited here only while it has never changed
	// (afterwards, a pay change is its own step, so the history stays true).
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import { today } from '$lib/format';
	import { WORKS, draftFrom, formatPhone, termsFrom } from '$lib/helpers';
	import { uuid } from '$lib/id';
	import { LANGUAGES, t } from '$lib/i18n/index.svelte';
	import { toast } from '$lib/stores.svelte';
	import type { Helper, Locale, Work } from '$lib/types';
	import Modal from './Modal.svelte';
	import TermsFields from './TermsFields.svelte';

	let {
		helper = null,
		leaving = false,
		onsaved,
		onclose
	}: { helper?: Helper | null; leaving?: boolean; onsaved: (h: Helper) => void; onclose: () => void } = $props();

	// Taken once when the sheet opens (later changes to `helper` do not reset what is being typed).
	const initial = (() => helper)();
	const startLeaving = (() => leaving)();
	const editsTerms = !initial || (initial.history?.length ?? 1) === 1;
	let name = $state(initial?.name ?? '');
	let workKind = $state<Work>(initial?.work ?? 'maid');
	let phone = $state(initial?.phone ? formatPhone(initial.phone) : '');
	let start = $state(initial?.start_date ?? today());
	let left = $state(!!initial?.end_date || startLeaving);
	let end = $state(initial?.end_date ?? today());
	let note = $state(initial?.note ?? '');
	let language = $state<string>(initial?.language ?? '');
	let draft = $state(draftFrom(initial?.history?.[0] ?? initial?.terms ?? null));
	let busy = $state(false);
	let error = $state('');

	async function save(e: SubmitEvent) {
		e.preventDefault();
		error = '';
		let terms;
		if (editsTerms) {
			const parsed = termsFrom(draft);
			if ('error' in parsed) {
				error = t(parsed.error);
				return;
			}
			terms = parsed;
		}
		if (left && end < start) {
			error = t('helpers.endBeforeStart');
			return;
		}
		busy = true;
		try {
			const saved = await api.saveHelper(initial?.id ?? uuid(), {
				name,
				work: workKind,
				phone: phone.trim() || null,
				start_date: start,
				end_date: left ? end : null,
				note: note.trim() || null,
				language: (language || null) as Locale | null,
				terms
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

<Modal title={initial ? t('helpers.edit') : t('helpers.add')} {onclose}>
	<form id="helper-form" class="space-y-5" onsubmit={save}>
		<div>
			<label class="label" for="h-name">{t('helpers.name')}</label>
			<input id="h-name" class="input" bind:value={name} maxlength="60" autocomplete="off" placeholder={t('helpers.namePlaceholder')} required />
		</div>

		<div>
			<span class="label" id="h-work">{t('helpers.work')}</span>
			<div class="grid grid-cols-3 gap-2" role="radiogroup" aria-labelledby="h-work">
				{#each WORKS as w (w.key)}
					<button
						type="button"
						role="radio"
						aria-checked={workKind === w.key}
						class="flex flex-col items-center gap-1 rounded-xl border px-1 py-2.5 text-xs font-medium transition-colors {workKind === w.key
							? 'border-primary bg-primary-soft text-primary'
							: 'border-border bg-surface hover:bg-surface-2'}"
						onclick={() => (workKind = w.key)}
					>
						<w.icon size={20} />
						<span class="text-center leading-tight">{t(w.label)}</span>
					</button>
				{/each}
			</div>
		</div>

		<div class="grid sm:grid-cols-2 gap-4">
			<div>
				<label class="label" for="h-phone">{t('helpers.phone')}</label>
				<input id="h-phone" class="input" type="tel" inputmode="tel" autocomplete="off" bind:value={phone} placeholder="98765 43210" />
				<p class="text-xs text-muted mt-1.5">{t('helpers.phoneHint')}</p>
			</div>
			<div>
				<label class="label" for="h-start">{t('helpers.startDate')}</label>
				<input id="h-start" class="input" type="date" bind:value={start} required />
			</div>
		</div>

		{#if editsTerms}
			<div class="rounded-2xl bg-surface-2 p-4">
				<h3 class="font-semibold mb-3">{t('helpers.pay')}</h3>
				<TermsFields bind:draft idPrefix="h" />
			</div>
		{:else}
			<p class="text-sm text-muted rounded-2xl bg-surface-2 p-4">{t('helpers.payElsewhere')}</p>
		{/if}

		{#if initial}
			<div class="space-y-3">
				<label class="flex items-center gap-3 text-sm font-medium">
					<input type="checkbox" class="size-4 accent-[var(--primary)]" bind:checked={left} />
					{t('helpers.hasLeft')}
				</label>
				{#if left}
					<div>
						<label class="label" for="h-end">{t('helpers.lastDay')}</label>
						<input id="h-end" class="input" type="date" bind:value={end} min={start} required />
					</div>
				{/if}
			</div>
		{/if}

		<div>
			<label class="label" for="h-lang">{t('share.slipLanguage')}</label>
			<select id="h-lang" class="input" bind:value={language}>
				<option value="">{t('share.sameAsMine')}</option>
				{#each LANGUAGES as l (l.code)}<option value={l.code}>{l.label}</option>{/each}
			</select>
		</div>
		<div>
			<label class="label" for="h-note">{t('helpers.note')}</label>
			<textarea id="h-note" class="input h-auto min-h-20 py-2.5" maxlength="500" bind:value={note} placeholder={t('helpers.notePlaceholder')}></textarea>
		</div>

		{#if error}<p class="text-sm text-danger" role="alert">{error}</p>{/if}
	</form>
	{#snippet footer()}
		<button class="btn-ghost" type="button" onclick={onclose}>{t('common.cancel')}</button>
		<button class="btn-primary" type="submit" form="helper-form" disabled={busy}>{initial ? t('common.save') : t('helpers.add')}</button>
	{/snippet}
</Modal>
