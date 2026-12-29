import { fileURLToPath } from 'node:url';
import { icon } from '../icons.mjs';

const link = icon('link');

const headingIcons = {
	name: 'heading-icons',
	element: {
		filter: ['span'],
		visit: (span) => {
			if (span.properties.class === 'sl-anchor-icon') {
				return { ...span, children: [{ type: 'raw', value: link }] };
			}
		},
	},
};

/** mods of starlight and replacement */
const modules = {
	'/user-components/Icon.astro': '../../src/components/starlight/Icon.astro',
	'/integrations/markdown-icon.js': '../../src/components/starlight/heading-icon.ts',
};

/**
 * @type {import('vite').Plugin}
 */
const iconModules = {
	name: 'starlight-icon-modules',
	enforce: 'pre',
	async resolveId(source, importer, options) {
		const module = await this.resolve(source, importer, { ...options, skipSelf: true });

		for (const [name, replacement] of Object.entries(modules)) {
			if (module?.id.endsWith(`/@astrojs/starlight/dist${name}`)) {
				return fileURLToPath(new URL(replacement, import.meta.url));
			}
		}
	},
};

/**
 * replaces starlight icons
 *
 * @type {import('astro').AstroIntegration}
 */
export const starlightIcons = {
	name: 'starlight-icons',
	hooks: {
		'astro:config:setup': ({ config, updateConfig }) => {
			config.markdown.processor.options.hastPlugins.push(headingIcons);
			updateConfig({ vite: { plugins: [iconModules] } });
		},
	},
};
