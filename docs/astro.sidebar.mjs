// @ts-check
import { makeChangelogsSidebarLinks } from 'starlight-changelogs';

/** @type {NonNullable<import('@astrojs/starlight/types').StarlightUserConfig['sidebar']>} */
export const sidebar = [
	{
		label: 'Start here',
		items: [
			{ label: 'Introduction', link: '/' },
			'start/installation',
			'start/quick-start',
			{ label: 'Playground', link: '/playground/' },
		],
	},
	{
		label: 'Guides',
		items: [
			'guides/the-decal-macro',
			'guides/layout',
			'guides/grid',
			'guides/colors-and-paint',
			'guides/gradients-and-patterns',
			'guides/borders-and-corners',
			'guides/text',
			'guides/fonts',
			'guides/images',
			'guides/paths',
			'guides/transforms',
			'guides/opacity-and-blending',
			'guides/filters',
			'guides/backdrop-filters',
			'guides/rendering',
			'guides/webassembly',
			'guides/other-languages',
		],
	},
	{
		label: 'JSON',
		collapsed: true,
		items: [
			'json',
			'json/nodes',
			'json/values',
			'json/paints',
			'json/grids',
			'json/transforms',
			'json/filters',
			'json/errors',
			'json/schema',
			'json/usage',
			'json/javascript',
		],
	},
	{
		label: 'Examples',
		collapsed: true,
		items: [{ autogenerate: { directory: 'examples' } }],
	},
	...makeChangelogsSidebarLinks([{ type: 'all', base: 'changelog', label: 'Changelog' }]),
	{
		label: 'API reference',
		link: 'https://docs.rs/decal',
		attrs: { target: '_blank', rel: 'noopener' },
	},
];
