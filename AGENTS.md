# Instructions for AI agents

## Commits (Conventional Commits)

- **Always** use the [Conventional Commits](https://www.conventionalcommits.org/) format in this repository: `<type>[optional scope]: <short description>`, e.g.:
  - `feat(content): add article about local AI models`
  - `fix(media): preserve EXIF orientation for cover images`
  - `ci: cache Cargo artifacts in deploy workflow`
  - `docs: update README deployment section`
  - `chore: initial commit`
- Common prefixes: `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`.
- Write the description in the first line in lowercase and the imperative mood, without a trailing period.

## Checks before committing

- Before committing, run `mise run test` (`cargo fmt --check`, `cargo clippy`, `cargo test`), `mise run build` and `git diff --check`.
- Do not commit the `dist/` or `target/` directories (they are in `.gitignore`).

## Content and publishing

- New posts go to `content/<slug>/index.pl.md` (and optionally `index.en.md`). Mark unfinished articles with `draft = true`.
- Do not use em dashes (`—`) in Polish posts, including front matter, image captions and lists. Prefer a comma, colon, period or conjunction; where a dash is really needed, use a spaced en dash (` – `). Do not swap every em dash for an en dash mechanically. Number ranges use an en dash without spaces (`8–16`).
- A push to `main` runs `.github/workflows/deploy.yml`, which builds the site and publishes `./dist` to GitHub Pages (`https://blog.cyntler.com`).
- Texts and media in `content/` are protected by copyright (`All Rights Reserved` in `LICENSE`).
