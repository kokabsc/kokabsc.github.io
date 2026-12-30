# Kokab Scientific Collaboration website

The website at <https://kokabsc.github.io>. An [Axum](https://github.com/tokio-rs/axum)
server renders [Leptos](https://leptos.dev) components to HTML from the content files
in [`src/data/`](src/data). The only script on the page switches between
light and dark mode.

GitHub Pages serves files and cannot run a server, so the same pages are also exported as
static files and published there.

## Update the website

All content is in `src/data/`; no Rust code needs to change.

| File | Content |
| --- | --- |
| `team.yaml` | the Team page |
| `publications.yaml` | the Publications page |
| `site.yaml` | everything else |

1. Edit the file.
2. Run `cargo run` and open <http://127.0.0.1:8080>. Refresh the page after each edit to
   the YAML or the stylesheet.
3. Commit and push to `main`. GitHub Actions builds and publishes the site.

A mistake stops the build and leaves the published site as it was. The message gives the
field, and the line where its entry starts:

```text
Error: invalid content in src/data/team.yaml, at `founders.people[0].github`

Caused by:
    founders.people[0]: `github.com/oshaughn` is not a web address starting with https:// or http:// at line 20 column 7
```

### Common changes

**Add a person**: in `team.yaml`, add an entry under `founders.people` or `members.people`.
Only `name` is required. For a photo, put the file in `assets/people/` and give its name as
`image`; without one, the page shows initials. There can be any number of `links`. When a
member leaves, move the entry to `past_members.people`. `role`,
`affiliation` and `biography` are accepted, but not shown.

```yaml
- name: Full Name
  website: https://example.org
  github: https://github.com/example
  links:
    - label: INSPIRE
      url: https://inspirehep.net/authors/1
```

**Add a project**: in `site.yaml`, add an entry under `software.projects`.

```yaml
- name: Project
  description: One sentence.
  logo: project.svg
  repository: https://github.com/kokabsc/project
  documentation: https://project.readthedocs.io
```

The logo is a file in `static/logos/`. If it needs another version for dark mode, name
that one in `logo_dark`.

**Add a publication**: in `publications.yaml`, add an entry under `papers`. The newest is shown
first. `date` is the day the journal published it or, for a preprint, the day it was first
submitted to arXiv.

```yaml
- title: Title of the paper
  authors: [First Author, Second Author]
  date: 2026-05-04
  venue: Physical Review D
  arxiv: https://arxiv.org/abs/0000.00000
  doi: https://doi.org/10.0000/example
```

**Remove anything**: delete its entry. A page without entries disappears, along with the
links to it.

## Content reference

Fields in **bold** are required. Others may be left out or blank. Unknown fields are
errors.

In `site.yaml`:

| Block | Fields |
| --- | --- |
| `metadata` | **`title`**, **`description`**, **`url`**, **`language`** |
| `collaboration` | **`name`**, `footer` |
| `navigation[]` | **`label`**, **`url`** |
| `hero` | **`introduction`**, `links[]`, `waveform` |
| `hero.waveform` | **`mass_1`**, **`mass_2`** (solar masses), **`start_frequency`** (Hz), **`caption`**, **`axis_label`** |
| `research` | **`title`**, `introduction`, `areas[]`: **`title`**, **`image`** (a file in `static/research/`), `description` |
| `software` | **`title`**, `introduction`, `projects[]` |
| `software.projects[]` | **`name`**, **`description`**, `logo`, `logo_dark`, `repository`, `documentation`, `website` |

In `team.yaml` and `publications.yaml`, where the first row of each is the top of the file:

| File | Block | Fields |
| --- | --- | --- |
| `team.yaml` | | **`title`**, `introduction`, **`founders`**, **`members`** and **`past_members`**: **`title`**, `people[]` |
| `team.yaml` | `*.people[]` | **`name`**, `role`, `affiliation`, `biography`, `image`, `website`, `github`, `orcid`, `google_scholar`, `links[]` |
| `publications.yaml` | | **`title`**, `introduction`, `papers[]` |
| `publications.yaml` | `papers[]` | **`title`**, **`authors[]`**, **`date`**, `venue`, `arxiv`, `doi`, `pdf` |

Every `links[]` entry has a **`label`** and a **`url`**. A `url` there or in `navigation`
is a web address starting with `https://` or `http://`, or a page of the website: `/`,
`/research`, `/people`, `/software` or `/publications`.

## Design

The home page has two glowing black holes, laid out like the GWKokab logo; every other page is plain
type on an empty background. The black holes are calculated, not painted:
`tools/black_holes.py` follows light through the curved space around a black hole onto the
gas that orbits it.

Lines and marks have the logo's colors: orange (`#fd7014`), but red (`#e0242f`) on the research
and publications pages and amber (`#ffb52e`) on the team page. Backgrounds are a warm charcoal
or cream, and the text is softer than white or black.

Colors are at the top of `static/style.css`. To change the pictures, edit
`PICTURES` in `tools/black_holes.py` and run `python3 tools/black_holes.py`, which needs
numpy and Pillow and writes to `static/black-holes/`. The website itself needs no Python.

The pictures on the research page are computed too, by `tools/research_pictures.py`, from
simple models. They are illustrations, not data or results.

## Development

Needs Rust 1.88 or newer.

| Command | Result |
| --- | --- |
| `cargo run` | starts the server, reading the content again for each request |
| `cargo run --release` | starts the server for production, reading the content once |
| `cargo run -- export` | writes the static website to `dist/` |

Run them from the repository's root. The server listens on `127.0.0.1:8080`; set the
`ADDRESS` environment variable to change that, for example `ADDRESS=0.0.0.0:80`. A
deployed server needs `src/data/`, `static/` and `assets/` in its working directory.

| Path | Purpose |
| --- | --- |
| `src/data/` | content |
| `src/content.rs` | loading and validation of the content |
| `src/page.rs` | the pages and their addresses |
| `src/server.rs` | Axum routes |
| `src/export.rs` | static export |
| `src/components/` | Leptos components, and the light and dark mode script |
| `src/waveform.rs` | the inspiral curve on the home page |
| `static/` | stylesheet, logo, font, icons and black holes, served as they are |
| `tools/black_holes.py` | draws the black holes |
| `tools/research_pictures.py` | draws the pictures of the research page |
| `assets/people/` | original profile photos |

To publish on GitHub Pages, the repository's **Settings → Pages → Source** must be set to
**GitHub Actions**.

The collaboration's logo is `static/logo.svg`: two bodies inside circles of dots,
whose sizes trace the waves the bodies send out, with colours fading to red in the troughs. `static/favicon.png`, with two arcs instead
of the dots because it is small, and `static/social.jpg` are made from it. The logos in `static/logos/` come from the repositories of the projects.
The font, Source Sans 3, is under the SIL Open Font License.
