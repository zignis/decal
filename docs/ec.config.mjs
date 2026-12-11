// @ts-check
import { defineEcConfig } from '@astrojs/starlight/expressive-code';

// expressive code settings for code blocks

export default defineEcConfig({
	themes: ['catppuccin-mocha', 'catppuccin-latte'],
	// disable italics
	customizeTheme(theme) {
		for (const { settings } of theme.settings) {
			if (settings?.fontStyle) {
				settings.fontStyle = settings.fontStyle.replace('italic', '').trim();
			}
		}
		return theme;
	},
	// overrides from starlight-theme-next
	styleOverrides: {
		codeBackground: ({ theme }) => shade(theme, '#131313', '#fafafa'),
		borderColor: 'var(--sl-color-gray-5)',
		borderRadius: '0.5rem',
		frames: {
			editorActiveTabIndicatorTopColor: 'unset',
			editorActiveTabIndicatorBottomColor: 'var(--sl-color-gray-3)',
			editorTabBarBorderBottomColor: 'var(--sl-color-gray-5)',
			frameBoxShadowCssValue: 'unset',
			editorBackground: ({ theme }) => shade(theme, '#131313', '#fafafa'),
			editorActiveTabBackground: ({ theme }) => shade(theme, '#131313', '#fafafa'),
			editorActiveTabForeground: 'var(--sl-color-white)',
			editorTabBarBackground: ({ theme }) => shade(theme, '#0e0e0e', '#f3f3f3'),
			terminalBackground: ({ theme }) => shade(theme, '#131313', '#fafafa'),
			terminalTitlebarBackground: ({ theme }) => shade(theme, '#0e0e0e', '#f3f3f3'),
			terminalTitlebarBorderBottomColor: 'var(--sl-color-gray-5)',
			terminalTitlebarDotsForeground: 'var(--sl-color-gray-4)',
		},
	},
});

/**
 * picks dark or light color for a theme
 * @param {{ type: string }} theme
 * @param {string} dark
 * @param {string} light
 */
function shade(theme, dark, light) {
	return theme.type === 'dark' ? dark : light;
}
