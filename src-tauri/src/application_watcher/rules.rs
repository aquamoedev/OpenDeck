use std::collections::HashMap;

pub(super) type Rules = HashMap<String, HashMap<String, String>>;
pub(super) const DEFAULT: &str = "opendeck_default";

/// Prefer the executable name over legacy display-name rules, then the device's fallback.
pub(super) fn target<'a>(rules: &'a Rules, device: &str, executable: &str, display_name: &str) -> Option<&'a str> {
	for name in [executable, display_name] {
		if name.is_empty() || name == DEFAULT { continue; }
		if let Some(id) = rules.get(name).and_then(|devices| devices.get(device)) { return Some(id); }
		if cfg!(windows) {
			let found = rules.iter().filter(|(key, _)| key.eq_ignore_ascii_case(name)).filter_map(|(key, values)| values.get(device).map(|id| (key, id))).min_by_key(|(key, _)| *key);
			if let Some((_, id)) = found { return Some(id); }
		}
	}
	rules.get(DEFAULT)?.get(device).map(String::as_str)
}

#[cfg(test)]
mod tests {
	use super::*;
	#[test]
	fn executable_precedes_display_and_device_fallback() {
		let rules = Rules::from([
			("Code.exe".into(), HashMap::from([("deck".into(), "Work".into())])),
			("Visual Studio Code".into(), HashMap::from([("deck".into(), "Legacy".into())])),
			(DEFAULT.into(), HashMap::from([("deck".into(), "Home".into()), ("mini".into(), "Mini home".into())])),
		]);
		assert_eq!(target(&rules, "deck", "Code.exe", "Visual Studio Code"), Some("Work"));
		assert_eq!(target(&rules, "deck", "other", "Visual Studio Code"), Some("Legacy"));
		assert_eq!(target(&rules, "deck", "other", "Other"), Some("Home"));
		assert_eq!(target(&rules, "mini", "Code.exe", "Visual Studio Code"), Some("Mini home"));
		assert_eq!(target(&rules, "third", "Code.exe", "Visual Studio Code"), None);
		#[cfg(windows)]
		assert_eq!(target(&rules, "deck", "CODE.EXE", ""), Some("Work"));
	}
}
