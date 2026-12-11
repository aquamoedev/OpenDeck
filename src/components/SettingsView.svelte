<script lang="ts">
	import ClockClockwise from "phosphor-svelte/lib/ClockClockwise";
	import ClockCounterClockwise from "phosphor-svelte/lib/ClockCounterClockwise";
	import Gear from "phosphor-svelte/lib/Gear";
	import Heart from "phosphor-svelte/lib/Heart";
	import Scroll from "phosphor-svelte/lib/Scroll";
	import Star from "phosphor-svelte/lib/Star";
	import Popup from "./Popup.svelte";
	import Tooltip from "./Tooltip.svelte";

	import { t } from "$lib/i18n";
	import { settings, settingsSaveFailed } from "$lib/settings";
	import { PRODUCT_NAME } from "$lib/singletons";

	import { invoke } from "@tauri-apps/api/core";
	import { listen } from "@tauri-apps/api/event";
	import { message } from "@tauri-apps/plugin-dialog";

	let showPopup: boolean;
	let buildInfo: string;
	(async () => (buildInfo = await invoke("get_build_info")))();

	listen("device_brightness", ({ payload }: { payload: { action: string; value: number } }) => {
		if (!$settings) return;
		let value = $settings.brightness;
		switch (payload.action) {
			case "increase":
				value += payload.value;
				break;
			case "decrease":
				value -= payload.value;
				break;
			default:
				value = payload.value;
				break;
		}
		$settings.brightness = Math.max(0, Math.min(100, value));
	});

	async function backupConfig() {
		await message($t("settings.backup_config.prompt"), { title: $t("settings.backup_config.title"), buttons: { ok: $t("dialog.ok") } });
		if (await invoke("backup_config_directory")) {
			await message($t("settings.backup_config.success.prompt"), { title: $t("settings.backup_config.success.title"), buttons: { ok: $t("dialog.ok") } });
		}
	}

	async function restoreConfig() {
		await message($t("settings.restore_config.prompt"), { title: $t("settings.restore_config.title"), buttons: { ok: $t("dialog.ok") } });
		await invoke("restore_config_directory");
	}
</script>

<button
	class="px-3 py-1 text-sm text-neutral-300 bg-neutral-700 hover:bg-neutral-600 transition-colors border border-neutral-600 rounded-lg"
	aria-haspopup="dialog"
	aria-expanded={!!showPopup}
	on:click={() => (showPopup = true)}
>
	{$t("settings.button")}
</button>

<svelte:window
	on:keydown={(event) => {
		if (event.key == "Escape") showPopup = false;
	}}
/>

