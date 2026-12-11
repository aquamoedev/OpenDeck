<script lang="ts" context="module">
	let pendingSave = Promise.resolve();
</script>

<script lang="ts">
	import { invoke } from "@tauri-apps/api/core";
	import { onMount } from "svelte";
	import type { ActionInstance } from "$lib/ActionInstance";
	import type { ActionState } from "$lib/ActionState";
	import { t } from "$lib/i18n";
	import { readImageFile } from "$lib/iconPacks";
	import { CanvasLock, renderImage, resizeImage } from "$lib/rendererHelper";
	import IconLibrary from "./IconLibrary.svelte";

	export let instance: ActionInstance;
	export let onChange: (instance: ActionInstance) => void;

	let state = instance.states[instance.current_state] ? instance.current_state : 0;
	let canvas: HTMLCanvasElement;
	let fileInput: HTMLInputElement;
	let fonts: string[] = [];
	let imageRequest = 0;
	let imageError = false;
	let saveError = false;
	const previewLock = new CanvasLock();
	const bundledFonts = ["Liberation Sans", "Archivo Black", "Comic Neue", "Courier Prime", "Tinos", "Anton", "Liberation Serif", "Open Sans", "Fira Sans"];

	onMount(() => {
		void invoke<string[]>("get_fonts")
			.then((result) => (fonts = result))
			.catch(console.error);
		return () => {
			imageRequest++;
		};
	});

	$: current = instance.states[state];
	$: fallback = instance.action.states[state]?.image ?? instance.action.icon;
	$: if (canvas && current) drawPreview(canvas, current, fallback);

	async function drawPreview(target: HTMLCanvasElement, value: ActionState, source: string) {
		const release = await previewLock.lock();
		try {
			await renderImage(target, null, value, source, false, false, true, false, false, 0);
		} finally {
			release();
		}
	}

	function updateState(patch: Partial<ActionState>) {
		const index = state;
		const context = instance.context;
		const value = { ...instance.states[index], ...patch };
		const states = [...instance.states];
		states[index] = value;
		instance = { ...instance, states };
		onChange(instance);
		pendingSave = pendingSave.then(async () => {
			try {
				await invoke("set_state", { context, index, state: value });
				saveError = false;
			} catch (error) {
				console.error(error);
				saveError = true;
			}
		});
	}

	async function applyImage(source: string | File, alreadySized = false) {
		const request = ++imageRequest;
		const context = instance.context;
		const index = state;
		imageError = false;
		try {
			const data = typeof source === "string" ? source : await readImageFile(source);
			const image = alreadySized ? data : await resizeImage(data);
			if (request !== imageRequest || context !== instance.context || index !== state) return;
			if (!image) throw new Error("Image conversion failed");
			updateState({ image_override: image });
		} catch {
			if (request === imageRequest) imageError = true;
		}
	}

	function resetImage(legacy = false) {
		imageRequest++;
		imageError = false;
		if (current.image_override !== null) updateState({ image_override: null });
		// Profiles from before per-state overrides may still hold user images as their base image.
		else if (legacy && current.image !== fallback) updateState({ image: fallback });
	}

	function solidColour(colour: string) {
		const tile = document.createElement("canvas");
		tile.width = tile.height = 1;
		const context = tile.getContext("2d");
		if (!context) return;
		context.fillStyle = colour;
		context.fillRect(0, 0, 1, 1);
		void applyImage(tile.toDataURL("image/png"), true);
	}

	function changeAlignment(event: Event & { currentTarget: HTMLSelectElement }) {
		updateState({ alignment: event.currentTarget.value as ActionState["alignment"] });
	}

	function fontStyle(bold: boolean, italic: boolean) {
		updateState({ style: bold && italic ? "Bold Italic" : bold ? "Bold" : italic ? "Italic" : "Regular" });
	}
</script>

