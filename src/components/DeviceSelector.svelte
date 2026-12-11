<script lang="ts">
	import type { DeviceInfo } from "$lib/DeviceInfo";
	import type { Profile } from "$lib/Profile";

	import { t } from "$lib/i18n";
	import { profileManager } from "$lib/singletons";

	import { invoke } from "@tauri-apps/api/core";
	import { listen } from "@tauri-apps/api/event";
	import { getCurrentWindow, LogicalSize } from "@tauri-apps/api/window";

	export let devices: { [id: string]: DeviceInfo } = {};
	export let value: string;
	export let selectedProfiles: { [id: string]: Profile } = {};

	const revisions = new Map<string, number>();
	async function refreshProfile(device: string) {
		const revision = (revisions.get(device) ?? 0) + 1;
		revisions.set(device, revision);
		const profile = await invoke<Profile>("get_selected_profile", { device });
		if (devices[device] && revisions.get(device) === revision) selectedProfiles[device] = profile;
	}
	listen("foreground_profile_changed", ({ payload }: { payload: { device: string } }) => refreshProfile(payload.device).catch(console.error));
	let registered: string[] = [];
	$: {
		if (!value || !devices[value]) value = Object.keys(devices).sort()[0];
		for (const [id, device] of Object.entries(devices)) {
			if (!registered.includes(id)) {
				void invoke("initialize_device_profile", { device: device.id }).then(() => refreshProfile(id)).catch(console.error);
				registered.push(id);
			}
		}
	}

	export function reloadProfiles() {
		registered = [];
	}

	listen("switch_profile", async ({ payload }: { payload: { device: string; profile: string } }) => {
		if (payload.device == value) {
			$profileManager?.setProfile(payload.profile);
		} else {
			await invoke("set_selected_profile", { device: payload.device, id: payload.profile });
			selectedProfiles[payload.device] = await invoke("get_selected_profile", { device: payload.device });
		}
	});

	(async () => (devices = await invoke("get_devices")))();
	listen("devices", ({ payload }: { payload: { [id: string]: DeviceInfo } }) => (devices = payload));

	let buildInfo: string;
	(async () => (buildInfo = await invoke("get_build_info")))();
	const window = getCurrentWindow();

	let initiallySized = false;
	function sizeForFirstDevice(device: DeviceInfo | undefined, info: string | undefined) {
		if (initiallySized || !device || !info) return;
		initiallySized = true;
		const columns = Math.min(Math.max(device.columns, device.encoders, device.touchpoints), 8);
		const rows = Math.min(device.rows + Math.min(device.encoders, 1) + Math.min(device.touchpoints, 1), 4);
		const width = Math.min(Math.max(800, columns * 132 + 416), screen.availWidth);
		const height = Math.min(Math.max(600, rows * 132 + 384) + (info.split("</summary>")[0]?.includes("darwin") ? 28 : 0), screen.availHeight);
		void window.setSize(new LogicalSize(width, height)).catch(console.error);
	}
	$: sizeForFirstDevice(devices[value], buildInfo);

	let measure: HTMLSpanElement;
	let selectWidth = 0;
	$: if (value && measure && devices[value]) {
		measure.textContent = devices[value].name;
		selectWidth = measure.offsetWidth + 20;
	}
</script>

{#if Object.keys(devices).length > 0}
	<div class="select-device-wrapper">
		<span bind:this={measure} class="invisible fixed whitespace-pre pointer-events-none text-xl font-semibold" aria-hidden="true"></span>
		<select bind:value style:width="{selectWidth}px" aria-label={$t("device_selector.device")}>
			<option value="" disabled selected>{$t("device_selector.choose_device")}</option>

			{#each Object.entries(devices).sort() as [id, device]}
				<option value={id}>{device.name}</option>
			{/each}
		</select>
	</div>
{/if}
