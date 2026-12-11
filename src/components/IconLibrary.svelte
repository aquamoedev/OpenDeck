<script lang="ts">
	import { invoke } from "@tauri-apps/api/core";
	import MiraboxIcons from "./MiraboxIcons.svelte";
	import type { MiraboxPack } from "$lib/mirabox";
	import { onMount } from "svelte";
	import { t } from "$lib/i18n";
	import {
		addIconPack,
		BUILTIN_ICONS,
		IconPackError,
		listIconPacks,
		loadBuiltinPreviews,
		MAX_ICON_PIXELS,
		MAX_ICONS,
		MAX_PACK_MIB,
		prepareIconPack,
	} from "$lib/iconPacks";
	import type { IconPack } from "$lib/iconPacks";

	export let apply: (source: string, alreadySized: boolean) => void;
	export let selectedImage: string | null;

	let builtinIcons = BUILTIN_ICONS;
	let packs: IconPack[] = [];
	let packIndex: number | string = -1;
	let marketplace: MiraboxPack[] = [];
	let query = "";
	$: needle = query.trim().toLowerCase();
	$: selectedMarket = marketplace.find(pack => pack.id === packIndex);
	async function refreshMarket(id?: string) {
		try {
			marketplace = await invoke<MiraboxPack[]>("list_mirabox_packs") ?? [];
			if (id && marketplace.some(pack => pack.id === id)) packIndex = id;
		} catch { error = new IconPackError("mirabox.storage"); }
	}
	onMount(() => {
		void refreshMarket();
		const refresh = (event: Event) => { void refreshMarket((event as CustomEvent<string>).detail); };
		window.addEventListener("mirabox-installed", refresh);
		return () => window.removeEventListener("mirabox-installed", refresh);
	});
	let folderInput: HTMLInputElement;
	let busy = true;
	let error: IconPackError | undefined;
	let addedPack: string | undefined;
	$: icons = typeof packIndex === "string" ? [] : packIndex < 0 ? builtinIcons : (packs[packIndex]?.icons ?? []);
	$: matches = icons.map(icon => ({ icon, label: packIndex === -1 ? $t(icon.name) : icon.name }))
		.filter(({ label }) => label.toLowerCase().includes(needle));

	onMount(async () => {
		void loadBuiltinPreviews().then((result) => (builtinIcons = result));
		try {
			packs = await listIconPacks();
		} catch {
			error = new IconPackError("icon_pack.storage_error");
		} finally {
			busy = false;
		}
	});

	function directoryPicker(input: HTMLInputElement) {
		input.setAttribute("webkitdirectory", "");
	}

	async function importFolder() {
		const files = Array.from(folderInput.files ?? []);
		folderInput.value = "";
		if (busy || !files.length) return;
		busy = true;
		error = undefined;
		addedPack = undefined;
		try {
			const pack = await prepareIconPack(files);
			await addIconPack(pack);
			packs = [...packs, pack];
			packIndex = packs.length - 1;
			addedPack = pack.name;
		} catch (cause) {
			error = cause instanceof IconPackError ? cause : new IconPackError("icon_pack.storage_error");
		} finally {
			busy = false;
		}
	}
</script>

<section class="editor-section" aria-labelledby="icon-library-title">
	<h3 id="icon-library-title">{$t("icon_pack.title")}</h3>
	<div class="flex flex-wrap items-end gap-2">
		<label class="grid min-w-0 grow gap-1 text-sm">
			{$t("icon_pack.pack")}
			<select class="editor-control w-full" bind:value={packIndex}>
				<option value={-1}>{$t("icon_pack.builtin")}</option>
				{#each packs as pack, index (pack.name)}
					<option value={index}>{pack.name}</option>
				{/each}
				{#if marketplace.length}<optgroup label="Mirabox Space">{#each marketplace as pack (pack.id)}<option value={pack.id}>{pack.name}</option>{/each}</optgroup>{/if}
			</select>
		</label>
		<button class="editor-control" aria-describedby="icon-pack-format" disabled={busy} on:click={() => folderInput.click()}>
			{$t("icon_pack.import")}
		</button>
		<input type="file" multiple hidden use:directoryPicker bind:this={folderInput} on:change={importFolder} />
	</div>
	<p id="icon-pack-format" class="text-xs text-neutral-300">
		{$t("icon_pack.format", { count: MAX_ICONS, mib: MAX_PACK_MIB, pixels: MAX_ICON_PIXELS })}
	</p>
	{#if error}<p role="alert" class="text-sm text-red-300">{$t(error.key, error.vars)}</p>{/if}
	{#if addedPack}<p role="status" class="text-sm text-emerald-300">{$t("icon_pack.imported", { name: addedPack })}</p>{/if}
	<input type="search" class="editor-control w-full" bind:value={query} aria-label={$t("icon_pack.search")} placeholder={$t("icon_pack.search")} />
	{#if selectedMarket}{#key selectedMarket.id}<MiraboxIcons pack={selectedMarket} query={needle} {apply} />{/key}{:else}
	{#if needle}<p role="status" class="text-xs text-neutral-400">{matches.length ? $t("icon_pack.match_count", { count: matches.length }) : $t("icon_pack.no_matches")}</p>{/if}
	<div class="icon-grid">
		{#each matches as {icon, label} (icon.name)}
			<button
				class="editor-control flex min-w-0 flex-col items-center gap-1"
				aria-pressed={selectedImage === icon.source}
				title={label}
				on:click={() => apply(icon.source, icon.source.startsWith("data:image/png;"))}
			>
				<img class="size-12 rounded bg-neutral-950 object-contain" src={icon.source} alt="" loading="lazy" />
				<span class="w-full break-all text-center text-xs">{label}</span>
			</button>
		{/each}
	</div>
	{/if}
</section>

<style>
	.icon-grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(4.5rem, 1fr));
		gap: 0.375rem;
		max-height: 16rem;
		overflow: auto;
		padding: 0.25rem;
	}
</style>
