import type { CodeError } from './editor';
import { initSync, Options, Playground, ScriptError } from './pkg/decal_playground.js';

/** font and the family it has in scenes */
export interface Font {
	family: string;
	file: string;
	data: ArrayBuffer;
}

/** first message to a worker */
export interface Setup {
	module: WebAssembly.Module;
	defaultFamily: string;
	fonts: Font[];
	/** data URLs of images by their `href` */
	images: Map<string, string>;
}

export type RenderOptions = Omit<Options, 'free' | symbol>;

/** message to a worker */
export interface RenderRequest {
	code: string;
	options: RenderOptions;
}

export interface Render {
	image: Blob;
	/** scene as JSON */
	json: string;
	width: number;
	height: number;
	/** ms to vectorize or rasterize the scene */
	time: number;
	/** fonts and images used by the scene */
	families: string[];
	weights: number[];
	italic: boolean;
	missingImages: string[];
}

export type RenderResult = Render | { error: CodeError };

let playground: Playground;

function setup({ module, defaultFamily, fonts, images }: Setup) {
	initSync({ module });
	playground = new Playground(defaultFamily);

	for (const { family, data } of fonts) {
		playground.add_font(family, new Uint8Array(data));
	}

	for (const [href, url] of images) {
		playground.add_image(href, url);
	}
}

function render({ code, options }: RenderRequest): RenderResult {
	try {
		const output = playground.render(code, Object.assign(new Options(), options));
		const type = options.png ? 'image/png' : 'image/svg+xml';

		return {
			image: new Blob([output.bytes as BlobPart], { type }),
			json: output.json,
			width: output.width,
			height: output.height,
			time: output.time,
			families: output.families,
			weights: [...output.weights],
			italic: output.italic,
			missingImages: output.missing_images,
		};
	} catch (error) {
		// crashes stop the worker
		if (!(error instanceof ScriptError)) throw error;
		return { error: { message: error.message, from: error.from, to: error.to } };
	}
}

self.onmessage = ({ data }: MessageEvent<Setup | RenderRequest>) => {
	if ('module' in data) setup(data);
	else self.postMessage(render(data));
};
