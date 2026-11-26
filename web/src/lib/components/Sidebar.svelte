<script lang="ts">
	import { page } from '$app/state';
	import { t } from '$lib/i18n/index.svelte';
	import { alerts } from '$lib/data.svelte';
	import { NAV, isActive } from '$lib/nav';
	import { currentMe, session } from '$lib/stores.svelte';
	import { ui } from '$lib/ui.svelte';
	import Logo from './Logo.svelte';

	const me = $derived(currentMe());
	const path = $derived(page.url.pathname);
	const visible = $derived(NAV.filter((n) => !n.adminOnly || me.role === 'admin'));
	const main = $derived(visible.filter((n) => !n.secondary));
	const secondary = $derived(visible.filter((n) => n.secondary));
</script>

{#snippet link(item: (typeof NAV)[number])}
	{@const active = isActive(item.href, path)}
	<a
		href={item.href}
		onclick={() => (ui.sidebarOpen = false)}
		class="flex items-center gap-3 px-3 h-10 rounded-xl text-[0.93rem] transition-colors
			{active ? 'bg-primary-soft text-primary font-semibold' : 'text-text hover:bg-surface-2'}"
		aria-current={active ? 'page' : undefined}
	>
		<item.icon size={19} />
		<span class="flex-1">{t(item.label)}</span>
		{#if item.badge && alerts[item.badge]}
			<span class="min-w-5 h-5 px-1.5 rounded-full bg-danger text-white text-xs font-bold grid place-items-center" aria-label={t('nav.needsAttention', { n: alerts[item.badge] })}>{alerts[item.badge]}</span>
		{/if}
	</a>
{/snippet}

<nav class="flex flex-col h-full w-64 px-3 py-4 gap-1" aria-label="Main">
	<a href="/" class="flex items-center px-3 mb-2" aria-label="Dennoly" onclick={() => (ui.sidebarOpen = false)}>
		<Logo size={32} wordmark />
	</a>
	{#if me.household}
		<div class="px-3 mb-4 text-xs font-medium text-muted truncate">{me.household}</div>
	{:else}
		<div class="mb-3"></div>
	{/if}

	{#each main as item (item.href)}{@render link(item)}{/each}

	<div class="flex-1"></div>

	{#each secondary as item (item.href)}{@render link(item)}{/each}
</nav>
