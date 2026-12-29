import dark from '../themes/code-dark.json';
import light from '../themes/code-light.json';

type Theme = typeof dark | typeof light;

function scopeColor({ tokenColors }: Theme, scope: string): string {
	const token = tokenColors.find((token) => token.scope?.includes(scope));
	if (!token) throw new Error(`missing color of ${scope}`);
	return token.settings.foreground;
}

const both = (color: (theme: Theme) => string) => `light-dark(${color(light)}, ${color(dark)})`;

export const codeBackground = both(({ colors }) => colors['editor.background']);
export const codeForeground = both(({ colors }) => colors['editor.foreground']);

/** returns the color that a TextMate scope has in the code blocks */
export const codeColor = (scope: string) => both((theme) => scopeColor(theme, scope));
