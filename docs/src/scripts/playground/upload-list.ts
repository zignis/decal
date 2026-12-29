import { get, onFiles } from './dom';
import { defaultFamily } from './form';
import { reload } from './preview';
import {
	addUpload,
	removeUpload,
	storeUpload,
	uploadedFonts,
	uploadedImages,
	uploads,
} from './uploads';

const list = get('uploads');
const template = get<HTMLTemplateElement>('upload-item');
const fontOptions = get<HTMLOptGroupElement>('uploaded-fonts');

export function showUploads() {
	const selected = defaultFamily();
	const families = new Set([...uploadedFonts.values()].map(({ family }) => family));
	fontOptions.hidden = families.size === 0;
	fontOptions.replaceChildren(
		...[...families].map((family) => new Option(family, family, false, family === selected))
	);

	// new items add their fonts again
	document.fonts.clear();
	list.replaceChildren(...uploads.map(uploadItem));
}

/** shows the preview, the name that scenes use and the file */
function uploadItem(file: File, idx: number): Node {
	const font = uploadedFonts.get(file.name);
	const item = document.importNode(template.content, true);
	const sample = item.querySelector<HTMLElement>('.sample')!;
	const thumbnail = item.querySelector('img')!;

	if (font) {
		const face = new FontFace(`upload-${idx}`, font.data);
		document.fonts.add(face);
		sample.style.fontFamily = `${face.family}, var(--sl-font)`;
		thumbnail.remove();
	} else {
		thumbnail.src = uploadedImages.get(file.name)!;
		sample.remove();
	}

	item.querySelector('code')!.textContent = JSON.stringify(font?.family ?? file.name);
	item.querySelector('p > span')!.textContent = font?.file ?? '';
	item.querySelector('button')!.addEventListener('click', async () => {
		await removeUpload(file).catch(console.warn);
		showUploads();
		reload();
	});
	return item;
}

onFiles('upload', async (files) => {
	for (const file of files) {
		await addUpload(file);
		await storeUpload(file).catch(console.warn);
	}

	showUploads();
	reload();
});
