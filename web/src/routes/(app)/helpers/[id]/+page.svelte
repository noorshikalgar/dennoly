<script lang="ts">
	import { ArrowLeft, CalendarRange, LogOut, MessageCircle, Pencil, Phone, Trash, TrendingUp } from '@lucide/svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { api, ApiError } from '$lib/api';
	import { reportError } from '$lib/actions';
	import Avatar from '$lib/components/Avatar.svelte';
	import HelperSheet from '$lib/components/HelperSheet.svelte';
	import MonthCalendar from '$lib/components/MonthCalendar.svelte';
	import { withPending } from '$lib/attendance.svelte';
	import TermsSheet from '$lib/components/TermsSheet.svelte';
	import { changed } from '$lib/data.svelte';
	import { formatDate, formatMoney, monthLabel, thisMonth, today } from '$lib/format';
	import { formatPhone, hasLeft, notYetJoined, payLabel, telLink, termsLine, whatsappChat, work } from '$lib/helpers';
	import { t } from '$lib/i18n/index.svelte';
	import { currentMe, toast } from '$lib/stores.svelte';
	import type { DayMark, Helper, TermsFrom } from '$lib/types';
	import { confirmDialog } from '$lib/ui.svelte';

	const me = $derived(currentMe());
	const isAdmin = $derived(me.role === 'admin');
	const id = $derived(page.params.id ?? '');
	const month = thisMonth();
	let helper = $state<Helper | null>(null);
	let missing = $state(false);
	let editing = $state<false | 'edit' | 'leave'>(false);
	let terms = $state<{ entry: TermsFrom | null } | null>(null);
	/** The calendar's month: the helper as of that month (their terms then), and its marks. */
	let calMonth = $state(month);
	let calHelper = $state<Helper | null>(null);
	let marks = $state<DayMark[]>([]);

	$effect(() => {
		const want = id;
		const m = calMonth;
		void helper?.updated_at;
		Promise.all([api.helper(want, m), api.attendance(m, want)]).then(([h, a]) => {
			calHelper = h;
			marks = withPending(a);
		}, () => {});
	});

	$effect(() => {
		const want = id;
		missing = false;
		api.helper(want, month).then(
			(h) => (helper = h),
			(e) => {
				if (e instanceof ApiError && (e.status === 404 || e.status === 400)) missing = true;
				else reportError(e);
			}
		);
	});

	function updated(h: Helper) {
		helper = h;
		editing = false;
		terms = null;
		changed();
	}

	async function undoChange(entry: TermsFrom) {
		if (!helper) return;
		const ok = await confirmDialog({
			title: t('helpers.undoChange'),
			message: t('helpers.undoChangeConfirm', { month: monthLabel(entry.from_month) }),
			confirmLabel: t('helpers.undoChange'),
			danger: true
		});
		if (!ok) return;
		try {
			updated(await api.deleteTerms(helper.id, entry.from_month));
		} catch (e) {
			reportError(e);
		}
	}

	async function remove() {
		if (!helper) return;
		const ok = await confirmDialog({
			title: t('helpers.remove'),
			message: t('helpers.removeConfirm', { name: helper.name }),
			confirmLabel: t('common.deleteForever'),
			danger: true
		});
		if (!ok) return;
		try {
			await api.deleteHelper(helper.id);
			toast(t('helpers.removed', { name: helper.name }), 'success');
			changed();
			goto('/helpers');
		} catch (e) {
			reportError(e);
		}
	}

	const history = $derived(helper?.history ? [...helper.history].reverse() : []);
	const w = $derived(helper ? work(helper.work) : null);
	const day = today();
</script>

<svelte:head><title>{helper?.name ?? t('nav.helpers')} · Dennoly</title></svelte:head>

