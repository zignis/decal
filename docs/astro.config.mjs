// @ts-check
import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';
import starlightChangelogs, { makeChangelogsSidebarLinks } from 'starlight-changelogs';

// stop browser from caching images on dev server
/** @type {import('astro').AstroIntegration} */
const noDevImageCache = {
	name: 'no-dev-image-cache',
	hooks: {
		'astro:server:setup': ({ server }) => {
			server.middlewares.use((req, res, next) => {
				if (req.url?.startsWith('/_image')) {
					const setHeader = res.setHeader.bind(res);
					res.setHeader = (name, value) =>
						setHeader(name, name.toLowerCase() === 'cache-control' ? 'no-store' : value);
				}
				next();
			});
		},
	},
};

// https://astro.build/config
export default defineConfig({
	site: 'https://decal.mem.red',
	prefetch: false,
	redirects: { '/start/introduction': '/' },
	integrations: [
		noDevImageCache,
		starlight({
			title: 'Decal',
			logo: { src: './src/assets/logo.png' },
			favicon: '/favicon.png',
			head: [{ tag: 'link', attrs: { rel: 'icon', href: '/favicon.ico', sizes: '32x32' } }],
			description: 'Declarative DSL for describing scenes and rendering them to SVG or PNG',
			social: [{ icon: 'github', label: 'GitHub', href: 'https://github.com/zignis/decal' }],
			editLink: { baseUrl: 'https://github.com/zignis/decal/edit/main/docs/' },
			customCss: [
				'./src/styles/theme.css',
				'@fontsource-variable/rethink-sans',
				'@fontsource/ibm-plex-mono/400.css',
				'@fontsource/ibm-plex-mono/500.css',
				'@fontsource/ibm-plex-mono/600.css',
				'./src/styles/layout.css',
			],
			plugins: [starlightChangelogs()],
			routeMiddleware: './src/routeData.ts',
			components: {
				Header: './src/components/Header.astro',
				Footer: './src/components/Footer.astro',
				LanguageSelect: './src/components/LanguageSelect.astro',
			},
			sidebar: [
				{
					label: 'Start here',
					items: [{ label: 'Introduction', link: '/' }, 'start/installation', 'start/quick-start'],
				},
				{
					label: 'Guides',
					items: [
						'guides/the-decal-macro',
						'guides/layout',
						'guides/grid',
						'guides/colors-and-paint',
						'guides/gradients-and-patterns',
						'guides/borders-and-effects',
						'guides/text',
						'guides/fonts',
						'guides/images',
						'guides/filters',
						'guides/rendering',
						'guides/webassembly',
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
			],
		}),
	],
});