<div class="inline-editor">
	<header class="flex flex-wrap items-center justify-between gap-2">
		<span class="text-sm text-neutral-400">{$t("instance_editor.state")}</span>
		<select
			class="editor-control"
			bind:value={state}
			aria-label={$t("instance_editor.state")}
			on:change={() => {
				imageRequest++;
				imageError = false;
			}}
		>
			{#each instance.states as _, index}
				<option value={index}>{$t("instance_editor.state.n", { n: index + 1 })}</option>
			{/each}
		</select>
	</header>

	{#if current}
		<div class="editor-body">
			{#if imageError}<p class="editor-feedback text-red-300" role="alert">{$t("instance_editor.image.error")}</p>{/if}
			{#if saveError}<p class="editor-feedback text-red-300" role="alert">{$t("instance_editor.save_error")}</p>{/if}
			<section class="editor-section" aria-labelledby="appearance-title">
				<h3 id="appearance-title">{$t("instance_editor.appearance")}</h3>
				<div class="flex flex-wrap items-center gap-3">
					<button
						class="rounded-xl bg-black"
						aria-label={$t("instance_editor.image.hint")}
						title={$t("instance_editor.image.hint")}
						on:click={() => fileInput.click()}
						on:dragover|preventDefault
						on:drop|preventDefault|stopPropagation={(event) => {
							const file = event.dataTransfer?.files[0];
							if (file?.type.startsWith("image/")) void applyImage(file);
						}}
						on:contextmenu|preventDefault={() => resetImage(true)}
					>
						<canvas
							bind:this={canvas}
							class="size-28 rounded-xl border border-neutral-600"
							width={144}
							height={144}
							aria-label={$t("instance_editor.image.n", { n: state + 1 })}
						/>
					</button>
					<div class="flex flex-wrap gap-2">
						<button class="editor-control" on:click={() => fileInput.click()}>{$t("instance_editor.image.choose")}</button>
						<button class="editor-control" disabled={current.image_override == null} on:click={() => resetImage()}>{$t("instance_editor.image.reset")}</button>
					</div>
				</div>
				<input
					bind:this={fileInput}
					type="file"
					hidden
					accept="image/*"
					on:change={() => {
						const file = fileInput.files?.[0];
						fileInput.value = "";
						if (file) void applyImage(file);
					}}
				/>
				<div class="flex flex-wrap items-center gap-x-4 gap-y-2">
					<div class="flex items-center gap-2">
						<button
							class="editor-control"
							aria-label={$t("instance_editor.image.scale.decrease")}
							on:click={() => updateState({ image_scale: Math.max(10, (current.image_scale || 100) - 10) })}>−</button
						>
						<span class="text-sm tabular-nums">{current.image_scale || 100}%</span>
						<button
							class="editor-control"
							aria-label={$t("instance_editor.image.scale.increase")}
							on:click={() => updateState({ image_scale: Math.min(200, (current.image_scale || 100) + 10) })}>+</button
						>
					</div>
					<label class="flex items-center gap-2 text-sm">
						{$t("instance_editor.background")}
						<input type="color" value={current.background_colour} on:change={(event) => updateState({ background_colour: event.currentTarget.value })} />
					</label>
					<label class="flex items-center gap-2 text-sm">
						{$t("instance_editor.solid_colour")}
						<input type="color" value="#fffffe" on:change={(event) => solidColour(event.currentTarget.value)} />
					</label>
				</div>
			</section>

			<IconLibrary apply={applyImage} selectedImage={current.image_override} />

			<section class="editor-section editor-text" aria-labelledby="style-title">
				<h3 id="style-title">{$t("instance_editor.text_style")}</h3>
				<label class="grid gap-1 text-sm">
					{$t("instance_editor.text")}
					<textarea
						class="editor-control"
						rows="2"
						value={current.text_override ?? ""}
						placeholder={current.text}
						on:input={(event) => updateState({ text_override: event.currentTarget.value })}
					/>
				</label>
				<div class="editor-fields">
					<label
						>{$t("instance_editor.show")}<input
							type="checkbox"
							checked={current.show}
							on:change={(event) => updateState({ show: event.currentTarget.checked })}
						/></label
					>
					<label
						>{$t("instance_editor.colour")}<input
							type="color"
							value={current.colour}
							on:change={(event) => updateState({ colour: event.currentTarget.value })}
						/></label
					>
					<label
						>{$t("instance_editor.alignment")}<select class="editor-control" value={current.alignment} on:change={changeAlignment}>
							<option value="top">{$t("instance_editor.alignment.top")}</option>
							<option value="middle">{$t("instance_editor.alignment.middle")}</option>
							<option value="bottom">{$t("instance_editor.alignment.bottom")}</option>
						</select></label
					>
					<label
						>{$t("instance_editor.stroke")}<input
							type="color"
							value={current.stroke_colour}
							on:change={(event) => updateState({ stroke_colour: event.currentTarget.value })}
						/></label
					>
					<label
						>{$t("instance_editor.outline")}<input
							class="editor-control w-16"
							type="number"
							value={current.stroke_size}
							on:change={(event) => {
								if (Number.isFinite(event.currentTarget.valueAsNumber)) updateState({ stroke_size: event.currentTarget.valueAsNumber });
							}}
						/></label
					>
					<label
						>{$t("instance_editor.font")}<input
							class="editor-control min-w-0"
							list="editor-fonts"
							value={current.family}
							placeholder={$t("instance_editor.font.placeholder")}
							on:input={(event) => updateState({ family: event.currentTarget.value })}
						/></label
					>
					<datalist id="editor-fonts">
						{#each new Set([...bundledFonts, ...fonts]) as font}<option value={font}></option>{/each}
					</datalist>
					<label
						>{$t("instance_editor.font.bold")}<input
							type="checkbox"
							checked={current.style.includes("Bold")}
							on:change={(event) => fontStyle(event.currentTarget.checked, current.style.includes("Italic"))}
						/></label
					>
					<label
						>{$t("instance_editor.font.italic")}<input
							type="checkbox"
							checked={current.style.includes("Italic")}
							on:change={(event) => fontStyle(current.style.includes("Bold"), event.currentTarget.checked)}
						/></label
					>
					<label
						>{$t("instance_editor.font.underline")}<input
							type="checkbox"
							checked={current.underline}
							on:change={(event) => updateState({ underline: event.currentTarget.checked })}
						/></label
					>
					<label
						>{$t("instance_editor.font.size")}<input
							class="editor-control w-16"
							type="number"
							value={current.size}
							on:change={(event) => {
								if (Number.isFinite(event.currentTarget.valueAsNumber)) updateState({ size: event.currentTarget.valueAsNumber });
							}}
						/></label
					>
				</div>
			</section>
		</div>
	{/if}
</div>

<style>
	.inline-editor { padding-block: 0.75rem; }
	.editor-body { display: grid; gap: 0.75rem; margin-top: 0.75rem; }
	.editor-text,
	.editor-feedback {
		grid-column: 1 / -1;
	}
	.editor-fields {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.75rem 1rem;
		font-size: 0.875rem;
	}
	.editor-fields label {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.375rem;
		min-width: 0;
		max-width: 100%;
	}
	@media (max-width: 36rem) {
		.editor-body {
			grid-template-columns: minmax(0, 1fr);
		}
	}
</style>
