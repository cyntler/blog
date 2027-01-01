# Instrukcje dla agentów

## Commity (Conventional Commits)

- W tym repozytorium **zawsze** używaj formatu [Conventional Commits](https://www.conventionalcommits.org/): `<typ>[opcjonalny zakres]: <krótki opis>`, np.:
  - `feat(content): add article about local AI models`
  - `fix(media): preserve EXIF orientation for cover images`
  - `ci: cache Cargo artifacts in deploy workflow`
  - `docs: update README deployment section`
  - `chore: initial commit`
- Typowe prefiksy: `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`.
- Opis w pierwszej linii pisz z małej litery, w trybie rozkazującym, bez kropki na końcu.

## Weryfikacja przed commitem

- Przed commitem uruchom `mise run test` (`cargo fmt --check`, `cargo clippy`, `cargo test`), `mise run build` oraz `git diff --check`.
- Nie commituj katalogów `dist/` ani `target/` (są w `.gitignore`).

## Treści i publikacja

- Nowe wpisy trafiają do `content/<slug>/index.pl.md` (i opcjonalnie `index.en.md`). Niedokończone artykuły oznaczaj `draft = true`.
- Push na `main` uruchamia `.github/workflows/deploy.yml`, który buduje stronę i publikuje `./dist` na GitHub Pages (`https://blog.cyntler.com`).
- Teksty i media w `content/` są objęte zastrzeżeniem praw autorskich (`All Rights Reserved` w `LICENSE`).
