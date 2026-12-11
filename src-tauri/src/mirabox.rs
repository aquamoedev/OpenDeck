//! Mirabox Space icon packs. Only public, free Stream Dock artwork is imported.
use std::{
	collections::{HashMap, HashSet, VecDeque},
	fs::{self, File},
	io::{Read, Write},
	path::Path,
	sync::Mutex,
	time::Duration,
};

use base64::{Engine, engine::general_purpose::STANDARD};
use reqwest::{Client, Url};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::{AppHandle, Emitter};
use tempfile::NamedTempFile;
use zip::ZipArchive;

const MIB: u64 = 1024 * 1024;
const MAX_PACKAGE: u64 = 256 * MIB;
const MAX_IMAGE: u64 = 8 * MIB;
const INVALID: &str = "mirabox.invalid";
const NETWORK: &str = "mirabox.network";
const STORAGE: &str = "mirabox.storage";
const RESTRICTED: &str = "mirabox.restricted";
const LIMIT: &str = "mirabox.limit";
static REQUESTS: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());
static INSTALL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

type Result<T> = std::result::Result<T, &'static str>;
fn valid_id(id: &str) -> bool {
	!id.is_empty() && id.len() <= 20 && id.bytes().all(|c| c.is_ascii_digit())
}

fn product_id(raw: &str) -> Option<String> {
	if raw.len() > 16384 {
		return None;
	}
	let url = Url::parse(raw).ok()?;
	if url.scheme() != "streamdock" || url.host().is_some() || !matches!(url.path(), "" | "/") || url.fragment().is_some() {
		return None;
	}
	let mut id = None;
	let mut event = None;
	for (key, value) in url.query_pairs() {
		match key.as_ref() {
			"productID" if id.is_none() && valid_id(&value) => id = Some(value.into_owned()),
			"event" if event.is_none() => event = Some(value.into_owned()),
			"event" | "productID" => return None,
			_ => (), // Drop the website token. Never persist, forward or log the raw URI.
		}
	}
	matches!(event.as_deref(), Some("getStreamDockIcon" | "downloadStreamDockIcon")).then_some(id).flatten()
}

pub fn receive(app: &AppHandle, raw: &str) -> bool {
	if !raw.get(..13).is_some_and(|p| p.eq_ignore_ascii_case("streamdock://")) {
		return false;
	}
	let _ = crate::show_window(app);
	let request = product_id(raw).unwrap_or_default();
	let mut queue = REQUESTS.lock().unwrap();
	if queue.len() < 12 && !queue.contains(&request) {
		queue.push_back(request);
	}
	drop(queue);
	let _ = app.emit_to("main", "mirabox-request", ());
	true
}

#[tauri::command]
pub fn next_mirabox_request() -> Option<String> {
	REQUESTS.lock().unwrap().pop_front()
}

fn client() -> Result<Client> {
	Client::builder()
		.connect_timeout(Duration::from_secs(12))
		.timeout(Duration::from_secs(240))
		.redirect(reqwest::redirect::Policy::none())
		.build()
		.map_err(|_| NETWORK)
}

#[derive(Serialize)]
pub struct Product {
	id: String,
	name: String,
	version: String,
	size: u64,
	#[serde(skip)]
	download: Url,
}

fn asset_url(value: &str) -> Result<Url> {
	let url = Url::parse(value).map_err(|_| INVALID)?;
	if url.scheme() != "https"
		|| !url.username().is_empty()
		|| url.password().is_some()
		|| url.port().is_some()
		|| !matches!(url.host_str(), Some("cdn.mirabox.net" | "cdn1.key123.vip" | "mirabox.oss-cn-shenzhen.aliyuncs.com"))
		|| !url.path().to_ascii_lowercase().ends_with(".sdicon")
	{
		return Err(INVALID);
	}
	Ok(url)
}

