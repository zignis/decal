# Decal documentation site

[![Built with Starlight](https://astro.badg.es/v2/built-with-starlight/tiny.svg)](https://starlight.astro.build)

## Layout

```
docs/
├── examples/            # example crates
├── public/
├── scenes/              # renders the snippets
├── snippets/            # decal! snippets for docs
├── src/
│   ├── assets/scenes/   # rendered snippets
│   ├── components/
│   ├── content/docs/    # doc pages
│   ├── styles/
│   └── themes/          # code block themes
├── astro.config.mjs
└── ec.config.mjs
```

## Building

| Command        | Description               |
| -------------- | ------------------------- |
| `yarn install` | install deps              |
| `yarn dev`     | start the dev server      |
| `yarn build`   | build the site to `dist/` |
| `yarn preview` | preview the build         |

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

## Theme

The code blocks use the syntax colors of
[mdBook](https://github.com/rust-lang/mdBook) (MPL-2.0).
