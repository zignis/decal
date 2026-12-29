import type { RenderOptions } from './worker';

/** options of the engine */
export const form = document.getElementById('options') as HTMLFormElement;

export function readForm(): Record<string, string> {
	return Object.fromEntries(new FormData(form)) as Record<string, string>;
}

export function restoreForm(values: Record<string, string>) {
	for (const control of form.elements) {
		if (control instanceof HTMLInputElement && control.type === 'checkbox') {
			control.checked = control.name in values;
		} else if (control instanceof HTMLInputElement && control.type === 'radio') {
			control.checked = control.value === values[control.name];
		} else if (control instanceof HTMLInputElement) {
			control.value = values[control.name] ?? control.value;
		} else if (control instanceof HTMLSelectElement) {
			control.value = values[control.name] ?? control.value;
			// uploaded font of a shared link is unknown
			if (control.selectedIndex < 0) control.selectedIndex = 0;
		}
	}
}

export function renderOptions(): RenderOptions {
	const values = readForm();

	return {
		png: values.format === 'png',
		scale: Number(values.scale) || 1,
		debug: 'debug' in values,
		debug_block_outline_color: values.debug_block_outline_color!,
		debug_text_outline_color: values.debug_text_outline_color!,
		shape_rendering: values.shape_rendering!,
		text_rendering: values.text_rendering!,
		image_rendering: values.image_rendering!,
		svg_dimensions: values.svg_dimensions!,
		svg_width: values.svg_width!,
		svg_height: values.svg_height!,
		omit_svg_xmlns: 'omit_svg_xmlns' in values,
		omit_generator: 'omit_generator' in values,
	};
}

export const defaultFamily = () => readForm().default_family!;
export const emojiFamily = () => readForm().emoji_family!;
