# blog

Static blog in Polish and English. A generator written in Rust builds HTML from Markdown, prepares images and creates RSS feeds. The result can be served from any static file hosting.

**Live site:** https://blog.cyntler.com

## Requirements

- [mise](https://mise.jdx.dev/), which installs the Rust version pinned in [`mise.toml`](mise.toml)
- C compiler, needed to build the WebP library

## Getting started

```sh
mise install
mise run serve
```

Open the [Polish](http://127.0.0.1:4173/) or [English](http://127.0.0.1:4173/en/) page. After saving changes, refresh the tab and the preview rebuilds the files. Use `PORT=8080 mise run serve` to change the port, and Ctrl+C to stop the server.

## Commands

| Command | Description |
| --- | --- |
| `mise run serve` | Preview locally, with a rebuild on page refresh. |
| `mise run build` | Build the production version in `dist/`. |
| `mise run test` | Check formatting, run Clippy and the integration tests. Requires the `rustfmt` and `clippy` components. |

## Adding a post

1. Create a directory, e.g. `content/after-rehearsal/`.
2. Add `index.pl.md`, `index.en.md` or both. Two files in one directory are translations of the same article. They can have different URLs, titles and dates.
3. Put images next to the text and reference them with relative paths.
4. Refresh the preview. Posts are listed from the newest, all in the same layout.

A minimal `index.en.md` consists of a TOML header and the content. The title is rendered as `h1`, so start the first section with `##`.

```markdown
+++
title = "After rehearsal"
description = "A few sentences about recording the first rehearsal in a small room."
date = "2026-12-30"
+++

I left the microphone on the windowsill.

## First listen

The rain is the clearest thing on the recording.
```

| Optional header field | Description |
| --- | --- |
| `slug = "after-rehearsal"` | URL segment. Defaults to the directory name. Lowercase letters a–z, digits and hyphens are allowed. The names `en`, `fonts`, `licenses` and `media` are reserved. |
| `updated = "2026-12-31"` | Modification date, equal to or later than the publication date. |
| `cover = "room.jpg"` | Cover image, JPG only. A post without a cover looks different from the others on the list. Add alternative text as well. |
| `cover_alt = "Microphone on the windowsill of a rehearsal room"` | Cover description in the language of the post. |
| `draft = true` | Skips this language version during the build, including the preview, RSS and sitemap. A future date alone does not hide a post. |
| `allow_html = true` | Allows raw HTML, including scripts. Use it only for trusted content. |

The Polish site is at `/` and the English one at `/en/`. The site language determines the interface, date format and reading time. Both lists show all articles. If a translation is missing, both versions show the existing content, marked in HTML with its own `lang`. Such a copy points to the original as its canonical URL and is not included in the sitemap.

## Markdown and images

The parser supports CommonMark and GitHub Flavored Markdown extensions, including tables, task lists, links, strikethrough and alerts. Footnotes, description lists, emoji, highlights, superscript, subscript and `$x^2$` and `$$…$$` formulas are also available. Code blocks with a language name, e.g. `rust` or `js`, are highlighted during the build. Formulas are rendered as MathML.

Two or more consecutive images on separate lines form a gallery. Blank lines between images are allowed, while text separates galleries. An image inside a sentence or a link keeps its usual role.

```markdown
![Synthesizer keys in sunlight](keys.png "Sound source")
![Effect pedal on a wooden desk](delay.png "Source of the repeats")
```

The text in square brackets is the alternative text, and the optional text in quotes is the caption. Clicking an image opens the full frame, arrow keys and swipes change the image, and Esc closes the view. Without scripts, images open through regular links.

The generator creates responsive WebP variants of local JPEG, PNG and static WebP files. It also sets dimensions, corrects EXIF rotation and prepares a 1200 × 630 JPEG cover preview. AVIF, GIF, APNG and animated WebP files keep their original format. Local SVG images are rejected, because this format is reserved for the logo. Addresses starting with `/`, `https://` or `http://` are used without processing. Shared files can be placed in `static/` and linked from the site root.

A regular link to an attachment, e.g. `[Download the code](examples/delay.js)` or `[Notes](rehearsal.pdf#page=2)`, includes a file from the article directory. Both translations can point to the same file. Popular image, audio and video formats, PDF and ZIP files, and selected code and data formats are supported. See the `ATTACHMENTS` constant in [`src/media.rs`](src/media.rs) for the full list. Files not referenced by any published post stay in the source directory.

## Deployment

Every push to `main` runs the [deploy workflow](.github/workflows/deploy.yml), which tests and builds the site and publishes `dist/` to GitHub Pages.

The author, titles, descriptions and domain are set in [`blog.toml`](blog.toml). The domain can be overridden for a single build. It must point to the domain root, without a subpath.

```sh
SITE_URL=https://blog.cyntler.com mise run build
```

The domain is used in canonical URLs, `hreflang`, Open Graph, JSON-LD data, `robots.txt`, `sitemap.xml` and the `/rss.xml` and `/en/rss.xml` feeds. Changing it requires rebuilding the site.

When using a different host:

- Publish the contents of `dist/` including the licenses directory. The generator recreates `dist/` on every successful build.
- Set `/404.html` and `/en/404.html` as error pages with the HTTP 404 status.
- Cache files in `/media/` for a long time, as their names depend on their content. For HTML, CSS and scripts, enable revalidation and compression.

## Project structure

| Path | Contents |
| --- | --- |
| [`content/`](content/) | Articles and their media |
| [`src/content.rs`](src/content.rs) | Reading posts and validating metadata |
| [`src/markdown.rs`](src/markdown.rs) | Rendering text, code and formulas |
| [`src/markdown/gallery.rs`](src/markdown/gallery.rs) | Grouping images into galleries |
| [`src/media.rs`](src/media.rs) | Processing images and reusing up-to-date variants |
| [`src/site.rs`](src/site.rs) | Linking translations and generating pages, metadata and XML |
| [`src/bin/serve.rs`](src/bin/serve.rs) | Local preview server, not part of the published site |
| [`templates/`](templates/) | MiniJinja views and [interface labels](templates/labels.toml) |
| [`static/`](static/) | Stylesheets, scripts for the theme, favicons and gallery, logo variants, fonts and licenses |
| [`tests/`](tests/) | Tests of the whole generator on temporary posts |

`dist/` and `target/` are generated and not tracked by Git.

## Documentation

- [Comparison of free templates](docs/szablony.md) (in Polish)
- [Instructions for AI agents](AGENTS.md)

## License

The source code is available under the MIT License. The content in `content/` and personal branding assets, such as logos and favicons, are All Rights Reserved. Third-party materials retain their respective licenses. See [LICENSE](LICENSE).
