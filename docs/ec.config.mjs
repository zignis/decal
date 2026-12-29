// @ts-check
import {
	createInlineSvgUrl,
	defineEcConfig,
	ExpressiveCodeTheme,
} from '@astrojs/starlight/expressive-code';
import { icon } from './config/icons.mjs';
import dark from './src/themes/code-dark.json' with { type: 'json' };
import light from './src/themes/code-light.json' with { type: 'json' };

export default defineEcConfig({
	themes: [new ExpressiveCodeTheme(dark), new ExpressiveCodeTheme(light)],
	minSyntaxHighlightingColorContrast: 0,
	styleOverrides: {
		codeFontSize: '0.875rem',
		codeFontWeight: '500',
		borderColor: 'var(--sl-color-gray-5)',
		borderRadius: 'var(--dcl-radius)',
		frames: {
			copyIcon: createInlineSvgUrl(icon('copy')),
			editorActiveTabIndicatorTopColor: 'unset',
			editorActiveTabIndicatorBottomColor: 'var(--sl-color-gray-3)',
			editorTabBarBorderBottomColor: 'var(--sl-color-gray-5)',
			frameBoxShadowCssValue: 'unset',
			editorActiveTabForeground: 'var(--sl-color-white)',
			terminalTitlebarBorderBottomColor: 'var(--sl-color-gray-5)',
			terminalTitlebarDotsForeground: 'var(--sl-color-gray-4)',
		},
	},
});
