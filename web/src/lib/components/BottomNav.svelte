<script lang="ts">
	import { page } from '$app/state';
	import { t } from '$lib/i18n/index.svelte';
	import { alerts } from '$lib/data.svelte';
	import { NAV, isActive } from '$lib/nav';

	const path = $derived(page.url.pathname);
	const tabs = $derived(NAV.filter((n) => n.bottom).slice(0, 5));
</script>

<nav
	class="lg:hidden fixed bottom-0 inset-x-0 z-30 bg-surface/95 backdrop-blur border-t border-border
		flex pb-[env(safe-area-inset-bottom)]"
	aria-label="Main"
>
	{#each tabs as tab (tab.href)}
		{@const active = isActive(tab.href, path)}
		<a
			href={tab.href}
			class="flex-1 flex flex-col items-center justify-center gap-1 h-16 text-[0.7rem] {active ? 'text-primary font-semibold' : 'text-muted'}"
			aria-current={active ? 'page' : undefined}
		>
			<span class="relative px-4 py-1 rounded-full {active ? 'bg-primary-soft' : ''}">
				<tab.icon size={21} />
				{#if tab.badge && alerts[tab.badge]}
					<span class="absolute -top-1 right-1.5 min-w-4 h-4 px-1 rounded-full bg-danger text-white text-[0.62rem] font-bold grid place-items-center" aria-label={t('nav.needsAttention', { n: alerts[tab.badge] })}>{alerts[tab.badge]}</span>
				{/if}
			</span>
			<span class="truncate max-w-full px-1">{t(tab.short ?? tab.label)}</span>
		</a>
	{/each}
</nav>
