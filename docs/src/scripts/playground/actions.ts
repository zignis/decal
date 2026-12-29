import { onClick, onFiles } from './dom';
import { currentCode, replaceCode } from './editor';
import { setExample } from './examples';
import { defaultFamily, renderOptions } from './form';
import { loadedFonts, renderCode } from './preview';
import { engineCode } from './rust';
import { linkState } from './state';

/** ms until a downloaded file is removed from memory */
const DOWNLOAD_DELAY = 10_000;
/** ms that a button confirms the copy */
const COPIED_DELAY = 1500;

async function copy(button: HTMLButtonElement, text: string) {
	await navigator.clipboard.writeText(text);
	button.disabled = true;
	setTimeout(() => {
		button.disabled = false;
	}, COPIED_DELAY);
}

function save(file: Blob, name: string) {
	const link = document.createElement('a');
	link.href = URL.createObjectURL(file);
	link.download = name;
	link.click();
	// safari reads the file after the click
	setTimeout(() => URL.revokeObjectURL(link.href), DOWNLOAD_DELAY);
}

/** indents JSON or returns it unchanged if it is not valid */
function formatJson(json: string): string {
	try {
		return JSON.stringify(JSON.parse(json), null, 2);
	} catch {
		return json;
	}
}

onClick('share', async (button) => {
	await linkState();
	await copy(button, location.href);
});

onClick('copy-engine', (button) =>
	copy(button, engineCode(currentCode(), renderOptions(), defaultFamily(), loadedFonts()))
);

onClick('download', async () => {
	const options = renderOptions();
	const result = await renderCode(options);
	if (!('error' in result)) save(result.image, options.png ? 'scene.png' : 'scene.svg');
});

onClick('export', async () => {
	const result = await renderCode(renderOptions());
	if (!('error' in result)) save(new Blob([formatJson(result.json)]), 'scene.json');
});

onFiles('import', async ([file]) => {
	if (!file) return;
	const code = formatJson(await file.text());
	setExample(undefined);
	replaceCode(code);
});
