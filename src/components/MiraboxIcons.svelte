<script lang="ts">
	import { onDestroy } from "svelte";
	import { invoke } from "@tauri-apps/api/core";
	import { t } from "$lib/i18n";
	import { miraboxError, type MiraboxPack } from "$lib/mirabox";
	import type { PackIcon } from "$lib/iconPacks";

	export let pack: MiraboxPack;
	export let apply: (source: string, alreadySized: boolean) => void;
	export let query: string;
	let icons: PackIcon[] = [];
	let offset = 0;
	let history: number[] = [];
	let total = 0;
	let busy = false;
	let error = "";
	let revision = 0;
	let timer: ReturnType<typeof setTimeout>;

	async function load(id: string, search: string, start: number, previous: number[]) {
		const request = ++revision;
		busy = true;
		error = "";
		try {
			const page = await invoke<{icons: PackIcon[]; total: number}>("search_mirabox_icons", { id, query: search, offset: start });
			if (revision !== request) return;
			icons = page.icons;
			total = page.total;
			offset = start;
			history = previous;
		} catch (cause) { if (revision === request) error = miraboxError(cause); }
		finally { if (revision === request) busy = false; }
	}

	function restart(id: string, search: string) {
		clearTimeout(timer);
		revision++;
		busy = true;
		error = "";
		icons = [];
		history = [];
		offset = 0;
		total = 0;
		timer = setTimeout(() => void load(id, search, 0, []), search ? 150 : 0);
	}
	$: restart(pack.id, query);
	onDestroy(() => { clearTimeout(timer); revision++; });
</script>

{#if error}<p role="alert">{$t(error)}</p>{/if}
{#if !busy && !error && !total}
	<p role="status" class="text-xs text-neutral-400">{$t('icon_pack.no_matches')}</p>
{:else}
	<div class="pages">
		<button class="editor-control" disabled={!history.length || busy} aria-label={$t('mirabox.previous')} on:click={() => load(pack.id, query, history[history.length - 1], history.slice(0, -1))}>‹</button>
		<span aria-live="polite">{busy ? $t('mirabox.loading') : `${icons.length ? offset + 1 : 0}–${offset + icons.length} / ${total}`}</span>
		<button class="editor-control" disabled={busy || offset + icons.length >= total} aria-label={$t('mirabox.next')} on:click={() => load(pack.id, query, offset + icons.length, [...history, offset])}>›</button>
	</div>
{/if}
<div class="tiles">
	{#each icons as icon}
		<button class="editor-control" title={icon.name} on:click={() => apply(icon.source, false)}>
			<img alt="" src={icon.source} loading="lazy" /><span>{icon.name}</span>
		</button>
	{/each}
</div>
<style>
	.pages { display: flex; gap: .5rem; justify-content: space-between; align-items: center; font-size: .82rem; }
	.tiles { display: grid; grid-template-columns: repeat(auto-fill,minmax(4.5rem,1fr)); gap: .375rem; }
	.tiles button { min-width: 0; } .tiles img { width: 3rem; height: 3rem; object-fit: contain; margin: auto; border-radius: .25rem; background: light-dark(#737e87,#263039); }
	.tiles span { display: block; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; font-size: .75rem; }
</style>
