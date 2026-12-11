mod rules;

use crate::store::{NotProfile, Store};

use std::collections::HashMap;
use std::sync::LazyLock;

use active_win_pos_rs::get_active_window;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, RefreshKind, System};
use tauri::Emitter;
use tokio::sync::RwLock;

pub type ApplicationProfiles = rules::Rules;
impl NotProfile for ApplicationProfiles {}

pub static APPLICATIONS: RwLock<Vec<String>> = RwLock::const_new(Vec::new());
pub static APPLICATION_PROFILES: LazyLock<RwLock<Store<ApplicationProfiles>>> = LazyLock::new(|| RwLock::new(Store::new("applications", &crate::shared::config_dir(), HashMap::new()).unwrap()));

pub static APPLICATION_PROCESSES: LazyLock<RwLock<HashMap<String, Vec<u32>>>> = LazyLock::new(|| RwLock::new(HashMap::new()));
pub static APPLICATION_PLUGINS: LazyLock<RwLock<HashMap<String, Vec<String>>>> = LazyLock::new(|| RwLock::new(HashMap::new()));

#[derive(Clone, serde::Serialize)]
pub struct SwitchProfileEvent {
	device: String,
	profile: String,
}

pub fn init_application_watcher() {
	tokio::spawn(async move {
		let app = crate::APP_HANDLE.get().unwrap();
		let mut previous = (String::new(), String::new());
		let mut applied = HashMap::<String, String>::new();
		let mut timer = tokio::time::interval(std::time::Duration::from_millis(500));
		timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
		loop {
			timer.tick().await;
			let Ok(window) = get_active_window() else { continue };
			if window.process_id == u64::from(std::process::id()) {
				applied.clear();
				continue;
			}
			let executable = window.process_path.file_name().and_then(|p| p.to_str()).unwrap_or_default().to_owned();
			let display_name = window.app_name.trim().to_owned();
			if executable.is_empty() && display_name.is_empty() { continue; }
			let foreground = (executable, display_name);
			if foreground != previous {
				previous = foreground;
				applied.clear();
				let name = if previous.0.is_empty() { &previous.1 } else { &previous.0 };
				let mut applications = APPLICATIONS.write().await;
				if !applications.contains(name) {
					applications.push(name.clone());
					let _ = app.emit_to("main", "applications", applications.clone());
				}
			}
			let devices: Vec<String> = crate::shared::DEVICES.iter().map(|entry| entry.key().clone()).collect();
			applied.retain(|device, _| devices.contains(device));
			for device in devices {
				let target = {
					let rules = APPLICATION_PROFILES.read().await;
					rules::target(&rules.value, &device, &previous.0, &previous.1).map(str::to_owned)
				};
				let Some(profile) = target else { applied.remove(&device); continue };
				if applied.get(&device) == Some(&profile) { continue; }
				// Manual selection may create profiles. Automatic selection may only use existing ones.
				if !crate::store::profiles::get_device_profiles(&device).is_ok_and(|ids| ids.contains(&profile)) { continue; }
				let selected = crate::store::profiles::DEVICE_STORES.write().await.get_selected_profile(&device).ok();
				if selected.as_ref() != Some(&profile) {
					if let Err(error) = crate::events::frontend::profiles::set_selected_profile(device.clone(), profile.clone()).await {
						log::warn!("Foreground profile switch failed: {error}");
						continue;
					}
					let _ = app.emit_to("main", "foreground_profile_changed", SwitchProfileEvent { device: device.clone(), profile: profile.clone() });
				}
				applied.insert(device, profile);
			}
		}
	});

	tokio::spawn(async move {
		let mut system = System::new_with_specifics(RefreshKind::nothing().with_processes(ProcessRefreshKind::nothing().without_tasks()));

		loop {
			if !APPLICATION_PLUGINS.read().await.is_empty() {
				system.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing().without_tasks());

				for (application, processes) in APPLICATION_PROCESSES.write().await.iter_mut() {
					let mut alive_processes = Vec::with_capacity(processes.len());
					for pid in processes.iter() {
						if system.process(Pid::from_u32(*pid)).is_some() {
							alive_processes.push(*pid);
						} else {
							for plugin in APPLICATION_PLUGINS.read().await.get(application).into_iter().flatten() {
								let _ = crate::events::outbound::applications::application_did_terminate(plugin, application.clone()).await;
							}
						}
					}
					*processes = alive_processes;
				}
			}

			let application_plugins = APPLICATION_PLUGINS.read().await;
			for (application, plugins) in application_plugins.iter() {
				for process in system.processes_by_exact_name(application.as_ref()) {
					let pid = process.pid().as_u32();
					let mut application_processes = APPLICATION_PROCESSES.write().await;
					let pids = application_processes.entry(application.clone()).or_default();
					if !pids.contains(&pid) {
						pids.push(pid);
						for plugin in plugins {
							let _ = crate::events::outbound::applications::application_did_launch(plugin, application.clone()).await;
						}
					}
				}
			}
			drop(application_plugins);

			tokio::time::sleep(std::time::Duration::from_millis(500)).await;
		}
	});
}

pub async fn start_monitoring(plugin: &str, applications: &Vec<String>) {
	let mut application_plugins = APPLICATION_PLUGINS.write().await;

	for application in applications {
		application_plugins.entry(application.to_owned()).or_default().push(plugin.to_owned());

		let application_processes = APPLICATION_PROCESSES.read().await;
		if let Some(pids) = application_processes.get(application) {
			for _ in pids {
				let _ = crate::events::outbound::applications::application_did_launch(plugin, application.to_owned()).await;
			}
		}
	}
}

pub async fn stop_monitoring(plugin: &str) {
	let mut application_plugins = APPLICATION_PLUGINS.write().await;
	for plugins in application_plugins.values_mut() {
		plugins.retain(|p| p != plugin);
	}
	application_plugins.retain(|_, p| !p.is_empty());
}
