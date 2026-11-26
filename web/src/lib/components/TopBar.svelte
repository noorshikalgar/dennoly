<script lang="ts">
	import { CloudOff, LogOut, Menu as MenuIcon, RefreshCw, Settings } from '@lucide/svelte';
	import { goto } from '$app/navigation';
	import { api } from '$lib/api';
	import { t } from '$lib/i18n/index.svelte';
	import { clearApiCache, clearOutbox, flush, outbox } from '$lib/outbox.svelte';
	import { session } from '$lib/stores.svelte';
	import { confirmDialog, ui } from '$lib/ui.svelte';
	import Avatar from './Avatar.svelte';
	import Logo from './Logo.svelte';
	import Menu from './Menu.svelte';

	let menu = $state<{ x: number; y: number } | null>(null);

	async function signOut() {
		if (outbox.ops.length) {
			const ok = await confirmDialog({
				title: t('offline.signOutTitle'),
				message: t('offline.signOutConfirm', { n: outbox.ops.length }),
				confirmLabel: t('common.signOut'),
				danger: true
			});
			if (!ok) return;
		}
		await api.logout().catch(() => {});
		await clearOutbox();
		await clearApiCache();
		session.me = null;
		goto('/login');
	}
</script>

<header class="sticky top-0 z-30 bg-bg/85 backdrop-blur border-b border-border lg:border-0 pt-[env(safe-area-inset-top)]">
	<div class="flex items-center gap-2 h-16 px-3 lg:px-8">
		<button class="icon-btn lg:hidden" aria-label={t('nav.menu')} onclick={() => (ui.sidebarOpen = true)}>
			<MenuIcon size={22} />
		</button>
		<a href="/" class="lg:hidden mr-auto" aria-label="Dennoly"><Logo size={28} wordmark /></a>
		<div class="flex items-center gap-1 ml-auto">
			{#if outbox.ops.length}
				<button
					class="inline-flex items-center gap-1.5 h-8 px-3 rounded-full text-xs font-semibold bg-warning-soft text-warning"
					title={outbox.ops.map((o) => o.label).join('\n')}
					onclick={() => flush()}
				>
					<RefreshCw size={14} class={outbox.syncing ? 'animate-spin' : ''} />{t('offline.waiting', { n: outbox.ops.length })}
				</button>
			{:else if !outbox.online}
				<span class="inline-flex items-center gap-1.5 h-8 px-3 rounded-full text-xs font-semibold bg-surface-2 text-muted" role="status">
					<CloudOff size={14} />{t('offline.offline')}
				</span>
			{/if}
			{#if session.me}
				<button
					class="rounded-full p-0.5 hover:ring-4 hover:ring-primary/15 transition"
					aria-label={session.me.display_name}
					onclick={(e) => {
						const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
						menu = { x: r.right - 220, y: r.bottom + 8 };
					}}
				>
					<Avatar name={session.me.display_name} color={session.me.avatar_color} size={36} />
				</button>
			{/if}
		</div>
	</div>
</header>

{#if menu}
	<Menu
		x={menu.x}
		y={menu.y}
		onclose={() => (menu = null)}
		items={[
			{ label: t('nav.settings'), icon: Settings, run: () => goto('/settings') },
			{ label: t('common.signOut'), icon: LogOut, run: signOut, separatorBefore: true }
		]}
	/>
{/if}
