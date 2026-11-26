<script lang="ts">
	// Sends a message (a salary slip, a month's bill) on WhatsApp: straight to
	// the person's chat when there is a number, through the phone's share
	// sheet, or copied.
	import { Copy, MessageCircle, Share2 } from '@lucide/svelte';
	import { copyText } from '$lib/actions';
	import { LANGUAGES, i18n, inLocale, t } from '$lib/i18n/index.svelte';
	import type { Locale } from '$lib/types';
	import { toast } from '$lib/stores.svelte';
	import Modal from './Modal.svelte';

	let {
		title,
		text: fixed = '',
		compose,
		lang = null,
		name = null,
		phone = null,
		onsent,
		onclose
	}: {
		title: string;
		text?: string;
		/** Builds the message in a language; the sheet then offers a choice of language. */
		compose?: () => string;
		/** The person's own language, chosen first. */
		lang?: Locale | null;
		/** Whose chat it goes to. */
		name?: string | null;
		/** Digits with the country code, for wa.me. */
		phone?: string | null;
		onsent?: () => void;
		onclose: () => void;
	} = $props();

	let chosen = $state<Locale>((() => lang ?? i18n.locale)());
	const text = $derived(compose ? inLocale(chosen, compose) : fixed);

	const canShare = typeof navigator !== 'undefined' && 'share' in navigator;
	const wa = (to: string | null) => `https://wa.me/${to ?? ''}?text=${encodeURIComponent(text)}`;

	async function share() {
		try {
			await navigator.share({ text });
			onsent?.();
		} catch {
			/* cancelled */
		}
	}
</script>

<Modal {title} {onclose}>
	<div class="space-y-4">
		{#if compose}
			<div class="flex gap-1.5" role="radiogroup" aria-label={t('share.language')}>
				{#each LANGUAGES as l (l.code)}
					<button type="button" role="radio" aria-checked={chosen === l.code} class="chip h-9 {chosen === l.code ? 'chip-on' : ''}" onclick={() => (chosen = l.code)}>{l.label}</button>
				{/each}
			</div>
		{/if}
		<pre class="whitespace-pre-wrap break-words font-sans text-sm bg-surface-2 rounded-2xl p-4 max-h-[45dvh] overflow-y-auto" aria-label={t('share.preview')}>{text}</pre>
		<div class="grid gap-2">
			{#if phone}
				<a class="btn-primary justify-center" href={wa(phone)} target="_blank" rel="noopener noreferrer" onclick={() => { onsent?.(); onclose(); }}>
					<MessageCircle size={18} />{t('share.whatsappTo', { name: name ?? '' })}
				</a>
			{/if}
			<a class="{phone ? 'btn-outline' : 'btn-primary'} justify-center" href={wa(null)} target="_blank" rel="noopener noreferrer" onclick={() => { onsent?.(); onclose(); }}>
				<MessageCircle size={18} />{phone ? t('share.whatsappOther') : t('share.whatsapp')}
			</a>
			<div class="grid grid-cols-2 gap-2">
				{#if canShare}<button class="btn-outline justify-center" onclick={share}><Share2 size={17} />{t('share.share')}</button>{/if}
				<button
					class="btn-outline justify-center {canShare ? '' : 'col-span-2'}"
					onclick={() => copyText(text).then((ok) => toast(ok ? t('share.copied') : t('share.copyFailed'), ok ? 'success' : 'error'))}
					><Copy size={17} />{t('share.copy')}</button
				>
			</div>
		</div>
		{#if name && !phone}<p class="text-xs text-muted">{t('share.noPhone', { name })}</p>{/if}
	</div>
</Modal>
