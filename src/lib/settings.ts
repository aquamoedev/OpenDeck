export type Settings = {
	version: string;
	language: string;
	theme: "system" | "light" | "dark";
	brightness: number;
	sleep_timeout_minutes: number;
	sleep_when_computer_locked: boolean;
	rotation: number;
	background: boolean;
	autolaunch: boolean;
	updatecheck: boolean;
	statistics: boolean;
	separatewine: boolean;
	developer: boolean;
	disableelgato: boolean;
};

import { invoke } from "@tauri-apps/api/core";
import { type Writable, writable } from "svelte/store";
import { locale } from "./i18n.ts";

export const settings: Writable<Settings | null> = writable(null);
export const localisations: Writable<{ [plugin: string]: any } | null> = writable(null);
export const settingsSaveFailed = writable(false);
let pendingSave = Promise.resolve();
let language: string | undefined;

settings.subscribe((value) => {
	if (!value) return;
	const snapshot = { ...value };
	document.documentElement.dataset.theme = snapshot.theme ?? "system";
	if (language !== snapshot.language) {
		language = snapshot.language;
		locale.set(language);
		document.documentElement.lang = language.replaceAll("_", "-");
		localisations.set(null);
		void invoke<{ [plugin: string]: any }>("get_localisations", { locale: language })
			.then((result) => {
				if (language === snapshot.language) localisations.set(result);
			})
			.catch(console.error);
	}
	pendingSave = pendingSave.then(async () => {
		try {
			await invoke("set_settings", { settings: snapshot });
			settingsSaveFailed.set(false);
		} catch (error) {
			console.error(error);
			settingsSaveFailed.set(true);
		}
	});
});

void invoke<Settings>("get_settings").then(settings.set).catch(console.error);