async fn product(id: &str) -> Result<Product> {
	if !valid_id(id) {
		return Err(INVALID);
	}
	let url = format!("https://space.mirabox.net/interface/user/productInfo/get/{id}");
	let mut response = client()?.get(url).send().await.map_err(|_| NETWORK)?;
	if !response.status().is_success() {
		return Err(NETWORK);
	}
	let mut bytes = vec![];
	while let Some(chunk) = response.chunk().await.map_err(|_| NETWORK)? {
		if bytes.len() + chunk.len() > MIB as usize {
			return Err(LIMIT);
		}
		bytes.extend_from_slice(&chunk);
	}
	let json: Value = serde_json::from_slice(&bytes).map_err(|_| INVALID)?;
	if json["code"] != 200 {
		return Err(RESTRICTED);
	}
	let data = &json["data"];
	if data["id"].as_str() != Some(id) || !(data["productType"] == 2 || data["productType"] == "2") {
		return Err(INVALID);
	}
	if data["price"].as_f64() != Some(0.0)
		|| data["priceRmb"].as_f64().unwrap_or_default() > 0.0
		|| !(data["pointsPrice"].is_null() || data["pointsPrice"].as_f64() == Some(0.0))
		|| !(data["freeMembership"] == "0" || data["freeMembership"] == 0 || data["freeMembership"].is_null())
		|| !(data["state"] == "1" || data["state"] == 1)
	{
		return Err(RESTRICTED);
	}
	let download = asset_url(data["download"].as_str().filter(|s| !s.is_empty()).ok_or(RESTRICTED)?)?;
	let size = data["size"].as_f64().unwrap_or_default() as u64;
	if size > MAX_PACKAGE {
		return Err(LIMIT);
	}
	Ok(Product {
		id: id.into(),
		name: data["name"].as_str().unwrap_or(id).chars().take(180).collect(),
		version: data["version"].as_str().unwrap_or("").chars().take(64).collect(),
		size,
		download,
	})
}

#[tauri::command]
pub async fn mirabox_product(id: String) -> Result<Product> {
	product(&id).await
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Pack {
	id: String,
	name: String,
	version: String,
	count: usize,
}
#[derive(Serialize, Deserialize)]
struct Icon {
	name: String,
	mime: String,
}
#[derive(Serialize, Deserialize)]
struct Catalog {
	pack: Pack,
	icons: Vec<Icon>,
}
#[derive(Deserialize)]
struct Label {
	path: String,
	#[serde(default)]
	name: String,
}

fn mime(name: &str) -> Option<&'static str> {
	Some(match name.rsplit_once('.')?.1.to_ascii_lowercase().as_str() {
		"png" => "image/png",
		"jpg" | "jpeg" => "image/jpeg",
		"gif" => "image/gif",
		"webp" => "image/webp",
		"svg" => "image/svg+xml",
		_ => return None,
	})
}
fn read_json(zip: &mut ZipArchive<File>, path: &str) -> Result<Vec<u8>> {
	let mut bytes = Vec::new();
	zip.by_name(path).map_err(|_| INVALID)?.take(4 * MIB + 1).read_to_end(&mut bytes).map_err(|_| INVALID)?;
	if bytes.len() as u64 > 4 * MIB {
		return Err(LIMIT);
	}
	Ok(bytes)
}
fn safe_relative(path: &str) -> bool {
	!path.contains(['\\', ':', '\0']) && path.split('/').all(|c| !matches!(c, "" | "." | ".."))
}