<Popup show={showPopup} label={$t("settings.button")}>
	<svelte:fragment slot="header">
		<button class="mr-2 my-1 float-right text-xl text-neutral-300" on:click={() => (showPopup = false)} aria-label={$t("settings.close")}>✕</button>
		<h2 class="m-2 font-semibold text-xl text-neutral-300">{$t("settings.button")}</h2>
	</svelte:fragment>

	{#if $settingsSaveFailed}
		<p class="mb-2 text-sm text-red-300" role="alert">{$t("settings.save_error")}</p>
	{/if}
	{#if $settings}
		<fieldset class="settings-section">
			<legend>{$t("settings.section.general")}</legend>
			<div class="settings-row">
				<label for="settings-theme" class="text-neutral-400">{$t("settings.theme")}</label>
				<div class="select-wrapper">
					<select id="settings-theme" class="pr-10!" bind:value={$settings.theme}>
						<option value="system">{$t("settings.theme.system")}</option>
						<option value="light">{$t("settings.theme.light")}</option>
						<option value="dark">{$t("settings.theme.dark")}</option>
					</select>
				</div>
			</div>
			<div class="settings-row">
				<label for="settings-language" class="text-neutral-400">{$t("settings.language")}</label>
				<div class="select-wrapper">
					<select bind:value={$settings.language} class="w-auto pr-10!" id="settings-language">
						<option value="de">Deutsch</option>
						<option value="en">English</option>
						<option value="es">Español</option>
						<option value="fr">Français</option>
						<option value="pt_BR">Português (Brasil)</option>
						<option value="sv">Svenska</option>
						<option value="uk">Українська</option>
						<option value="zh_CN">简体中文</option>
						<option value="ja">日本語</option>
						<option value="ko">한국어</option>
					</select>
				</div>
				<Tooltip>
					{$t("settings.language.tooltip", { PRODUCT_NAME })}
				</Tooltip>
			</div>
		</fieldset>
		<fieldset class="settings-section">
			<legend>{$t("settings.section.device")}</legend>
			<div class="settings-row">
				<label for="settings-brightness" class="text-neutral-400">{$t("settings.brightness")}</label>
				<input type="range" min="0" max="100" bind:value={$settings.brightness} id="settings-brightness" />
			</div>

			<div class="settings-row">
				<label for="settings-sleep_timeout_minutes" class="text-neutral-400">{$t("settings.sleep_timeout_minutes")}</label>
				<input
					type="number"
					min="0"
					bind:value={$settings.sleep_timeout_minutes}
					class="w-12 px-1 text-neutral-300 border border-neutral-600 rounded-lg"
					id="settings-sleep_timeout_minutes"
				/>
				<span class="text-neutral-400">{$t("settings.sleep_timeout_minutes.minutes")}</span>
				<Tooltip>{$t("settings.sleep_timeout_minutes.tooltip")}</Tooltip>
			</div>

			<div class="settings-row">
				<label for="settings-sleep_when_computer_locked" class="text-neutral-400">{$t("settings.sleep_when_computer_locked")}</label>
				<input type="checkbox" bind:checked={$settings.sleep_when_computer_locked} id="settings-sleep_when_computer_locked" />
				<Tooltip>{$t("settings.sleep_when_computer_locked.tooltip")}</Tooltip>
			</div>

			<div class="settings-row">
				<label for="settings-rotation" class="text-neutral-400">{$t("settings.rotation")}</label>
				<input type="range" min="0" max="270" step="90" bind:value={$settings.rotation} id="settings-rotation" />
			</div>
		</fieldset>
		<fieldset class="settings-section">
			<legend>{$t("settings.section.startup")}</legend>
			<div class="settings-row">
				<label for="settings-background" class="text-neutral-400">{$t("settings.background")}</label>
				<input type="checkbox" bind:checked={$settings.background} id="settings-background" />
				<Tooltip>{$t("settings.background.tooltip", { PRODUCT_NAME })}</Tooltip>
			</div>

			<div class="settings-row">
				<label for="settings-autolaunch" class="text-neutral-400">{$t("settings.autolaunch")}</label>
				<input type="checkbox" bind:checked={$settings.autolaunch} id="settings-autolaunch" />
				<Tooltip>
					{$t("settings.autolaunch.tooltip.1", { PRODUCT_NAME })}
					{#if buildInfo?.split("</summary>")[0]?.includes("linux")}
						<br />
						{$t("settings.autolaunch.tooltip.2", { PRODUCT_NAME })}
					{/if}
				</Tooltip>
			</div>

			<div class="settings-row">
				<label for="settings-updatecheck" class="text-neutral-400">{$t("settings.updatecheck")}</label>
				<input type="checkbox" bind:checked={$settings.updatecheck} id="settings-updatecheck" />
			</div>

			<div class="settings-row">
				<label for="settings-statistics" class="text-neutral-400">{$t("settings.statistics")}</label>
				<input type="checkbox" bind:checked={$settings.statistics} id="settings-statistics" />
			</div>
		</fieldset>
		<fieldset class="settings-section">
			<legend>{$t("settings.section.advanced")}</legend>
			{#if !buildInfo?.split("</summary>")[0]?.includes("windows")}
				<div class="settings-row">
					<label for="settings-separatewine" class="text-neutral-400">{$t("settings.separatewine")}</label>
					<input type="checkbox" bind:checked={$settings.separatewine} id="settings-separatewine" />
					<Tooltip>
						{$t("settings.separatewine.tooltip", { PRODUCT_NAME })}
					</Tooltip>
				</div>
			{/if}

			<div class="settings-row">
				<label for="settings-developer" class="text-neutral-400">{$t("settings.developer")}</label>
				<input type="checkbox" bind:checked={$settings.developer} id="settings-developer" />
				<Tooltip>
					{$t("settings.developer.tooltip")}
				</Tooltip>
			</div>

			<div class="settings-row">
				<label for="settings-disableelgato" class="text-neutral-400">{$t("settings.disableelgato")}</label>
				<input type="checkbox" bind:checked={$settings.disableelgato} id="settings-disableelgato" />
				<Tooltip>{$t("settings.disableelgato.tooltip")}</Tooltip>
			</div>
		</fieldset>
	{/if}

	<fieldset class="settings-section">
		<legend>{$t("settings.section.configuration")}</legend>
		<div class="mb-2 flex flex-wrap gap-2">
			<button
				class="flex flex-row items-center px-2 py-1 text-sm text-neutral-300 bg-neutral-700 hover:bg-neutral-600 transition-colors border border-neutral-600 rounded-lg"
				on:click={() => backupConfig()}
			>
				<ClockCounterClockwise class="mr-1" />
				{$t("settings.backup_config.button")}
			</button>
			<button
				class="flex flex-row items-center px-2 py-1 text-sm text-neutral-300 bg-neutral-700 hover:bg-neutral-600 transition-colors border border-neutral-600 rounded-lg"
				on:click={() => restoreConfig()}
			>
				<ClockClockwise class="mr-1" />
				{$t("settings.restore_config.button")}
			</button>
			<button
				class="flex flex-row items-center px-2 py-1 text-sm text-neutral-300 bg-neutral-700 hover:bg-neutral-600 transition-colors border border-neutral-600 rounded-lg"
				on:click={() => invoke("open_config_directory")}
			>
				<Gear class="mr-1" />
				{$t("settings.open_config")}
			</button>
			<button
				class="flex flex-row items-center px-2 py-1 text-sm text-neutral-300 bg-neutral-700 hover:bg-neutral-600 transition-colors border border-neutral-600 rounded-lg"
				on:click={() => invoke("open_log_directory")}
			>
				<Scroll class="mr-1" />
				{$t("settings.open_logs")}
			</button>
		</div>

		<span class="text-xs text-neutral-400">
			{@html buildInfo}
		</span>
	</fieldset>

	<svelte:fragment slot="footer">
		<div class="flex flex-wrap items-center mt-3 text-sm text-neutral-300">
			<span class="mr-1">
				{$t("settings.footer.1")}
				<button on:click={() => invoke("open_url", { url: "https://github.com/nekename/OpenDeck" })} class="underline">{$t("settings.footer.2")}</button>
			</span>
			<Star weight="fill" fill="yellow" />
			<span class="mx-1">
				{$t("settings.footer.3")}
				<button on:click={() => invoke("open_url", { url: "https://github.com/sponsors/nekename" })} class="underline">{$t("settings.footer.4")}</button>
			</span>
			<Heart weight="fill" fill="fuchsia" />
			<span class="ml-1">{$t("settings.footer.5")}</span>
		</div>
	</svelte:fragment>
</Popup>

<style>
	.settings-section {
		min-width: 0;
		margin: 0 0.25rem 0.75rem;
		padding: 0.5rem 0.75rem;
		border: 1px solid var(--color-neutral-700);
		border-radius: 0.625rem;
		background: var(--color-neutral-900);
	}
	.settings-section legend {
		padding-inline: 0.375rem;
		color: var(--color-neutral-100);
		font-weight: 600;
	}
	.settings-row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.25rem 0.625rem;
		padding: 0.375rem 0;
	}
	.settings-row + .settings-row {
		border-top: 1px solid var(--color-neutral-800);
	}
	.settings-row label {
		color: var(--color-neutral-200);
	}
	.settings-row input[type="range"] {
		max-width: 100%;
	}
</style>
