import { resizeImage } from "./rendererHelper.ts";

export type PackIcon = { name: string; source: string };
export type IconPack = { name: string; icons: PackIcon[] };

const STORE = "packs";
export const MAX_ICONS = 100;
export const MAX_PACK_MIB = 20;
export const MAX_ICON_PIXELS = 2048;
export const BUILTIN_ICONS: PackIcon[] = [
	{ name: "icon_pack.cube", source: "/cube.png" },
	{ name: "icon_pack.ok", source: "/ok.png" },
	{ name: "icon_pack.alert", source: "/alert.png" },
	{ name: "icon_pack.multi", source: "/multi-action.png" },
	{ name: "icon_pack.toggle", source: "/toggle-action.png" },
];

let builtInPreviews: Promise<PackIcon[]> | undefined;

export function loadBuiltinPreviews(): Promise<PackIcon[]> {
	return (builtInPreviews ??= Promise.all(
		BUILTIN_ICONS.map(async (icon) => {
			const source = await resizeImage(icon.source).catch(() => undefined);
			return source ? { ...icon, source } : icon;
		}),
	));
}

export class IconPackError extends Error {
	constructor(
		readonly key: string,
		readonly vars: Record<string, string> = {},
	) {
		super(key);
	}
}

export function readImageFile(file: Blob): Promise<string> {
	return new Promise((resolve, reject) => {
		const reader = new FileReader();
		reader.onload = () => resolve(reader.result as string);
		reader.onerror = () => reject(reader.error);
		reader.readAsDataURL(file);
	});
}

export async function prepareIconPack(files: File[]): Promise<IconPack> {
	if (!files.length) throw new IconPackError("icon_pack.empty");
	if (files.length > MAX_ICONS || files.reduce((total, file) => total + file.size, 0) > MAX_PACK_MIB * 1024 ** 2) {
		throw new IconPackError("icon_pack.too_large");
	}

	const name = files[0].webkitRelativePath.split("/")[0];
	const icons: PackIcon[] = [];
	for (const file of files) {
		if (!name || file.webkitRelativePath !== `${name}/${file.name}` || !/\.png$/i.test(file.name)) {
			throw new IconPackError("icon_pack.invalid_file", { name: file.webkitRelativePath || file.name });
		}
		try {
			const header = new DataView(await file.slice(0, 24).arrayBuffer());
			if (header.getUint32(0) !== 0x89504e47 || header.getUint32(4) !== 0x0d0a1a0a || header.getUint32(8) !== 13 || header.getUint32(12) !== 0x49484452)
				throw new Error("Invalid PNG header");
			const width = header.getUint32(16);
			const height = header.getUint32(20);
			if (!width || !height || width > MAX_ICON_PIXELS || height > MAX_ICON_PIXELS) throw new Error("PNG dimensions out of range");
			const source = await resizeImage(await readImageFile(file.slice(0, file.size, "image/png")));
			if (!source) throw new Error("PNG conversion failed");
			icons.push({ name: file.name.slice(0, -4), source });
		} catch {
			throw new IconPackError("icon_pack.invalid_png", { name: file.name });
		}
	}
	return { name, icons: icons.sort((a, b) => a.name.localeCompare(b.name, undefined, { numeric: true })) };
}

function openLibrary(): Promise<IDBDatabase> {
	return new Promise((resolve, reject) => {
		const request = indexedDB.open("opendeck-icon-library", 1);
		request.onupgradeneeded = () => request.result.createObjectStore(STORE, { keyPath: "name" });
		request.onsuccess = () => resolve(request.result);
		request.onerror = () => reject(request.error);
	});
}

async function runTransaction<T>(mode: IDBTransactionMode, operation: (store: IDBObjectStore) => IDBRequest<T>): Promise<T> {
	const database = await openLibrary();
	try {
		return await new Promise((resolve, reject) => {
			const transaction = database.transaction(STORE, mode);
			const request = operation(transaction.objectStore(STORE));
			transaction.oncomplete = () => resolve(request.result);
			transaction.onabort = () => reject(request.error ?? transaction.error);
		});
	} finally {
		database.close();
	}
}

export function listIconPacks(): Promise<IconPack[]> {
	return runTransaction("readonly", (store) => store.getAll());
}

export async function addIconPack(pack: IconPack): Promise<void> {
	try {
		await runTransaction("readwrite", (store) => store.add(pack));
	} catch (error) {
		if (error instanceof DOMException && error.name === "ConstraintError") {
			throw new IconPackError("icon_pack.duplicate", { name: pack.name });
		}
		throw error;
	}
}