// Archive paths are lookup keys only. Output names are generated numeric IDs.
fn unpack(file: File, out: &Path, product: &Product) -> Result<Pack> {
	let mut zip = ZipArchive::new(file).map_err(|_| INVALID)?;
	if zip.len() > 16000 {
		return Err(LIMIT);
	}
	let roots: Vec<String> = zip
		.file_names()
		.filter_map(|path| path.strip_suffix("/manifest.json"))
		.filter(|p| safe_relative(p) && !p.contains('/') && p.to_ascii_lowercase().ends_with(".sdiconpack"))
		.map(str::to_owned)
		.collect();
	let [root] = roots.as_slice() else {
		return Err(INVALID);
	};
	let manifest: Value = serde_json::from_slice(&read_json(&mut zip, &format!("{root}/manifest.json"))?).map_err(|_| INVALID)?;
	let assets = manifest["Images"].as_str().unwrap_or("icons");
	if !safe_relative(assets) {
		return Err(INVALID);
	}
	let prefix = format!("{root}/{assets}/");
	let labels: Vec<Label> = serde_json::from_slice(&read_json(&mut zip, &format!("{root}/icons.json"))?).map_err(|_| INVALID)?;
	let mut ordered = Vec::new();
	let mut seen = HashSet::new();
	let files: HashMap<String, usize> = (0..zip.len())
		.filter_map(|i| {
			let f = zip.by_index_raw(i).ok()?;
			let name = f.name().strip_prefix(&prefix)?;
			(safe_relative(name) && mime(name).is_some() && !f.is_symlink()).then(|| (name.to_owned(), i))
		})
		.collect();
	for label in labels {
		if files.contains_key(&label.path) && seen.insert(label.path.clone()) {
			ordered.push((label.path, label.name));
		}
	}
	// Some published packs contain usable artwork missing from their older index.
	let mut extras: Vec<_> = files.keys().filter(|p| !seen.contains(*p)).cloned().collect();
	extras.sort();
	ordered.extend(extras.into_iter().map(|p| (p, String::new())));
	if ordered.is_empty() {
		return Err(INVALID);
	}
	if ordered.len() > 8000 {
		return Err(LIMIT);
	}
	let mut total = 0;
	let mut icons = Vec::new();
	for (path, name) in ordered {
		let mut image = zip.by_index(files[&path]).map_err(|_| INVALID)?;
		if image.size() == 0 || image.size() > MAX_IMAGE || total + image.size() > 512 * MIB {
			return Err(LIMIT);
		}
		let mut output = File::create(out.join(icons.len().to_string())).map_err(|_| STORAGE)?;
		let size = std::io::copy(&mut (&mut image).take(MAX_IMAGE + 1), &mut output).map_err(|_| INVALID)?;
		if size != image.size() {
			return Err(INVALID);
		}
		total += size;
		icons.push(Icon {
			name: if name.trim().is_empty() { &path } else { &name }.chars().take(200).collect(),
			mime: mime(&path).unwrap().into(),
		});
	}
	let pack = Pack {
		id: product.id.clone(),
		name: manifest["Name"].as_str().filter(|s| !s.trim().is_empty()).unwrap_or(&product.name).chars().take(180).collect(),
		version: product.version.clone(),
		count: icons.len(),
	};
	let output = File::create(out.join("catalog.json")).map_err(|_| STORAGE)?;
	serde_json::to_writer(output, &Catalog { pack: pack.clone(), icons }).map_err(|_| STORAGE)?;
	Ok(pack)
}
fn library() -> std::path::PathBuf {
	crate::shared::config_dir().join("mirabox-icons")
}
fn catalog(dir: &Path) -> Result<Catalog> {
	let file = File::open(dir.join("catalog.json")).map_err(|_| STORAGE)?;
	serde_json::from_reader(file.take(8 * MIB)).map_err(|_| STORAGE)
}

#[tauri::command]
pub async fn install_mirabox_pack(id: String) -> Result<Pack> {
	install_at(library(), id).await
}

