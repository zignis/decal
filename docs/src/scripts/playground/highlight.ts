import { StreamLanguage } from '@codemirror/language';

const KEYWORDS =
	/^(?:as|break|const|continue|else|fn|for|if|impl|in|let|loop|match|move|mut|ref|return|static|struct|use|while)\b/;

/** tokens with the styles of the code blocks of the docs */
const TOKENS: [RegExp, string | null][] = [
	[/^\/\/.*/, 'comment'],
	[/^'(?:[^'\\]|\\.)'/, 'string'],
	[/^\d\w*(?:\.\d\w*)?/, 'number'],
	[/^\w+!(?=\s*[([{])/, 'macroName'],
	[KEYWORDS, 'keyword'],
	[/^(?:true|false|null|bool|char|str|usize|[iu]\d+|f32|f64)\b/, 'atom'],
	[/^\w+(?=\()/, 'propertyName'],
	[/^[A-Z]\w*(?!\w|::)/, 'typeName'],
	[/^\w+/, null],
	[/^[-+*/%=<>&|!:.]+/, 'keyword'],
];

/** start, style and end of tokens that can span lines */
const SPANS: [RegExp, string, (hashes: string) => RegExp][] = [
	[/^\/\*/, 'comment', () => /^.*?\*\//],
	// key of a JSON object
	[/^"(?=(?:[^"\\]|\\.)*"\s*:)/, 'labelName', () => /^(?:[^"\\]|\\.)*"/],
	[/^"/, 'string', () => /^(?:[^"\\]|\\.)*"/],
	[/^r(#*)"/, 'string', (hashes) => new RegExp(`^.*?"${hashes}`)],
];

interface State {
	/** end of the current string or block comment */
	end: RegExp | undefined;
	style: string;
}

/** lezer grammar for rust with macro content highlight */
export const rust = StreamLanguage.define<State>({
	name: 'rust',
	startState: () => ({ end: undefined, style: '' }),
	token(stream, state) {
		if (state.end) {
			if (stream.match(state.end)) state.end = undefined;
			else stream.skipToEnd();
			return state.style;
		}

		for (const [start, style, end] of SPANS) {
			const match = stream.match(start) as RegExpMatchArray | null;
			if (!match) continue;
			state.end = end(match[1] ?? '');
			state.style = style;
			return style;
		}

		for (const [pattern, style] of TOKENS) {
			if (stream.match(pattern)) return style;
		}

		stream.next();
		return null;
	},
	languageData: {
		commentTokens: { line: '//' },
		closeBrackets: { brackets: ['(', '[', '{', '"'] },
	},
});
