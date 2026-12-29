import twemoji from '../../../examples/emoji-sticker/fonts/Twemoji.ttf?url';

interface EmojiFont {
	family: string;
	file: string;
	url: string;
	/** size of the file (in MB) */
	size: number;
}

/** emoji fonts (twemoji is default; first) */
export const EMOJI_FONTS: EmojiFont[] = [
	{
		family: 'Twemoji',
		file: 'Twemoji.ttf',
		url: twemoji,
		size: 1.5,
	},
	{
		family: 'Noto Emoji',
		file: 'NotoColorEmoji.ttf',
		url: 'https://cdn.jsdelivr.net/gh/googlefonts/noto-emoji@3f09871afd5de7289104b2feb6192f5c196af32a/2D/fonts/NotoColorEmoji.ttf',
		size: 11,
	},
	{
		family: 'Noto 3D',
		file: 'Noto-3D-watch.ttf',
		// jsdelivr does not serve files of git lfs
		url: 'https://media.githubusercontent.com/media/googlefonts/noto-emoji/3f09871afd5de7289104b2feb6192f5c196af32a/3D/fonts/Noto-3D-watch.ttf',
		size: 36,
	},
	{
		family: 'Fluent 3D',
		file: 'FluentEmojiColor.ttf',
		// too large for jsdelivr
		url: 'https://raw.githubusercontent.com/tetunori/fluent-emoji-webfont/b7fc5ad4ceb3c7d665087040073d4b64490af96f/dist/FluentEmojiColor.ttf',
		size: 88,
	},
	{
		family: 'FxEmoji',
		file: 'FirefoxEmoji.ttf',
		url: 'https://cdn.jsdelivr.net/gh/mozilla/fxemoji@270af343bee346d8221f87806d2b1eee0438431a/dist/FirefoxEmoji/FirefoxEmoji.ttf',
		size: 1.1,
	},
	{
		family: 'OpenMoji',
		file: 'OpenMoji-color-glyf_colr_0.ttf',
		url: 'https://cdn.jsdelivr.net/gh/hfg-gmuend/openmoji@17.0.0/font/OpenMoji-color-glyf_colr_0/OpenMoji-color-glyf_colr_0.ttf',
		size: 2.7,
	},
	{
		family: 'EmojiTwo',
		file: 'EmojiTwoCOLRv0.ttf',
		url: 'https://cdn.jsdelivr.net/gh/Emoji-COLRv0/Emoji-COLRv0@1b81dcf46545252bdc82f6c6309335fb1c73b8c9/fonts/EmojiTwoCOLRv0.ttf',
		size: 1.3,
	},
];

/** matches emojis */
const EMOJI = /[[\p{Emoji_Presentation}\p{Extended_Pictographic}\u{20e3}]--[©®™]]/v;

export const hasEmoji = (text: string) => EMOJI.test(text);