async fn install_at(library: std::path::PathBuf, id: String) -> Result<Pack> {
	if !valid_id(&id) {
		return Err(INVALID);
	}
	let _lock = INSTALL.lock().await;
	let dst = library.join(&id);
	if dst.exists() {
		return Ok(catalog(&dst)?.pack);
	}
	let product = product(&id).await?;
	fs::create_dir_all(&library).map_err(|_| STORAGE)?;
	let mut response = client()?.get(product.download.clone()).send().await.map_err(|_| NETWORK)?;
	if !response.status().is_success() {
		return Err(NETWORK);
	}
	if response.content_length().unwrap_or(0) > MAX_PACKAGE {
		return Err(LIMIT);
	}
	let mut tmp = NamedTempFile::new_in(&library).map_err(|_| STORAGE)?;
	let mut bytes = 0;
	while let Some(chunk) = response.chunk().await.map_err(|_| NETWORK)? {
		bytes += chunk.len() as u64;
		if bytes > MAX_PACKAGE {
			return Err(LIMIT);
		}
		tmp.write_all(&chunk).map_err(|_| STORAGE)?;
	}
	if bytes == 0 {
		return Err(INVALID);
	}
	tokio::task::spawn_blocking(move || {
		let stage = tempfile::tempdir_in(&library).map_err(|_| STORAGE)?;
		let pack = unpack(tmp.reopen().map_err(|_| STORAGE)?, stage.path(), &product)?;
		fs::rename(stage.path(), dst).map_err(|_| STORAGE)?;
		Ok(pack)
	})
	.await
	.map_err(|_| STORAGE)?
}

#[tauri::command]
pub async fn list_mirabox_packs() -> Result<Vec<Pack>> {
	let lib = library();
	if !lib.exists() {
		return Ok(vec![]);
	}
	let mut list = Vec::new();
	for entry in fs::read_dir(lib).map_err(|_| STORAGE)?.flatten() {
		if valid_id(&entry.file_name().to_string_lossy())
			&& let Ok(c) = catalog(&entry.path())
		{
			list.push(c.pack);
		}
	}
	list.sort_by(|a, b| a.name.cmp(&b.name));
	Ok(list)
}
#[derive(Serialize)]
pub struct Preview {
	name: String,
	source: String,
}
#[tauri::command]
pub async fn mirabox_icons(id: String, offset: usize) -> Result<Vec<Preview>> {
	read_page(&library(), &id, offset)
}

fn read_page(root: &Path, id: &str, offset: usize) -> Result<Vec<Preview>> {
	Ok(search_page(root, id, "", offset)?.icons)
}

#[derive(Serialize)]
pub struct SearchPage {
	icons: Vec<Preview>,
	total: usize,
}

#[tauri::command]
pub async fn search_mirabox_icons(id: String, query: String, offset: usize) -> Result<SearchPage> {
	tokio::task::spawn_blocking(move || search_page(&library(), &id, &query, offset)).await.map_err(|_| STORAGE)?
}

fn search_page(root: &Path, id: &str, query: &str, offset: usize) -> Result<SearchPage> {
	if !valid_id(id) {
		return Err(INVALID);
	}
	let dir = root.join(id);
	let c = catalog(&dir)?;
	let mut page = Vec::new();
	let mut total = 0;
	let needle = query.trim().to_lowercase();
	let matches: Vec<_> = c.icons.iter().enumerate().filter(|(_, icon)| needle.is_empty() || icon.name.to_lowercase().contains(&needle)).collect();
	let count = matches.len();
	for (i, icon) in matches.into_iter().skip(offset).take(16) {
		let file = File::open(dir.join(i.to_string())).map_err(|_| STORAGE)?;
		let size = file.metadata().map_err(|_| STORAGE)?.len();
		if size > MAX_IMAGE {
			return Err(LIMIT);
		}
		if total + size > MAX_IMAGE && !page.is_empty() {
			break;
		}
		total += size;
		let mut bytes = Vec::new();
		file.take(MAX_IMAGE + 1).read_to_end(&mut bytes).map_err(|_| STORAGE)?;
		if bytes.len() as u64 != size {
			return Err(STORAGE);
		}
		page.push(Preview {
			name: icon.name.clone(),
			source: format!("data:{};base64,{}", icon.mime, STANDARD.encode(bytes)),
		});
	}
	Ok(SearchPage { icons: page, total: count })
}

