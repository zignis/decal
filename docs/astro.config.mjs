// @ts-check
import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';
import starlightChangelogs, { makeChangelogsSidebarLinks } from 'starlight-changelogs';

// https://astro.build/config
export default defineConfig({
	site: 'https://decal.mem.red',
	prefetch: false,
	redirects: { '/start/introduction': '/' },
	integrations: [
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
			components: {
				Header: './src/components/Header.astro',
				Footer: './src/components/Footer.astro',
				LanguageSelect: './src/components/LanguageSelect.astro',
			},
			sidebar: [
				{
					label: 'Start here',
					items: [
						// Each item here is one entry in the navigation menu.
						{ label: 'Example Guide', slug: 'guides/example' },
					],
				},
				{
					label: 'Reference',
					items: [{ autogenerate: { directory: 'reference' } }],
				},
			],
		}),
	],
});
