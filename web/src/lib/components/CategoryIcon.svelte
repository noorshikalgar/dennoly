<script lang="ts">
	import { iconFor } from '$lib/icons';

	let { category, size = 40 }: { category: { icon: string; color: string } | undefined; size?: number } = $props();

	const Icon = $derived(iconFor(category?.icon ?? 'dots'));
	const color = $derived(category?.color ?? '#64748b');
</script>

<span
	class="inline-flex items-center justify-center shrink-0 rounded-[30%]"
	style="width:{size}px;height:{size}px;background:color-mix(in srgb, {color} 15%, transparent);color:{color}"
	aria-hidden="true"
>
	<Icon size={Math.round(size * 0.5)} strokeWidth={2.1} />
</span>
