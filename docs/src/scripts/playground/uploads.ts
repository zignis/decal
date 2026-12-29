import type { Font } from './worker';

/** browser cache for uploads */
const CACHE = 'playground-uploads';

/** files added by the user */
export const uploads: File[] = [];
/** fonts by the name of the upload */
export const uploadedFonts = new Map<string, Font>();
/** data URLs of images by the name of the upload */
export const uploadedImages = new Map<string, string>();

export async function addUpload(file: File) {
	const { name } = file;
	// family of `Font-Bold.ttf` is `Font`
	const [, family] = name.match(/^([^-_[]+).*\.(?:ttf|otf|ttc)$/i) ?? [];

	if (family) uploadedFonts.set(name, { family, file: name, data: await file.arrayBuffer() });
	else uploadedImages.set(name, await dataUrl(file));

	const idx = uploads.findIndex((upload) => upload.name === name);
	uploads.splice(idx < 0 ? uploads.length : idx, 1, file);
}

export async function storeUpload(file: File) {
	const cache = await caches.open(CACHE);
	await cache.put(uploadUrl(file), new Response(file));
}

export async function removeUpload(file: File) {
	uploads.splice(uploads.indexOf(file), 1);
	uploadedFonts.delete(file.name);
	uploadedImages.delete(file.name);

	const cache = await caches.open(CACHE);
	await cache.delete(uploadUrl(file));
}

export async function restoreUploads() {
	const cache = await caches.open(CACHE);

	for (const request of await cache.keys()) {
		const response = await cache.match(request);
		const name = decodeURIComponent(new URL(request.url).pathname.split('/').at(-1)!);
		const file = await response!.blob();
		await addUpload(new File([file], name, { type: file.type }));
	}
}

const uploadUrl = ({ name }: File) => `/playground/uploads/${encodeURIComponent(name)}`;

export function dataUrl(file: Blob): Promise<string> {
	return new Promise((resolve, reject) => {
		const reader = new FileReader();
		reader.onload = () => resolve(reader.result as string);
		reader.onerror = () => reject(reader.error);
		reader.readAsDataURL(file);
	});
}
