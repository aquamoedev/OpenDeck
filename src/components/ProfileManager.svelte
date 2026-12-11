<script lang="ts">
	import type { DeviceInfo } from "$lib/DeviceInfo";
	import type { Profile } from "$lib/Profile";

	import Browsers from "phosphor-svelte/lib/Browsers";
	import Copy from "phosphor-svelte/lib/Copy";
	import FloppyDisk from "phosphor-svelte/lib/FloppyDisk";
	import Pencil from "phosphor-svelte/lib/Pencil";
	import Trash from "phosphor-svelte/lib/Trash";
	import Popup from "./Popup.svelte";

	import { t } from "$lib/i18n";
	import { onDestroy } from "svelte";
	import { inspectedInstance, inspectedParentAction } from "$lib/propertyInspector";

	import { invoke } from "@tauri-apps/api/core";
	import { listen } from "@tauri-apps/api/event";
	import { message } from "@tauri-apps/plugin-dialog";

	let folders: { [name: string]: string[] } = {};
	let value: string;
	async function getProfiles(device: DeviceInfo) {
		let profiles: string[] = await invoke("get_profiles", { device: device.id });
		folders = {};
		for (const id of profiles) {
			let folder = id.includes("/") ? id.split("/")[0] : "";
			if (folders[folder]) folders[folder].push(id);
			else folders[folder] = [id];
		}

	}

	export let device: DeviceInfo;
	getProfiles(device);

	export let profile: Profile;
	let switchSeq = 0;
	export async function setProfile(id: string) {
		if (!device || !id) return;
		const seq = ++switchSeq;
		await invoke("set_selected_profile", { device: device.id, id });
		const selected: Profile = await invoke("get_selected_profile", { device: device.id });
		if (seq != switchSeq) return;
		$inspectedParentAction = null;
		profile = selected;

		let folder = id.includes("/") ? id.split("/")[0] : "";
		if (folders[folder]) {
			if (!folders[folder].includes(id)) folders[folder].push(id);
		} else folders[folder] = [id];
		folders = folders;

		$inspectedInstance = null;
	}

	const stopRerender = listen("rerender_images", async () => {
		try {
			profile = await invoke("get_selected_profile", { device: device.id });
		} catch {}
	});

	async function deleteProfile(id: string) {
		await invoke("delete_profile", { device: device.id, profile: id });
		let folder = id.includes("/") ? id.split("/")[0] : "";
		folders[folder].splice(folders[folder].indexOf(id), 1);
		folders = folders;
	}

	let renamingProfile: string | null = null;
	let renameInput: HTMLInputElement;
	let newId: string = "";

	async function saveRenamedProfile(oldId: string) {
		if (!renameInput.checkValidity() || !newId) return;
		if (newId == oldId) {
			renamingProfile = null;
			return;
		}

		// Check if a profile with the new ID already exists
		const allProfiles = Object.values(folders).flat();
		if (allProfiles.includes(newId)) {
			message($t("profile_manager.rename.exists", { id: newId }), { title: $t("profile_manager.rename.failed"), buttons: { ok: $t("dialog.ok") } });
			return;
		}

		try {
			await invoke("rename_profile", { device: device.id, oldId, newId, retain: false });
		} catch (error: any) {
			message(error, { title: $t("profile_manager.rename.failed"), buttons: { ok: $t("dialog.ok") } });
			console.error(error);
		}

		// Update folders structure
		const oldFolder = oldId.includes("/") ? oldId.split("/")[0] : "";
		const newFolder = newId.includes("/") ? newId.split("/")[0] : "";

		// Remove from old folder
		if (folders[oldFolder]) {
			const index = folders[oldFolder].indexOf(oldId);
			if (index != -1) {
				folders[oldFolder].splice(index, 1);
				if (folders[oldFolder].length == 0 && oldFolder != "") delete folders[oldFolder];
			}
		}

		// Add to new folder
		if (folders[newFolder]) folders[newFolder].push(newId);
		else folders[newFolder] = [newId];

		folders = folders;
		renamingProfile = null;
	}
	$: if (renameInput) renameInput.focus();

	async function duplicateProfile(id: string) {
		let newId = id + $t("profile_manager.duplicate.suffix");

		// Check if a profile with the new ID already exists
		const allProfiles = Object.values(folders).flat();
		let counter = 1;
		while (allProfiles.includes(newId)) {
			counter++;
			newId = `${id}${$t("profile_manager.duplicate.suffix")} ${counter}`;
		}

		await invoke("rename_profile", { device: device.id, oldId: id, newId, retain: true });
		await getProfiles(device);
	}

	$: value = profile?.id;
	let lastProfile: string | undefined;
	$: if (value !== lastProfile) {
		lastProfile = value;
		$inspectedInstance = null;
		$inspectedParentAction = null;
	}
	function selectProfile(select: HTMLSelectElement) {
		if (select.value === "opendeck_edit_profiles") { showPopup = true; select.value = value; }
		else void setProfile(select.value).catch(console.error);
	}
	let showPopup = false;
	let nameInput: HTMLInputElement;
	let showApplicationManager = false;
	let applications: string[] = [];
	type ApplicationProfiles = Record<string, Record<string, string>>;
	let applicationProfiles: ApplicationProfiles = {};
	let application = "";
	let targetProfile = "";
	let busy = false;
	let loadFailed = false;
	let error = "";
	const fallback = "opendeck_default";
	async function openRules() {
		if (busy) return;
		showApplicationManager = true;
		busy = true;
		error = "";
		loadFailed = false;
		application = "";
		targetProfile = profile.id;
		try {
			[applications, applicationProfiles] = await Promise.all([invoke<string[]>("get_applications"), invoke<ApplicationProfiles>("get_application_profiles")]);
		} catch (cause) { loadFailed = true; error = String(cause); }
		finally { busy = false; }
	}
	async function saveRule(name: string, id: string | null) {
		if (busy || !name.trim()) return;
		busy = true;
		error = "";
		try {
			applicationProfiles = await invoke<ApplicationProfiles>("set_application_profile", { device: device.id, application: name.trim(), profile: id });
			application = "";
		} catch (cause) { error = String(cause); }
		finally { busy = false; }
	}
	const stopApps = listen("applications", ({ payload }: { payload: string[] }) => (applications = payload));
	onDestroy(() => { void stopApps.then(stop => stop()); void stopRerender.then(stop => stop()); });
	$: profiles = Object.values(folders).flat().sort();
	$: rules = Object.entries(applicationProfiles).filter(([key, devices]) => key !== fallback && devices[device.id]).sort(([a],[b]) => a.localeCompare(b));

	let measure: HTMLSpanElement;
	let selectWidth = 0;
	$: if (value && measure) {
		measure.textContent = value.includes("/") ? value.split("/")[1] : value;
		selectWidth = measure.offsetWidth + 18;
	}
