// @ts-check
import { defineEcConfig, ExpressiveCodeTheme } from '@astrojs/starlight/expressive-code';
import dark from './src/themes/code-dark.json' with { type: 'json' };
import light from './src/themes/code-light.json' with { type: 'json' };

const codeBackground = shade('#1d1f21', '#f6f7f6');
const barBackground = shade('#161923', '#eeefee');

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
 * @param {string} dark
 * @param {string} light
 */
function shade(dark, light) {
	return ({ theme }) => (theme.type === 'dark' ? dark : light);
}
