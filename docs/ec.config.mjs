// @ts-check
import { defineEcConfig, ExpressiveCodeTheme } from '@astrojs/starlight/expressive-code';
import dark from './src/themes/code-dark.json' with { type: 'json' };
import light from './src/themes/code-light.json' with { type: 'json' };

const codeBackground = shade('#1d1f21', '#f6f7f6');
const barBackground = shade('#161923', '#eeefee');

export default defineEcConfig({
	themes: [new ExpressiveCodeTheme(dark), new ExpressiveCodeTheme(light)],
	minSyntaxHighlightingColorContrast: 0,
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
		codeFontSize: '0.875rem',
		codeFontWeight: '500',
		codeBackground,
		borderColor: 'var(--sl-color-gray-5)',
		borderRadius: 'var(--dcl-radius)',
		frames: {
			editorActiveTabIndicatorTopColor: 'unset',
			editorActiveTabIndicatorBottomColor: 'var(--sl-color-gray-3)',
			editorTabBarBorderBottomColor: 'var(--sl-color-gray-5)',
			frameBoxShadowCssValue: 'unset',
			editorBackground: codeBackground,
			editorActiveTabBackground: codeBackground,
			editorActiveTabForeground: 'var(--sl-color-white)',
			editorTabBarBackground: barBackground,
			terminalBackground: codeBackground,
			terminalTitlebarBackground: barBackground,
			terminalTitlebarBorderBottomColor: 'var(--sl-color-gray-5)',
			terminalTitlebarDotsForeground: 'var(--sl-color-gray-4)',
		},
	},
});

/**
 * picks dark or light color for a theme
 * @param {string} dark
 * @param {string} light
 * @returns {({ theme }: { theme: { type: string } }) => string}
 */
function shade(dark, light) {
	return ({ theme }) => (theme.type === 'dark' ? dark : light);
}
