# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

The website of the Kokab Scientific Collaboration: Leptos components rendered to HTML on the server (no WASM or hydration), served by Axum or exported as static files for GitHub Pages. `README.md` has the content reference and how to make common content changes; keep it in step with changes to content fields or design.

## Commands

Run from the repository's root, as content, stylesheet and images are read from the working directory.

```sh
cargo run                        # server at 127.0.0.1:8080 (ADDRESS=host:port to change)
cargo run --locked -- export     # writes dist/, deleting what was there
cargo test --locked              # CI runs this and the export
cargo test --locked checks_dates # one test, by name
cargo clippy --locked --all-targets -- -D warnings
cargo fmt --check
```

A debug server reads the YAML and `static/` again for each request, so those edits show on refresh. Changes to Rust, including the content's structure, and to `src/components/theme.js` (compiled in with `include_str!`) need a restart.

`tools/*.py` draw the pictures in `static/black-holes/` and `static/research/`. They need numpy and Pillow, and are run by hand; the build doesn't use them.

## Architecture

`Website::load` (`main.rs`) reads and validates everything, then either `server.rs` or `export.rs` renders it through the same `components::render(website, page)`. A change to what is served usually has to work in both: for example, profile photos have a route in one and are written to `dist/photos/` by the other.

**Content** (`src/content.rs`) is the schema of `src/data/`: `site.yaml` (via the private `General` struct), `team.yaml` and `publications.yaml`, combined into `Site`. Validation happens during deserialization, so that errors carry the field path and line:
- Every struct has `deny_unknown_fields`; removing or renaming a field means changing the YAML and README too.
- Strings use checked newtypes made by `checked_string!` (`Text`, `WebUrl`, `LinkTarget`, `Date`, file names that must exist), not `String`.
- Optional fields use `deserialize_with = "blank"` and lists `"blank_list"`, so that an empty `key:` equals no key.

**Pages** (`src/page.rs`): the `Page` enum is the only list of pages, and gives routes, exported file names, valid internal links and `<body data-page>`, which the stylesheet uses. The team page is `Page::People` at `/people`, though it is titled "Team". Adding a page means a variant there, `Site::has`, and `components::render`. A page for which `Site::has` is false is not rendered, and links to it are dropped from the navigation and the home page.

**Styles** are all in `static/style.css`, with colors as custom properties at the top using `light-dark()`. Dark is the default; `theme.js` sets `data-theme` on `<html>` and remembers the reader's choice. Prefer child combinators (`.people > ul`) for lists: link rows are nested `<ul>`s and external links contain an `<svg>`, which descendant selectors also match.

In components, large or branching views end in `.into_any()`: without it the nested Leptos types can overflow the compiler's limit (E0275).

## Deployment

Every push to `main` is tested, exported and published by `.github/workflows/deploy.yml`. This needs the repository to be public (the organization is on GitHub's free plan) and **Settings → Pages → Source** set to **GitHub Actions**. Making the repository private turns Pages off, and making it public again does not turn it back on.
