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

## Theme

The code blocks use the syntax colors of
[mdBook](https://github.com/rust-lang/mdBook) (MPL-2.0).
