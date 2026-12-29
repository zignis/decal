const snippets = import.meta.glob<string>('../../snippets/*', {
	query: '?raw',
	import: 'default',
});

/** returns the code and the language of a snippet by its name without extension */
export async function loadSnippet(name: string) {
	const lang = `../../snippets/${name}.json` in snippets ? 'json' : 'rust';
	const code = await snippets[`../../snippets/${name}.${lang === 'json' ? 'json' : 'rs'}`]?.();
	if (code === undefined) throw new Error(`missing snippet ${name}`);
	return { code: code.trimEnd(), lang } as const;
}