<div class="pt-3 lg:pt-1 max-w-3xl space-y-4">
	<a href="/helpers" class="inline-flex items-center gap-1.5 text-sm text-muted hover:text-text"><ArrowLeft size={16} />{t('nav.helpers')}</a>

	{#if missing}
		<div class="card p-8 text-center">
			<p class="font-semibold">{t('helpers.notFound')}</p>
			<a class="btn-outline mt-4" href="/helpers">{t('nav.helpers')}</a>
		</div>
	{:else if !helper || !w}
		<div class="card h-40 animate-pulse" aria-hidden="true"></div>
	{:else}
		<section class="card p-5">
			<div class="flex items-start gap-4">
				<Avatar name={helper.name} color={helper.color} size={60} />
				<div class="flex-1 min-w-0">
					<h1 class="text-xl font-bold tracking-tight break-words">{helper.name}</h1>
					<p class="text-sm text-muted flex items-center gap-1.5 mt-0.5"><w.icon size={15} />{t(w.label)}</p>
					<p class="text-sm text-muted mt-1">
						{#if notYetJoined(helper, day)}{t('helpers.startsOn', { date: formatDate(helper.start_date) })}
						{:else if hasLeft(helper, day)}{t('helpers.workedFromTo', { from: formatDate(helper.start_date), to: formatDate(helper.end_date!) })}
						{:else}{t('helpers.since', { date: formatDate(helper.start_date) })}{/if}
					</p>
				</div>
				{#if isAdmin}
					<button class="icon-btn border border-border" aria-label={t('helpers.edit')} onclick={() => (editing = 'edit')}><Pencil size={16} /></button>
				{/if}
			</div>
			{#if helper.phone}
				<div class="grid grid-cols-2 gap-2 mt-4">
					<a class="btn-outline" href={telLink(helper.phone)}><Phone size={17} />{t('helpers.callShort')}</a>
					<a class="btn-outline" href={whatsappChat(helper.phone)} target="_blank" rel="noopener noreferrer"><MessageCircle size={17} />WhatsApp</a>
				</div>
				<p class="text-xs text-muted mt-2 text-center tabular-nums">{formatPhone(helper.phone)}</p>
			{/if}
			{#if helper.note}<p class="mt-4 text-sm whitespace-pre-line rounded-xl bg-surface-2 px-3.5 py-2.5">{helper.note}</p>{/if}
		</section>

		{#if calHelper && calHelper.id === helper.id}
			<MonthCalendar helper={calHelper} month={calMonth} bind:marks onmonth={(m) => (calMonth = m)} />
		{/if}

		{#if helper.estimate.employed_days > 0}
			<section class="card p-5">
				<h2 class="font-semibold flex items-center gap-2"><CalendarRange size={18} class="text-primary" />{monthLabel(month)}</h2>
				<div class="grid grid-cols-3 gap-3 mt-4 text-center">
					<div class="rounded-xl bg-surface-2 py-3">
						<div class="text-lg font-bold tabular-nums">{helper.estimate.working_days}</div>
						<div class="text-xs text-muted">{t('helpers.workingDays')}</div>
					</div>
					<div class="rounded-xl bg-surface-2 py-3">
						<div class="text-lg font-bold tabular-nums">{helper.estimate.employed_days - helper.estimate.working_days}</div>
						<div class="text-xs text-muted">{t('helpers.weekOffDays')}</div>
					</div>
					<div class="rounded-xl bg-primary-soft py-3">
						<div class="text-lg font-bold tabular-nums text-primary">{formatMoney(helper.estimate.amount, me.currency)}</div>
						<div class="text-xs text-muted">{t('helpers.expectedShort')}</div>
					</div>
				</div>
				<p class="text-xs text-muted mt-3">{t('helpers.estimateHint')}</p>
			</section>
		{/if}

		<section class="card p-5">
			<div class="flex items-center gap-3">
				<h2 class="font-semibold flex-1">{t('helpers.pay')}</h2>
				{#if isAdmin && !hasLeft(helper, day)}
					<button class="btn-outline h-9" onclick={() => (terms = { entry: null })}><TrendingUp size={16} />{t('helpers.payChange')}</button>
				{/if}
			</div>
			<ol class="mt-3 divide-y divide-border">
				{#each history as entry, i (entry.from_month)}
					{@const first = i === history.length - 1}
					<li class="py-3 flex items-start gap-3">
						<span class="mt-1.5 size-2.5 rounded-full shrink-0 {entry.from_month === helper.terms.from_month ? 'bg-primary' : 'bg-border'}"></span>
						<div class="flex-1 min-w-0">
							<div class="font-semibold">{payLabel(entry, me.currency)}</div>
							<div class="text-sm text-muted">{termsLine(entry)}</div>
							{#if entry.extra_rate}<div class="text-sm text-muted">{t('helpers.extraIs', { amount: formatMoney(entry.extra_rate, me.currency) })}</div>{/if}
							<div class="text-xs text-muted mt-0.5">
								{first ? t('helpers.fromJoining', { month: monthLabel(entry.from_month) }) : t('helpers.fromMonthN', { month: monthLabel(entry.from_month) })}
								{#if entry.from_month === helper.terms.from_month}· <span class="text-primary font-medium">{t('helpers.now')}</span>{/if}
							</div>
						</div>
						{#if isAdmin}
							<button class="icon-btn" aria-label={t('helpers.editChange')} onclick={() => (terms = { entry })}><Pencil size={15} /></button>
							{#if !first}
								<button class="icon-btn" aria-label={t('helpers.undoChange')} onclick={() => undoChange(entry)}><Trash size={15} /></button>
							{/if}
						{/if}
					</li>
				{/each}
			</ol>
		</section>

		{#if isAdmin}
			<div class="flex flex-wrap gap-2 justify-end">
				{#if !helper.end_date}
					<button class="btn-ghost" onclick={() => (editing = 'leave')}><LogOut size={16} />{t('helpers.markLeft')}</button>
				{/if}
				<button class="btn-ghost text-danger" onclick={remove}><Trash size={16} />{t('helpers.remove')}</button>
			</div>
		{/if}
	{/if}
</div>

{#if editing && helper}
	<HelperSheet {helper} leaving={editing === 'leave'} onclose={() => (editing = false)} onsaved={updated} />
{/if}
{#if terms && helper}
	<TermsSheet {helper} entry={terms.entry} onclose={() => (terms = null)} onsaved={updated} />
{/if}
