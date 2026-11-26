<script lang="ts">
	// Dennoly brand mark: a house with a tick and a morning sun on a sky-blue
	// tile, plus the wordmark. The shapes match static/icons/icon.svg and
	// scripts/make-icons.py. translate="no" keeps browser translation from
	// rewriting the name.
	let {
		size = 32,
		wordmark = false,
		class: className = ''
	}: { size?: number; wordmark?: boolean; class?: string } = $props();
</script>

<span class="inline-flex items-center gap-2.5 {className}">
	<svg width={size} height={size} viewBox="0 0 64 64" aria-hidden={wordmark} role={wordmark ? undefined : 'img'} aria-label={wordmark ? undefined : 'Dennoly'}>
		<rect width="64" height="64" rx="15" fill="#0369A1" />
		<circle cx="48" cy="15" r="5" fill="#FCD34D" />
		<path d="M17 31L32 17L47 31V50H17Z" fill="#E0F2FE" stroke="#E0F2FE" stroke-width="2" stroke-linejoin="round" />
		<path d="M24.5 38.5L30 44L39.5 34" fill="none" stroke="#0369A1" stroke-width="3.6" stroke-linecap="round" stroke-linejoin="round" />
	</svg>
	{#if wordmark}
		<span translate="no" class="font-bold tracking-[-0.03em] text-text leading-none" style="font-size:{Math.round(size * 0.66)}px">Dennoly</span>
	{/if}
</span>
