// @ts-check
import { defineConfig, fontProviders } from 'astro/config';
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
	fonts: [
		{
			provider: fontProviders.fontsource(),
			name: 'Open Sans',
			cssVariable: '--font-open-sans',
			weights: [400, 600, 700],
			styles: ['normal'],
			subsets: ['latin', 'latin-ext'],
			fallbacks: ['sans-serif'],
		},
		{
			provider: fontProviders.fontsource(),
			name: 'Source Code Pro',
			cssVariable: '--font-source-code-pro',
			weights: [500, 600],
			styles: ['normal'],
			subsets: ['latin', 'latin-ext'],
			fallbacks: ['Consolas', 'Ubuntu Mono', 'Menlo', 'DejaVu Sans Mono', 'monospace'],
		},
	],
	redirects: { '/start/introduction': '/' },
	integrations: [
		noDevImageCache,
		starlight({
			title: 'Decal',
			logo: { src: './src/assets/logo.png' },
			favicon: '/favicon.png',
			head: [{ tag: 'link', attrs: { rel: 'icon', href: '/favicon.ico', sizes: '32x32' } }],
			description: 'Declarative DSL for describing scenes and rendering them to SVG or PNG',
			social: [
				{ icon: 'github', label: 'GitHub', href: 'https://github.com/zignis/decal' },
				{ icon: 'seti:rust', label: 'crates.io', href: 'https://crates.io/crates/decal' },
			],
			editLink: { baseUrl: 'https://github.com/zignis/decal/edit/main/docs/' },
			customCss: ['./src/styles/theme.css', './src/styles/layout.css'],
			plugins: [starlightChangelogs()],
			routeMiddleware: './src/routeData.ts',
			components: {
				Header: './src/components/Header.astro',
				Footer: './src/components/Footer.astro',
				MobileMenuFooter: './src/components/MobileMenuFooter.astro',
				Head: './src/components/Head.astro',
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
						'guides/backdrop-filters',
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
