import type { Font, RenderOptions } from './worker';

const string = (text: string) => JSON.stringify(text);
const float = (value: number) => (Number.isInteger(value) ? value.toFixed(1) : String(value));

/** values of the rendering hints (default first) */
export const HINTS = {
	shape_rendering: ['geometricPrecision', 'crispEdges', 'optimizeSpeed'],
	text_rendering: ['optimizeLegibility', 'geometricPrecision', 'optimizeSpeed'],
	image_rendering: [
		'optimizeQuality',
		'optimizeSpeed',
		'smooth',
		'high-quality',
		'crisp-edges',
		'pixelated',
	],
};

/** default colors of the debug outlines */
export const OUTLINE_COLORS = {
	debug_block_outline_color: '#d6409f',
	debug_text_outline_color: '#00a2c7',
};

/** returns the name of a type / variant (as `XY` for `x-y`) */
export const typeName = (value: string) =>
	value.replace(/(?:^|[-_])\w/g, (start) => start.at(-1)!.toUpperCase());

/** writes chained calls */
function chain(start: string, calls: string[]): string {
	const line = start + calls.join('');
	return line.length <= 60 ? line : [start, ...calls].join('\n    ');
}

/** returns whether the code of a scene is JSON */
const isJson = (code: string) => code.trimStart().startsWith('{');

/** returns the calls for the debug outlines */
function debugCalls(options: RenderOptions): string[] {
	if (!options.debug) return [];

	const calls = ['.debug(true)'];

	for (const [name, initial] of Object.entries(OUTLINE_COLORS)) {
		const color = options[name as keyof typeof OUTLINE_COLORS];
		if (color !== initial) calls.push(`.${name}(rgb(${color.replace('#', '0x')}))`);
	}

	return calls;
}

/** writes the options for the debug outlines of a PNG */
function debugOptions(options: RenderOptions): string {
	const code = chain('VectorizeOptions::default()', debugCalls(options));
	return code.includes('\n') ? `\n        ${code.replaceAll('\n', '\n        ')},\n    ` : code;
}

function rasterizeCalls(options: RenderOptions): string[] {
	const calls = [];

	if (options.scale !== 1) calls.push(`.scale(${float(options.scale)})`);
	if (options.debug) calls.push(`.vectorize_options(${debugOptions(options)})`);

	for (const [name, [initial]] of Object.entries(HINTS)) {
		const value = options[name as keyof typeof HINTS];
		if (value !== initial) calls.push(`.${name}(${typeName(name)}::${typeName(value)})`);
	}

	return calls;
}

function vectorizeCalls(options: RenderOptions): string[] {
	const calls = [];

	if (options.svg_dimensions === 'layout') calls.push('.svg_dimensions(SvgDimensions::Layout)');
	if (options.svg_dimensions === 'custom')
		calls.push(`.svg_dimensions(SvgDimensions::Custom {
        width: ${string(options.svg_width)}.to_string(),
        height: ${string(options.svg_height)}.to_string(),
    })`);
	if (options.omit_svg_xmlns) calls.push('.omit_svg_xmlns(true)');
	if (options.omit_generator) calls.push('.omit_generator(true)');

	return [...calls, ...debugCalls(options)];
}

/** writes the code that sets up the engine and renders a scene */
export function engineCode(
	code: string,
	options: RenderOptions,
	defaultFamily: string,
	fonts: Font[]
): string {
	const registry = chain('FontRegistry::new()', [
		...fonts.map(
			({ family, file }) => `.load_font(${string(family)}, include_bytes!(${string(file)}))`
		),
		`.default_family(${string(defaultFamily)})`,
	]);
	const scene = isJson(code)
		? 'let scene: Scene = serde_json::from_str(include_str!("scene.json"))?;\n'
		: '';
	const [type, calls, result, method] = options.png
		? ['RasterizeOptions', rasterizeCalls(options), 'pixmap', 'rasterize']
		: ['VectorizeOptions', vectorizeCalls(options), 'svg', 'vectorize'];

	return `let fonts = ${registry};
let mut engine = Engine::new(EngineOptions::default().fonts(fonts));
${scene}
let options = ${chain(`${type}::default()`, calls)};
let (${result}, size) = engine.${method}(&scene, &options)?;
`;
}
