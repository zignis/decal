export const get = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

export function onClick(id: string, action: (button: HTMLButtonElement) => unknown) {
	const button = get<HTMLButtonElement>(id);
	button.addEventListener('click', () => action(button));
}

/** runs an action with the files that are chosen in an input */
export function onFiles(id: string, action: (files: File[]) => Promise<void>) {
	const input = get<HTMLInputElement>(id);

	input.addEventListener('change', async () => {
		await action([...input.files!]);
		// same files can be chosen again
		input.value = '';
	});
}
