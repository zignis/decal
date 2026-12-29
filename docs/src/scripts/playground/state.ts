import { currentCode } from './editor';
import { currentExample } from './examples';
import { readForm } from './form';

/** state stored in the browser / shared links */
interface State {
	code: string;
	/** label of the example that the code started with */
	example?: string | undefined;
	/** entries of the form */
	options: Record<string, string>;
}

const STORAGE_KEY = 'playground';
const HASH = '#code=';

/** reads the state of the link / last one of the browser */
export async function readState(): Promise<State | undefined> {
	const { hash } = location;

	try {
		return JSON.parse(
			hash.startsWith(HASH)
				? await decode(hash.slice(HASH.length))
				: (localStorage.getItem(STORAGE_KEY) ?? 'null')
		);
	} catch {
		return undefined;
	}
}

/** returns the current state as JSON */
function currentState(): string {
	const state: State = { code: currentCode(), example: currentExample(), options: readForm() };
	return JSON.stringify(state);
}

export function storeState() {
	// link has the code before the change
	history.replaceState(null, '', location.pathname);

	try {
		localStorage.setItem(STORAGE_KEY, currentState());
	} catch (error) {
		// blocked by browser
		console.warn(error);
	}
}

/** puts the state into the URL of the page */
export async function linkState() {
	history.replaceState(null, '', HASH + (await encode(currentState())));
}

/** compresses a text for use in a URL */
async function encode(text: string): Promise<string> {
	const compressed = new Blob([text]).stream().pipeThrough(new CompressionStream('deflate-raw'));
	const bytes = new Uint8Array(await new Response(compressed).arrayBuffer());
	return bytes.toBase64({ alphabet: 'base64url', omitPadding: true });
}

async function decode(code: string): Promise<string> {
	const bytes = Uint8Array.fromBase64(code, { alphabet: 'base64url' });
	const text = new Blob([bytes]).stream().pipeThrough(new DecompressionStream('deflate-raw'));
	return new Response(text).text();
}
