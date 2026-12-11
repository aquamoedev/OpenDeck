<script lang="ts">
	import type { DeviceInfo } from "$lib/DeviceInfo";
	import type { Profile } from "$lib/Profile";
	import { onMount, tick } from "svelte";
	import SquaresFour from "phosphor-svelte/lib/SquaresFour";
	import SlidersHorizontal from "phosphor-svelte/lib/SlidersHorizontal";
	import X from "phosphor-svelte/lib/X";
	import { t } from "$lib/i18n";
	import { initPortBase } from "$lib/ports";
	import { inspectedInstance, inspectedParentAction, panelRequest } from "$lib/propertyInspector";
	import { actionList, deviceSelector, profileManager } from "$lib/singletons";
	import ActionList from "../components/ActionList.svelte";
	import DeviceSelector from "../components/DeviceSelector.svelte";
	import DeviceView from "../components/DeviceView.svelte";
	import NoDevicesDetected from "../components/NoDevicesDetected.svelte";
	import ParentActionView from "../components/ParentActionView.svelte";
	import PluginManager from "../components/PluginManager.svelte";
	import ProfileManager from "../components/ProfileManager.svelte";
	import PropertyInspectorView from "../components/PropertyInspectorView.svelte";
	import SettingsView from "../components/SettingsView.svelte";

	let devices: Record<string, DeviceInfo> = {};
	let selectedDevice: string;
	let selectedProfiles: Record<string, Profile> = {};
	let tab: "library" | "inspector" = "library";
	let drawer = false;
	let narrow = false;
	let appearance = false;
	let draggingAction = false;
	let panelWidth = 350;
	let closeButton: HTMLButtonElement;
	let returnFocus: HTMLElement | null = null;

	initPortBase();
	onMount(() => {
		const media = matchMedia("(max-width: 899px)");
		function layout() { narrow = media.matches; drawer = false; }
		layout();
		media.addEventListener("change", layout);
		const unsubscribe = panelRequest.subscribe(request => {
			if (request) openPanel(request.tab, request.appearance);
		});
		return () => { unsubscribe(); media.removeEventListener("change", layout); };
	});

	function openPanel(next: typeof tab, expand = false) {
		tab = next;
		appearance = expand;
		if (narrow && !drawer) {
			returnFocus = document.activeElement as HTMLElement | null;
			drawer = true;
			void tick().then(() => closeButton?.focus({ preventScroll: true }));
		}
	}
	function closePanel() {
		drawer = false;
		void tick().then(() => returnFocus?.focus({ preventScroll: true }));
	}
	function fitWidth(value: number) { panelWidth = Math.max(280, Math.min(560, value)); }
	function resize(event: PointerEvent) {
		const handle = event.currentTarget as HTMLElement;
		if (handle.hasPointerCapture(event.pointerId)) fitWidth(innerWidth - event.clientX - 18);
	}
	function selectionChanged(selection: typeof $inspectedInstance) {
		if (!narrow && selection) tab = typeof selection === "string" ? "inspector" : "library";
	}
	$: selectionChanged($inspectedInstance);
	function endDrag() {
		if (draggingAction) { draggingAction = false; drawer = false; }
	}
</script>

<svelte:window on:dragover={(e) => e.preventDefault()} on:drop={(e) => { e.preventDefault(); endDrag(); }} on:dragend={endDrag}
	on:keydown={(e) => { if (drawer && e.key === 'Escape' && !document.querySelector('[role="dialog"]')) closePanel(); }} />

