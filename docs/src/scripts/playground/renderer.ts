import wasmUrl from './pkg/decal_playground_bg.wasm?url';
import type { RenderRequest, RenderResult, Setup } from './worker';

/** render timeout (ms) */
const TIMEOUT = 10_000;

const module = WebAssembly.compileStreaming(fetch(wasmUrl));

let worker: Worker | undefined;
/** settles when the worker is not in use */
let idle: Promise<unknown> = Promise.resolve();

function stop() {
	worker?.terminate();
	worker = undefined;
}

/** uses a new worker for the next render */
export function restart() {
	idle = idle.then(stop);
}

/** renders a scene after the previous render has finished */
export function render(
	request: RenderRequest,
	files: () => Omit<Setup, 'module'>
): Promise<RenderResult> {
	const result = idle.then(async () => {
		if (!worker) {
			const setup: Setup = { module: await module, ...files() };
			worker = new Worker(new URL('./worker.ts', import.meta.url), { type: 'module' });
			worker.postMessage(setup);
		}

		return send(worker, request);
	});

	idle = result.catch(stop);
	return result;
}

function send(worker: Worker, request: RenderRequest): Promise<RenderResult> {
	return new Promise((resolve, reject) => {
		const timeout = setTimeout(
			() => reject(new Error('the scene takes too long to render')),
			TIMEOUT
		);

		worker.onmessage = ({ data }: MessageEvent<RenderResult>) => {
			clearTimeout(timeout);
			resolve(data);
		};
		worker.onerror = ({ message }) => {
			clearTimeout(timeout);
			reject(new Error(message.replace(/^(?:Uncaught )?Error: /, '')));
		};
		worker.postMessage(request);
	});
}
