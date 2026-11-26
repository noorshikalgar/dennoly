<script lang="ts">
	// Picks a month (YYYY-MM) with two dropdowns. Safari and Firefox have no
	// <input type="month">, so this works the same everywhere.
	import { INTL_LOCALE, i18n } from '$lib/i18n/index.svelte';

	let {
		value = $bindable(),
		id,
		label,
		allowEmpty = false,
		emptyLabel = ''
	}: { value: string | null; id: string; label: string; allowEmpty?: boolean; emptyLabel?: string } = $props();

	const now = new Date().getFullYear();
	const years = Array.from({ length: 12 }, (_, i) => now - 3 + i);
	const months = $derived(
		Array.from({ length: 12 }, (_, i) => ({
			n: i + 1,
			name: new Intl.DateTimeFormat(INTL_LOCALE[i18n.locale], { month: 'long' }).format(new Date(2026, i, 1))
		}))
	);

	const year = $derived(value ? Number(value.slice(0, 4)) : null);
	const month = $derived(value ? Number(value.slice(5, 7)) : null);
	/** "No end" chosen: there is no year to pick. */
	const empty = $derived(allowEmpty && !value);

	function set(y: number | null, m: number | null) {
		value = y && m ? `${y}-${String(m).padStart(2, '0')}` : null;
	}
</script>

<div class="grid {empty ? 'grid-cols-1' : 'grid-cols-[1.4fr_1fr]'} gap-2" role="group" aria-label={label}>
	<select
		{id}
		class="input"
		aria-label={label}
		value={month ?? ''}
		onchange={(e) => {
			const m = Number((e.currentTarget as HTMLSelectElement).value) || null;
			set(m ? (year ?? now) : null, m);
		}}
	>
		{#if allowEmpty}<option value="">{emptyLabel}</option>{/if}
		{#each months as m (m.n)}<option value={m.n}>{m.name}</option>{/each}
	</select>
	{#if !empty}
		<select
			class="input"
			aria-label={label}
			value={year ?? ''}
			onchange={(e) => set(Number((e.currentTarget as HTMLSelectElement).value), month ?? 1)}
		>
			{#each years as y (y)}<option value={y}>{y}</option>{/each}
		</select>
	{/if}
</div>