</script>

<div class="select-profile-wrapper">
	<span bind:this={measure} class="invisible fixed whitespace-pre pointer-events-none" aria-hidden="true"></span>
	<select value={value} on:change={(event) => selectProfile(event.currentTarget)} style:width="{selectWidth}px" aria-label={$t("profile_manager.label")}>
		{#each Object.entries(folders).sort() as [id, profiles]}
			{#if id && profiles.length}
				<optgroup label={id}>
					{#each profiles.sort() as profile}
						<option value={profile}>{profile.split("/")[1]}</option>
					{/each}
				</optgroup>
			{:else}
				{#each profiles.sort() as profile}
					<option value={profile}>{profile}</option>
				{/each}
			{/if}
		{/each}
		<option value="opendeck_edit_profiles">{$t("profile_manager.edit")}</option>
	</select>
</div>
<button class="rule-entry" on:click={openRules} aria-haspopup="dialog"><Browsers size={16} />{$t("profile_manager.auto_switch")}</button>

<svelte:window
	on:keydown={(event) => {
		if (event.key == "Escape") {
			if (showApplicationManager) showApplicationManager = false;
			else if (renamingProfile) renamingProfile = null;
			else showPopup = false;
		}
	}}
/>

<Popup show={showPopup} label="{device.name} {$t('profile_manager.profiles')}">
	<button class="mr-1 float-right text-xl text-neutral-300" on:click={() => (showPopup = false)} aria-label={$t("settings.close")}>✕</button>
	<h2 class="text-xl font-semibold text-neutral-300">{device.name}</h2>

	<div class="flex flex-row mt-2 mb-1">
		<input
			bind:this={nameInput}
			pattern="[a-zA-Z0-9_ ]+(\/[a-zA-Z0-9_ ]+)?"
			class="grow p-2 text-neutral-300 invalid:text-red-400 bg-neutral-700 border-l border-y border-neutral-600 rounded-l-lg"
			placeholder={$t("profile_manager.create.placeholder")}
			aria-label={$t("profile_manager.create.label")}
		/>

		<button
			on:click={async () => {
				if (!nameInput.checkValidity() || !nameInput.value) return;
				await setProfile(nameInput.value);
				value = nameInput.value;
				nameInput.value = "";
				showPopup = false;
			}}
			class="px-4 text-neutral-300 bg-neutral-900 hover:bg-neutral-800 transition-colors border-r border-y border-neutral-600 rounded-r-lg"
		>
			{$t("profile_manager.create")}
		</button>

		<button
			class="ml-2 px-4 flex items-center text-neutral-300 bg-neutral-900 hover:bg-neutral-800 transition-colors border border-neutral-600 rounded-lg"
			on:click={openRules}
			aria-label={$t("profile_manager.application_profiles")}
		>
			<Browsers size={24} />
		</button>
	</div>

	<div class="divide-y divide-neutral-500!">
		{#each Object.entries(folders).sort() as [id, profiles]}
			{#if id && profiles.length}
				<h4 class="py-2 font-bold text-lg text-neutral-300">{id}</h4>
			{/if}
			{#each profiles.sort() as profile}
				<div class="flex flex-row items-center py-2 space-x-2" class:ml-6={id} class:pl-2={id}>
					<input
						type="radio"
						bind:group={value}
						value={profile}
						disabled={renamingProfile == profile}
						id={`profile-${encodeURIComponent(profile)}`}
						aria-label={id ? profile.split("/")[1] : profile}
					/>
					{#if profile == renamingProfile}
						<!-- prettier-ignore -->
						<input
							bind:this={renameInput}
							bind:value={newId}
							pattern="[a-zA-Z0-9_ ]+(\/[a-zA-Z0-9_ ]+)?"
							class="grow px-2 py-1 text-neutral-300 invalid:text-red-400 bg-neutral-700 rounded"
							placeholder='Profile name or "folder/name"'
							on:keydown={(e) => {
								if (e.key === "Enter") saveRenamedProfile(profile);
							}}
						/>
						<button on:click={() => saveRenamedProfile(profile)} title={$t("profile_manager.save")} aria-label={$t("profile_manager.save")}>
							<FloppyDisk size="20" class="text-green-500" />
						</button>
					{:else}
						<label class="grow text-neutral-400" for={`profile-${encodeURIComponent(profile)}`}>{id ? profile.split("/")[1] : profile}</label>
						<button on:click={() => duplicateProfile(profile)} title={$t("profile_manager.duplicate")} aria-label={$t("profile_manager.duplicate")}>
							<Copy size="20" class="text-neutral-400" />
						</button>
						{#if profile != value}
							<button on:click={() => (renamingProfile = newId = profile)} title={$t("profile_manager.rename")} aria-label={$t("profile_manager.rename")}>
								<Pencil size="20" class="text-neutral-400" />
							</button>
							<button on:click={() => deleteProfile(profile)} title={$t("profile_manager.delete")} aria-label={$t("profile_manager.delete")}>
								<Trash size="20" class="text-neutral-400" />
							</button>
						{/if}
					{/if}
				</div>
			{/each}
		{/each}
	</div>
</Popup>

<Popup show={showApplicationManager} label={$t("profile_manager.auto_switch")}>
	<svelte:fragment slot="header">
		<button class="float-right editor-control" on:click={() => (showApplicationManager = false)}>{$t("settings.close")}</button>
		<h2 class="text-xl font-semibold">{$t("profile_manager.auto_switch")}</h2>
		<p class="mb-4 text-sm text-neutral-400">{device.name}</p>
	</svelte:fragment>
	<div class="rules">
		<p>{$t("profile_manager.rule_hint")}</p>
		{#if error}<p role="alert" class="text-red-300">{error}</p>{/if}
		<fieldset disabled={busy || loadFailed}>
			<form on:submit|preventDefault={() => saveRule(application, targetProfile)}>
				<label>{$t("profile_manager.select_application")}<input class="editor-control" list="foreground-apps" bind:value={application} autocomplete="off" placeholder="Code.exe" required /></label>
				<datalist id="foreground-apps">{#each applications as name}<option value={name}></option>{/each}</datalist>
				<label>{$t("profile_manager.select_profile")}<select class="editor-control" bind:value={targetProfile}>{#each profiles as id}<option value={id}>{id}</option>{/each}</select></label>
				<button class="editor-control" disabled={!application.trim() || !targetProfile || application.trim() === fallback}>{$t("profile_manager.save")}</button>
			</form>
			{#each rules as [name, targets] (name)}
				<div class="rule-row"><strong>{name}</strong><select class="editor-control" aria-label={$t("profile_manager.application_profiles.aria", { name })} value={targets[device.id]} on:change={(event) => { const select = event.currentTarget; const next = select.value; select.value = targets[device.id]; void saveRule(name,next); }}>
					{#each profiles as id}<option value={id}>{id}</option>{/each}
				</select><button class="editor-control" on:click={() => saveRule(name,null)}>{$t("profile_manager.delete")}</button></div>
			{/each}
			<label class="fallback">{$t("profile_manager.unmatched")}<select class="editor-control" value={applicationProfiles[fallback]?.[device.id] ?? ""} on:change={(event) => { const select = event.currentTarget; const next = select.value; select.value = applicationProfiles[fallback]?.[device.id] ?? ""; void saveRule(fallback,next || null); }}>
				<option value="">{$t("profile_manager.keep_current")}</option>
				{#each profiles as id}<option value={id}>{id}</option>{/each}
			</select></label>
		</fieldset>
	</div>
</Popup>

<style>
	.rule-entry { display: inline-flex; gap: .35rem; align-items: center; white-space: nowrap; padding: .3rem .6rem; border-radius: .45rem; color: var(--accent); background: var(--color-sky-950); font-size: .82rem; }
	.rules { max-width: 46rem; margin: auto; padding: 1rem; }
	.rules p { margin-bottom: 1rem; }
	.rules form, .rule-row { display: flex; flex-wrap: wrap; align-items: end; gap: .65rem; padding: 1rem 0; border-bottom: 1px solid var(--hairline); }
	.rules label { display: grid; flex: 1; min-width: 9rem; gap: .4rem; }
	.rule-row { align-items: center; } .rule-row strong { flex: 1; overflow-wrap: anywhere; }
	.fallback { margin-top: 1.25rem; } .rules fieldset { min-width: 0; }
</style>
