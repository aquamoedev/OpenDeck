export type MiraboxPack = { id: string; name: string; version: string; count: number };
export type MiraboxProduct = { id: string; name: string; version: string; size: number };

export function miraboxError(error: unknown): string {
	return ["mirabox.invalid", "mirabox.network", "mirabox.storage", "mirabox.limit", "mirabox.restricted"].includes(String(error)) ? String(error) : "mirabox.invalid";
}