<div class="studio" style:--panel-width={`${panelWidth}px`}>
	<header class="toolbar">
		<div class="brand"><SquaresFour weight="fill" size="25" /><strong>OpenDeck</strong></div>
		<div class="device-controls" hidden={!!$inspectedParentAction}>
			<DeviceSelector bind:devices bind:value={selectedDevice} bind:selectedProfiles bind:this={$deviceSelector} />
			{#key selectedDevice}{#if selectedDevice && devices[selectedDevice]}
				<ProfileManager bind:device={devices[selectedDevice]} bind:profile={selectedProfiles[selectedDevice]} bind:this={$profileManager} />
			{/if}{/key}
		</div>
		<div class="tools"><PluginManager /><SettingsView /></div>
	</header>
	<main class="canvas-panel">
		<header class="canvas-heading"><h1>{$t('workspace.device')}</h1>
			{#if narrow}<button class="panel-launch" on:click={() => openPanel('library')}><SquaresFour size="17" />{$t('workspace.library')}</button>{/if}
		</header>
		{#if devices[selectedDevice] && selectedProfiles[selectedDevice]}
			{#if $inspectedParentAction}<ParentActionView bind:profile={selectedProfiles[selectedDevice]} />{/if}
		{/if}
		{#each Object.entries(devices) as [id, device] (id)}
			{#if selectedProfiles[id]}<DeviceView bind:device bind:profile={selectedProfiles[id]} bind:selectedDevice />{/if}
		{/each}
		{#if !devices[selectedDevice]}<NoDevicesDetected />{/if}
	</main>
	<aside class="side-panel" class:drawer class:draggingAction hidden={narrow && !drawer} aria-label={$t('workspace.inspector')}>
		{#if !narrow}
			<button class="resize-handle" aria-label={$t('workspace.resize')} title={$t('workspace.resize')}
				on:pointerdown={(e) => e.currentTarget.setPointerCapture(e.pointerId)} on:pointermove={resize}
				on:keydown={(e) => { if (e.key === 'ArrowLeft' || e.key === 'ArrowRight') { e.preventDefault(); fitWidth(panelWidth + (e.key === 'ArrowLeft' ? 16 : -16)); } }}></button>
		{/if}
		<nav class="panel-nav" aria-label={$t('workspace.inspector')}>
			<button aria-pressed={tab === 'library'} on:click={() => openPanel('library')}><SquaresFour size="17" />{$t('workspace.library')}</button>
			<button aria-pressed={tab === 'inspector'} on:click={() => openPanel('inspector')}><SlidersHorizontal size="17" />{$t('workspace.inspector')}</button>
			{#if narrow}<button class="dismiss" aria-label={$t('settings.close')} bind:this={closeButton} on:click={closePanel}><X size="18" /></button>{/if}
		</nav>
		<div class="library-pane" role="presentation" hidden={tab !== 'library'} on:dragstart={() => { if (narrow) draggingAction = true; }}><ActionList bind:this={$actionList} /></div>
		<div class="inspector-pane" hidden={tab !== 'inspector'}>
			{#if devices[selectedDevice] && selectedProfiles[selectedDevice]}
				<PropertyInspectorView bind:device={devices[selectedDevice]} bind:profile={selectedProfiles[selectedDevice]} bind:appearance />
			{:else}<p class="p-4 text-neutral-400">{$t('workspace.select')}</p>{/if}
		</div>
	</aside>
</div>

<style>
	.studio { display: grid; height: 100dvh; grid-template: auto minmax(0,1fr) / minmax(0,1fr) var(--panel-width); gap: 14px; padding: 0 16px 16px; background: var(--color-neutral-950); }
	.toolbar { grid-column: 1/-1; display: flex; align-items: center; gap: 1.25rem; min-width: 0; min-height: 60px; padding-top: 6px; }
	.brand, .tools, .panel-launch, .panel-nav, .panel-nav button { display: flex; align-items: center; gap: .45rem; }
	.brand { color: var(--accent); }
	.brand strong { color: var(--color-neutral-100); font-size: 1.08rem; letter-spacing: -.035em; }
	.device-controls { min-width: 0; display: flex; align-items: center; gap: 1rem; border-inline-start: 1px solid var(--hairline); padding-inline-start: 1.15rem; }
	.device-controls :global(select) { max-width: 100%; }
	.tools { margin-inline-start: auto; flex-shrink: 0; }
	.canvas-panel, .side-panel { min-width: 0; min-height: 0; display: flex; flex-direction: column; border: 1px solid var(--hairline); border-radius: 16px; background: var(--color-neutral-900); }
	.canvas-panel { overflow: auto; background-color: var(--color-neutral-800); background-image: radial-gradient(var(--canvas-dot) .7px, transparent .8px); background-size: 15px 15px; }
	.canvas-heading { display: flex; justify-content: space-between; align-items: center; padding: 15px 20px; }
	.canvas-heading h1 { font-size: .88rem; font-weight: 650; color: var(--color-neutral-400); }
	.side-panel { position: relative; }
	.panel-nav { flex-shrink: 0; padding: 10px; gap: 4px; border-bottom: 1px solid var(--hairline); }
	.panel-nav button, .panel-launch { padding: .5rem .75rem; border-radius: 8px; color: var(--color-neutral-400); font-size: .86rem; font-weight: 600; }
	.panel-nav button:hover, .panel-launch:hover { background: var(--color-neutral-800); }
	.panel-nav button[aria-pressed='true'], .panel-launch { background: var(--color-sky-950); color: var(--accent); }
	.library-pane, .inspector-pane { flex: 1; min-height: 0; overflow: auto; border-radius: 0 0 16px 16px; }
	.library-pane { display: flex; flex-direction: column; }
	.resize-handle { position: absolute; inset: .5rem 100% .5rem auto; width: 14px; cursor: col-resize; touch-action: none; }
	.resize-handle::after { content: ''; display: block; width: 3px; height: 28px; margin: auto; border-radius: 4px; background: var(--hairline); }
	@media(max-width:899px) {
		.studio { grid-template-columns: minmax(0,1fr); gap: 6px; padding: 0 10px 10px; }
		.toolbar { gap: .65rem; flex-wrap: wrap; padding: .5rem 0; }
		.device-controls { flex: 1; flex-wrap: wrap; gap: .1rem .5rem; }
		.side-panel { position: fixed; inset: 8px 8px 8px auto; width: min(390px, calc(100vw - 24px)); z-index: 15; box-shadow: -10px 0 50px #06141f38; }
		.dismiss { margin-inline-start: auto; }
		.draggingAction { opacity: 0; pointer-events: none; }
	}
	@media(max-width:560px) { .brand strong { display: none; } .device-controls { padding-inline-start: .5rem; } }
</style>
