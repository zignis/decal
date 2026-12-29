import { get } from './dom';
import { currentCode, replaceCode } from './editor';

const select = get<HTMLSelectElement>('examples');

/** label of the example that the code started with */
let example: string | undefined;

export const currentExample = () => example;

export function setExample(label: string | undefined) {
	example = label;
}

/** code of the first example */
export const defaultCode = () => select.options[1]!.value;

/** selects the example of the code or shows that the code was edited */
export function showExample() {
	select.value = currentCode();

	if (select.selectedIndex > 0) {
		example = select.selectedOptions[0]!.text;
	} else {
		select.options[0]!.text = example ? `${example} (edited)` : 'Examples';
		select.selectedIndex = 0;
	}
}

select.addEventListener('change', () => replaceCode(select.value));
