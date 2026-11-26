<script lang="ts">
	import GettingStarted from '$lib/components/GettingStarted.svelte';
	import { t } from '$lib/i18n/index.svelte';
	import { currentMe } from '$lib/stores.svelte';

	const me = $derived(currentMe());
	const hour = new Date().getHours();
	const greeting = $derived(hour < 12 ? t('home.morning') : hour < 17 ? t('home.afternoon') : t('home.evening'));
</script>

<svelte:head><title>{t('nav.home')} · Dennoly</title></svelte:head>

<div class="pt-3 lg:pt-1 space-y-6 max-w-3xl">
	<div>
		<p class="text-muted text-sm">{greeting}, {me.display_name.split(' ')[0]}</p>
		<h1 class="text-xl sm:text-2xl font-bold tracking-tight mt-1">{t('home.title')}</h1>
	</div>
	{#if me.role === 'admin' && !me.checklist_hidden}<GettingStarted />{/if}
</div>
