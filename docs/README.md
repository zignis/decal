# Decal documentation site

[![Built with Starlight](https://astro.badg.es/v2/built-with-starlight/tiny.svg)](https://starlight.astro.build)

## Layout

```
docs/
├── config/              # astro integrations & markdown plugins
├── examples/            # example crates
├── playground/          # playground
├── public/
├── scenes/              # renders the snippets
├── snippets/            # decal! snippets for docs
├── src/
│   ├── assets/scenes/   # rendered snippets
│   ├── components/
│   │   ├── playground/  # parts of the playground page
│   │   └── starlight/   # replaced parts of starlight
│   ├── content/docs/    # doc pages
│   ├── layouts/
│   ├── pages/           # pages (not markdown)
│   ├── scripts/         # scripts of the playground page
│   ├── styles/
│   ├── themes/          # code block themes
│   └── utils/
├── astro.config.mjs
├── astro.sidebar.mjs    # groups and order of the sidebar
└── ec.config.mjs        # code blocks
```

## Building

| Command           | Description                |
| ----------------- | -------------------------- |
| `yarn install`    | install deps               |
| `yarn playground` | build the playground crate |
| `yarn dev`        | start the dev server       |
| `yarn build`      | build the site to `dist/`  |
| `yarn preview`    | preview the build          |

The changelog pages are fetched from the GitHub API during the build (subject to
rate limits).

## Snippets

Rendering a snippet:

```sh
cd scenes
cargo run --release # render all snippets
cargo run --release name-of-snippet
```

The renders are written to `src/assets/scenes/`.

## Playground

The playground page runs the crate in `playground/` as WASM. Needs to be built
once before building the site:

```sh
yarn playground
```

This needs [Rust](https://rustup.rs) and
[wasm-pack](https://github.com/wasm-bindgen/wasm-pack). The output is written to
`src/scripts/playground/pkg/`. The tests of the crate compare the snippets with
their renders in `src/assets/scenes/`:

```sh
cd playground
cargo test
```

## Icons

Icons from [Tabler Icons](https://tabler.io/icons) (MIT).

## Emoji fonts

Used in playground:

- [Twemoji](https://github.com/mozilla/twemoji-colr) by Twitter and Mozilla
  ([CC BY 4.0](https://creativecommons.org/licenses/by/4.0/))
- [Noto Emoji and Noto 3D](https://github.com/googlefonts/noto-emoji) by Google
  ([OFL 1.1](https://openfontlicense.org/open-font-license-official-text/))
- [Fluent 3D](https://github.com/tetunori/fluent-emoji-webfont) by Microsoft and
  Tetsunori Nakayama ([MIT](https://opensource.org/license/mit))
- [FxEmoji](https://github.com/mozilla/fxemoji) by Mozilla
  ([CC BY 4.0](https://creativecommons.org/licenses/by/4.0/))
- [OpenMoji](https://openmoji.org) by HfG Schwäbisch Gmünd
  ([CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/))
- [EmojiTwo](https://emojitwo.github.io) by EmojiOne and EmojiTwo
  ([CC BY 4.0](https://creativecommons.org/licenses/by/4.0/))

## Theme

The code blocks use the syntax colors of
[mdBook](https://github.com/rust-lang/mdBook) (MPL-2.0).
