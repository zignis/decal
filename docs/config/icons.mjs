import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

/** returns the SVG of an icon from tabler */
export function icon(name) {
	return readFileSync(
		fileURLToPath(import.meta.resolve(`@tabler/icons/outline/${name}.svg`)),
		'utf8'
	);
}
