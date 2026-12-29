import { get } from './dom';
import { currentCode, describeError, markError, type CodeError } from './editor';
import { hasEmoji } from './emoji';
import { loadFiles, type LoadedFiles, type UsedFiles } from './files';
import { defaultFamily, emojiFamily, renderOptions } from './form';
import { render, restart } from './renderer';
import type { RenderOptions, RenderResult } from './worker';

const message = get('message');
const info = get('info');
const image = get<HTMLImageElement>('render');

let rendering = false;
let changed = false;
/** size & time of the last render */
let renderInfo: (string | Node)[] = [];
/** files of the last render without the default and emoji fonts */
let used: UsedFiles & { json: string } = {
	families: [],
	weights: [],
	italic: false,
	missingImages: [],
	json: '',
};
/** files of the worker */
let files: LoadedFiles = { fonts: [], images: new Map(), errors: [] };

/** fonts of the last render */
export const loadedFonts = () => files.fonts;

export function renderCode(options: RenderOptions): Promise<RenderResult> {
	return render({ code: currentCode(), options }, () => ({
		defaultFamily: defaultFamily(),
		fonts: files.fonts,
		images: files.images,
	}));
}

/** renders until there are no new changes */
export async function update() {
	changed = true;
	if (rendering) return;
	rendering = true;

	while (changed) {
		changed = false;
		await showRender().catch(({ message }: Error) => showError({ message }));
	}

	rendering = false;
}

/** renders with a new default font / new uploads */
export async function reload() {
	files = await loadUsedFiles();
	restart();
	update();
}

async function showRender() {
	const options = renderOptions();
	// browsers do not show an SVG without a namespace
	const result = await renderCode({ ...options, omit_svg_xmlns: false });

	if (changed) return;

	if ('error' in result) {
		showError(result.error);
		return;
	}

	const { width, height, time } = result;
	URL.revokeObjectURL(image.src);
	image.src = URL.createObjectURL(result.image);
	image.width = width;
	image.height = height;

	const action = document.createElement('span');
	action.textContent = options.png ? 'rasterized in ' : 'vectorized in ';
	renderInfo = [
		`${+width.toFixed(2)} × ${+height.toFixed(2)}, `,
		action,
		time > 0 ? `${+time.toFixed(2)} ms` : '< 1 ms',
	];
	info.textContent = 'Loading…';
	message.textContent = '';
	markError();
	used = result;
	updateFiles();
}

function showError(error: CodeError) {
	markError(error);
	info.replaceChildren(...renderInfo);
	message.textContent = describeError(error);
}

/** loads the files of the last render */
function loadUsedFiles(): Promise<LoadedFiles> {
	const families = new Set([defaultFamily(), ...used.families]);
	if (hasEmoji(used.json)) families.add(emojiFamily());
	return loadFiles({ ...used, families: [...families] });
}

/** loads the files of the last render and renders again if they changed */
async function updateFiles() {
	const rendered = used;
	const loaded = await loadUsedFiles();
	// a newer render loads its own files
	if (used !== rendered) return;

	const unchanged =
		loaded.images.size === files.images.size &&
		loaded.fonts.length === files.fonts.length &&
		loaded.fonts.every(({ data }, idx) => data === files.fonts[idx]!.data);

	if (unchanged) {
		info.replaceChildren(...renderInfo);
		message.textContent ||= loaded.errors.join('\n');
	} else {
		files = loaded;
		restart();
		update();
	}
}
