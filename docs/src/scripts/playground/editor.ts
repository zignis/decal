import { closeBrackets, closeBracketsKeymap } from '@codemirror/autocomplete';
import { defaultKeymap, history, historyKeymap, indentWithTab } from '@codemirror/commands';
import {
	bracketMatching,
	indentService,
	indentUnit,
	syntaxHighlighting,
} from '@codemirror/language';
import { setDiagnostics } from '@codemirror/lint';
import {
	drawSelection,
	EditorView,
	highlightActiveLine,
	highlightActiveLineGutter,
	keymap,
	lineNumbers,
} from '@codemirror/view';
import { classHighlighter } from '@lezer/highlight';
import { get } from './dom';
import { rust } from './highlight';

/** an error and its range in the code */
export interface CodeError {
	message: string;
	from?: number | undefined;
	to?: number | undefined;
}

let editor: EditorView;

/** new lines keep the indentation or indent after an open bracket */
const indentation = indentService.of((context, pos) => {
	const { text, from } = context.lineAt(pos, -1);
	const indent = context.lineIndent(from, -1);
	return /[([{]\s*$/.test(text) ? indent + context.unit : indent;
});

export function createEditor(code: string, onChange: () => void) {
	editor = new EditorView({
		parent: get('editor'),
		doc: code,
		extensions: [
			lineNumbers(),
			highlightActiveLine(),
			highlightActiveLineGutter(),
			drawSelection(),
			history(),
			rust,
			syntaxHighlighting(classHighlighter),
			indentUnit.of('    '),
			indentation,
			bracketMatching(),
			closeBrackets(),
			keymap.of([...closeBracketsKeymap, ...defaultKeymap, ...historyKeymap, indentWithTab]),
			EditorView.contentAttributes.of({ 'aria-label': 'Code' }),
			EditorView.updateListener.of((update) => {
				if (update.docChanged) onChange();
			}),
		],
	});
}

export const currentCode = () => editor.state.doc.toString();

export function replaceCode(code: string) {
	editor.dispatch({ changes: { from: 0, to: editor.state.doc.length, insert: code } });
}

/** underlines an error in the code or removes the previous one */
export function markError({ message, from, to }: Partial<CodeError> = {}) {
	const diagnostics =
		message !== undefined && from !== undefined && to !== undefined
			? [{ from, to, severity: 'error' as const, message }]
			: [];
	editor.dispatch(setDiagnostics(editor.state, diagnostics));
}

/** returns the message of an error with its line */
export function describeError({ message, from }: CodeError): string {
	if (from === undefined) return message;
	return `line ${editor.state.doc.lineAt(from).number}: ${message}`;
}
