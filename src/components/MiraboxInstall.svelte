<script lang="ts">
	import { onMount } from "svelte";
	import { invoke } from "@tauri-apps/api/core";
	import { listen } from "@tauri-apps/api/event";
	import { t } from "$lib/i18n";
	import { miraboxError, type MiraboxProduct, type MiraboxPack } from "$lib/mirabox";

	let dialog: HTMLDialogElement;
	let product: MiraboxProduct | null = null;
	let installed: MiraboxPack | null = null;
	let error = "";
	let busy = false;
	let polling = false;
	let notified = false;

	async function next() {
		if (dialog.open) return;
		if (polling) { notified = true; return; }
		notified = false;
		polling = true;
		try {
			const id = await invoke<string | null>("next_mirabox_request");
			if (id == null) return;
			product = null; installed = null; error = "";
			dialog.showModal();
			if (!id) { error = "mirabox.unsupported"; return; }
			product = await invoke("mirabox_product", { id });
		} catch (cause) { error = miraboxError(cause); }
		finally { polling = false; if (notified && !dialog.open) void next(); }
	}
	async function nextAfterClose() { error = ""; product = null; installed = null; await next(); }
	onMount(() => {
		const listener = listen("mirabox-request", next);
		void listener.then(next);
		return () => { void listener.then(stop => stop()); };
	});
	async function install() {
		if (!product || busy) return;
		busy = true; error = "";
		try {
			installed = await invoke<MiraboxPack>("install_mirabox_pack", { id: product.id });
			window.dispatchEvent(new CustomEvent("mirabox-installed", { detail: installed.id }));
		} catch (cause) { error = miraboxError(cause); }
		finally { busy = false; }
	}
</script>

<dialog bind:this={dialog} aria-labelledby="mirabox-title" on:close={nextAfterClose} on:cancel={(e) => { if (busy || polling) e.preventDefault(); }}>
	<h2 id="mirabox-title">{$t("mirabox.title")}</h2>
	{#if installed}
		<p role="status">{$t("mirabox.done", { name: installed.name, count: installed.count })}</p>
	{:else if product}
		<p><strong>{product.name}</strong> · {product.version} {product.size ? `· ${(product.size / 1048576).toFixed(1)} MiB` : ""}</p>
		{#if busy}<p role="status">{$t("mirabox.installing")}</p>{/if}
	{:else if !error}<p role="status">{$t("mirabox.loading")}</p>{/if}
	{#if error}<p role="alert">{$t(error)}</p>{/if}
	<footer>
		<button class="editor-control" disabled={busy || polling} on:click={() => dialog.close()}>{$t("settings.close")}</button>
		{#if product && !installed}<button class="editor-control" disabled={busy} on:click={install}>{$t("mirabox.install")}</button>{/if}
	</footer>
</dialog>

<style>
	dialog { margin: auto; width: min(27rem, 94vw); padding: 1.25rem; border: 1px solid var(--hairline); border-radius: 12px; color: var(--color-neutral-100); background: var(--color-neutral-900); }
	dialog::backdrop { background: #10182080; }
	h2 { font-size: 1.15rem; font-weight: 650; } p { margin-top: .75rem; overflow-wrap: anywhere; } footer { display: flex; justify-content: flex-end; gap: .6rem; margin-top: 1.25rem; }
</style>
