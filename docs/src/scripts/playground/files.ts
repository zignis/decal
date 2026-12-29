import bundledFont from '../../../scenes/fonts/IBMPlexSans-Var.ttf?url';
import { EMOJI_FONTS } from './emoji';
import { BUNDLED_FAMILY } from './fonts';
import { dataUrl, uploadedFonts, uploadedImages } from './uploads';
import type { Font, Render, Setup } from './worker';

/** fonts and images that a scene uses */
export type UsedFiles = Pick<Render, 'families' | 'weights' | 'italic' | 'missingImages'>;

/** files that are loaded for a scene */
export interface LoadedFiles extends Pick<Setup, 'fonts' | 'images'> {
	/** describes the files that could not be loaded */
	errors: string[];
}

/** data URLs of images by their URL */
const downloadedImages = new Map<string, string>();

/** loads the files of a scene */
export async function loadFiles(used: UsedFiles): Promise<LoadedFiles> {
	const errors: string[] = [];

	const loadedFonts = used.families.map((family) =>
		loadFont(family, used).catch(() => {
			errors.push(`cannot load font "${family}"`);
			return [];
		})
	);

	const loadedImages = used.missingImages.map((url) =>
		downloadImage(url).catch(() => {
			errors.push(`cannot load image "${url}"`);
		})
	);

	const fonts = (await Promise.all(loadedFonts)).flat();
	await Promise.all(loadedImages);
	return { fonts, images: new Map([...downloadedImages, ...uploadedImages]), errors };
}

/** returns the files of a font family for the weights and styles of a scene */
async function loadFont(family: string, used: UsedFiles): Promise<Font[]> {
	const uploaded = [...uploadedFonts.values()].filter((font) => font.family === family);

	if (uploaded.length > 0) return uploaded;

	const font =
		family === BUNDLED_FAMILY
			? { file: 'IBMPlexSans-Var.ttf', url: bundledFont }
			: EMOJI_FONTS.find((font) => font.family === family);

	if (!font) return loadGoogleFont(family, used);

	const url = new URL(font.url, location.href).href;

	return [{ family, file: font.file, data: await downloadFont(url) }];
}

async function loadGoogleFont(family: string, { weights, italic }: UsedFiles): Promise<Font[]> {
	const id = family.toLowerCase().replaceAll(' ', '-');
	const files = await googleFontFiles(id);
	const variants = new Set<string>();

	for (const weight of [400, ...weights]) {
		const distance = (variant: string) => Math.abs((parseInt(variant) || 400) - weight);
		const closest = Object.keys(files).sort((a, b) => distance(a) - distance(b));
		const normal = closest.find((variant) => !variant.endsWith('italic'));
		const slanted = closest.find((variant) => variant.endsWith('italic'));

		if (normal) variants.add(normal);
		if (slanted && italic) variants.add(slanted);
	}

	return Promise.all(
		[...variants].map(async (variant) => ({
			family,
			file: `${id}-${variant}.ttf`,
			data: await downloadFont(files[variant]!),
		}))
	);
}

/** returns the URLs of a Google font by variant */
const googleFontFiles = once(async (id): Promise<Record<string, string>> => {
	const response = await download(
		`https://cdn.jsdelivr.net/npm/@expo-google-fonts/${encodeURIComponent(id)}/metadata.json`
	);
	const { files } = await response.json();
	return files;
});

const downloadFont = once(async (url) => {
	const response = await download(url);
	return response.arrayBuffer();
});

const downloadImage = once(async (url) => {
	const response = await download(url);
	const image = await response.blob();
	if (!image.type.startsWith('image/')) throw new Error('not an image');
	downloadedImages.set(url, await dataUrl(image));
});

/** calls a function once for each arg */
function once<T>(load: (key: string) => Promise<T>): (key: string) => Promise<T> {
	const results = new Map<string, Promise<T>>();

	return (key) => {
		const result = results.get(key) ?? load(key);
		results.set(key, result);
		return result;
	};
}

async function download(url: string): Promise<Response> {
	// names of missing uploads are not URLs
	const response = await fetch(new URL(url), {
		credentials: 'omit',
		referrerPolicy: 'no-referrer',
	});

	if (!response.ok) throw new Error(response.statusText);

	return response;
}
