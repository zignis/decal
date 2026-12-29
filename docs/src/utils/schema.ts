import schema from '../../../decal.schema.json';

/** parts of a JSON schema that Decal uses */
interface Schema {
	$ref?: string;
	anyOf?: Schema[];
	oneOf?: Schema[];
	const?: string;
	enum?: string[];
	type?: string | string[];
	description?: string;
	minimum?: number;
	maximum?: number;
	items?: Schema;
	prefixItems?: Schema[];
	minItems?: number;
	maxItems?: number;
	properties?: Record<string, Schema>;
	additionalProperties?: false;
	required?: string[];
}

/** URL has the version of the crate */
export const schemaUrl = schema.$id;

const definitions = schema.$defs as unknown as Record<string, Schema>;

/** values that are described in a section of the docs */
const SECTIONS: Record<string, { label: string; href: string }> = {
	Color: { label: 'color', href: '/json/paints/#colors' },
	Filter: { label: 'filter', href: '/json/filters/' },
	FilterPrimitive: { label: 'primitive', href: '/json/filters/#primitives' },
	FontFeatures: { label: 'features', href: '/json/nodes/#font-features' },
	GridPlacement: { label: 'placement', href: '/json/grids/#placement' },
	GridTemplateArea: { label: 'area', href: '/json/grids/#areas' },
	LengthPercentage: { label: 'length', href: '/json/values/#lengths' },
	LightSource: { label: 'light source', href: '/json/filters/#light-sources' },
	Node: { label: 'node', href: '/json/nodes/' },
	Paint: { label: 'paint', href: '/json/paints/' },
	PaintLayer: { label: 'paint', href: '/json/paints/#layers' },
	PaintTransform: { label: 'transform', href: '/json/transforms/#paints' },
	PathData: { label: 'path data', href: '/json/nodes/#paths' },
	PreserveAspectRatio: { label: 'alignment', href: '/json/paints/#patterns' },
	Stop: { label: 'stop', href: '/json/paints/#stops' },
	TemplateTrack: { label: 'track', href: '/json/grids/#tracks' },
	TextSpan: { label: 'span', href: '/json/nodes/#texts' },
	Track: { label: 'track', href: '/json/grids/#tracks' },
	TransferFunction: { label: 'transfer function', href: '/json/filters/#transfer-functions' },
	Transform: { label: 'transform', href: '/json/transforms/' },
};

const nameOf = ({ $ref = '' }: Schema) => $ref.replace('#/$defs/', '');
const code = (text: string) => `<code>${text}</code>`;

/** joins texts like `a, b, or c` */
const either = (texts: string[]) =>
	new Intl.ListFormat('en', { type: 'disjunction' }).format(texts);

/** first word is the noun and can be a link */
const plural = (text: string) => text.replace(/^(<[^>]+>)?\w+/, '$&s');

/** returns the alts of a schema without `null` */
function alternatives(schema: Schema): Schema[] {
	const { $ref, anyOf = [], oneOf = [], enum: names, type } = schema;
	const nested = [...anyOf, ...oneOf];

	if ($ref && !SECTIONS[nameOf(schema)]) return alternatives(definitions[nameOf(schema)]!);
	if (nested.length > 0) return nested.flatMap(alternatives);
	if (names) return names.map((name) => ({ const: name }));

	return type === 'null' ? [] : [schema];
}

/** describes the values of a schema in HTML */
function describe(schema: Schema): string {
	const options = alternatives(schema);
	const values = options.filter(({ items }) => !items).map(describeValue);
	const lists = options.filter(({ items }) => items);

	return either([...values, ...lists.map((list) => describeList(list, either(values)))]);
}

function describeValue(schema: Schema): string {
	const { $ref, const: name, prefixItems, properties = {}, type, minimum, maximum = 0 } = schema;
	const [property, ...others] = Object.entries(properties);

	if ($ref) {
		const { label, href } = SECTIONS[nameOf(schema)]!;
		return `<a href="${href}">${label}</a>`;
	}

	if (name) return code(`"${name}"`);
	if (prefixItems) return `[${prefixItems.map(describe).join(', ')}]`;
	if (property && others.length === 0)
		return code(`{ "${property[0]}": ${describe(property[1])} }`);

	const range = maximum > 0 && maximum <= 255 ? ` from ${minimum} to ${maximum}` : '';
	return [type].flat()[0] + range;
}

/** `value` describes what can be used instead of the list */
function describeList({ items = {}, minItems, maxItems }: Schema, value: string): string {
	const item = describe(items);
	const size = minItems === maxItems ? maxItems : `up to ${maxItems}`;
	const contents = [maxItems && size, item !== value && plural(item)].filter(Boolean).join(' ');
	return contents ? `list of ${contents}` : 'list';
}

/** returns the objects that match a schema */
function objects(schema: Schema): Schema[] {
	const { $ref, anyOf = [], oneOf = [], additionalProperties } = schema;
	if ($ref) return objects(definitions[nameOf(schema)]!);
	return additionalProperties === false ? [schema] : [...anyOf, ...oneOf].flatMap(objects);
}

/** describes the keys of an object */
export function describeKeys(path: string, names?: string[]) {
	const [definition, ...parts] = path.split('.');
	let matches = objects(definitions[definition!]!);

	// a part is the type of an object or a key with an object
	for (const part of parts) {
		const typed = matches.filter(({ properties }) => properties!.type?.const === part);
		const nested = matches.flatMap(({ properties }) => objects(properties![part] ?? {}));
		matches = typed.length > 0 ? typed : nested;
	}

	const keys = Object.assign({}, ...matches.map(({ properties }) => properties));
	// alts need their own key
	const required = matches.length === 1 ? matches[0]!.required : [];

	return (names ?? Object.keys(keys)).map((name) => {
		const schema: Schema | undefined = keys[name];
		if (!schema) throw new Error(`${path} has no key ${name}`);
		const description = schema.description + (required?.includes(name) ? ' Required.' : '');

		return {
			name,
			description: description.replace(/`(.+?)`/g, (_, text) => code(text)),
			value: describe(schema),
		};
	});
}