#[cfg(test)]
mod tests {
	use super::*;
	const SAMPLE: &str = "1794243538353270802";
	#[test]
	fn supported_links_only_yield_product_ids() {
		for event in ["getStreamDockIcon", "downloadStreamDockIcon"] {
			assert_eq!(product_id(&format!("StreamDock://?event={event}&token=example&productID={SAMPLE}")).as_deref(), Some(SAMPLE));
		}
		for raw in [
			"streamdock://?event=getStreamDockPlugin&productID=123",
			"streamdock://?event=getStreamDockIcon&productID=../dir",
			"streamdock://?event=getStreamDockIcon&productID=123&productID=456",
			"streamdeck://?event=getStreamDockIcon&productID=123",
		] {
			assert!(product_id(raw).is_none());
		}
		assert!(asset_url("https://example.org/test.SDICON").is_err());
	}
	#[test]
	fn search_filters_the_entire_existing_catalog_before_paging() {
		let root = tempfile::tempdir().unwrap();
		let dir = root.path().join(SAMPLE);
		fs::create_dir(&dir).unwrap();
		let icons = (0..55)
			.map(|i| Icon {
				name: if i % 2 == 0 { format!("Discord 静音 {i}") } else { format!("Other {i}") },
				mime: "image/png".into(),
			})
			.collect();
		let pack = Pack {
			id: SAMPLE.into(),
			version: "1".into(),
			name: "Demo".into(),
			count: 55,
		};
		serde_json::to_writer(File::create(dir.join("catalog.json")).unwrap(), &Catalog { pack, icons }).unwrap();
		// Only matched tiles on the requested page have image files.
		for i in (32..55).step_by(2) {
			fs::write(dir.join(i.to_string()), [i as u8]).unwrap();
		}
		let page = search_page(root.path(), SAMPLE, "  dIsCoRd 静音  ", 16).unwrap();
		assert_eq!(page.total, 28);
		assert_eq!(page.icons.len(), 12);
		assert_eq!(page.icons[0].name, "Discord 静音 32");
		assert!(page.icons[0].source.ends_with(&STANDARD.encode([32])));
		assert_eq!(search_page(root.path(), SAMPLE, "不存在", 0).unwrap().total, 0);
		assert_eq!(search_page(root.path(), SAMPLE, "", 55).unwrap().total, 55);
	}

	#[tokio::test]
	#[ignore = "downloads a public 124 MiB sample from Mirabox Space"]
	async fn live_sample_installs_and_survives_reopen() {
		let root = tempfile::tempdir().unwrap();
		let id = product_id(&format!("StreamDock://?productID={SAMPLE}&event=downloadStreamDockIcon")).unwrap();
		let pack = install_at(root.path().to_owned(), id.clone()).await.unwrap();
		assert!(pack.count > 1600);
		assert!(pack.name.contains("Piotezaza"));
		let discord = search_page(root.path(), &id, "  DiScOrD  ", 0).unwrap();
		assert!(discord.total > 0);
		assert!(discord.icons.iter().all(|icon| icon.name.to_lowercase().contains("discord")));
		println!("Search for Discord matched {} icons in the installed pack", discord.total);
		let page = read_page(root.path(), &id, 0).unwrap();
		assert_eq!(page.len(), 16);
		assert!(page[0].source.starts_with("data:image/png;base64,iVBOR"));
		assert_eq!(read_page(root.path(), &id, pack.count - 1).unwrap().len(), 1);
		assert_eq!(install_at(root.path().to_owned(), id).await.unwrap().count, pack.count);
		println!(
			"Installed {} v{}, {} images; verified first and last pages and repeat installation",
			pack.name, pack.version, pack.count
		);
	}
}
