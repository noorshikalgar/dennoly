<script lang="ts">
	// Admin: database snapshots. Dennoly takes them on a schedule; this
	// lists them, takes one now and downloads them.
	import { DatabaseBackup, Download } from '@lucide/svelte';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import { formatDateTime } from '$lib/format';
	import { t } from '$lib/i18n/index.svelte';
	import { toast } from '$lib/stores.svelte';
	import type { BackupInfo } from '$lib/types';

	let info = $state<BackupInfo | null>(null);
	let busy = $state(false);

	function load() {
		api.backups().then((i) => (info = i)).catch(reportError);
	}
	$effect(load);

	async function now() {
		busy = true;
		try {
			await api.backupNow();
			toast(t('backups.done'), 'success');
			load();
		} catch (e) {
			reportError(e);
		} finally {
			busy = false;
		}
	}

	const size = (b: number) => (b < 1024 * 1024 ? `${Math.max(1, Math.round(b / 1024))} KB` : `${(b / 1024 / 1024).toFixed(1)} MB`);
</script>

<section class="card overflow-hidden">
	<div class="flex flex-wrap items-start justify-between gap-3 px-5 pt-4 pb-3">
		<div class="min-w-0">
			<h2 class="font-semibold">{t('backups.title')}</h2>
			{#if info}
				<p class="text-xs text-muted mt-0.5">
					{info.every_hours ? t('backups.schedule', { hours: info.every_hours, keep: info.keep }) : t('backups.scheduleOff')}
				</p>
			{/if}
		</div>
		<button class="btn-outline h-9 px-3 shrink-0" disabled={busy} onclick={now}><DatabaseBackup size={16} />{t('backups.now')}</button>
	</div>
	{#if info?.items.length}
		<ul class="divide-y divide-border border-t border-border">
			{#each info.items as b (b.name)}
				<li class="flex items-center gap-3 px-5 py-2.5">
					<span class="flex-1 min-w-0">
						<span class="block text-sm font-medium tabular-nums">{formatDateTime(b.created_at)}</span>
						<span class="block text-xs text-muted truncate">{b.name} · {size(b.size)}</span>
					</span>
					<a class="icon-btn" href={api.backupUrl(b.name)} download aria-label={t('backups.download', { name: b.name })}><Download size={17} /></a>
				</li>
			{/each}
		</ul>
	{:else if info}
		<p class="px-5 pb-4 text-sm text-muted">{t('backups.none')}</p>
	{/if}
	<p class="px-5 py-3 border-t border-border text-xs text-muted">{t('backups.restoreHint')}</p>
</section>
