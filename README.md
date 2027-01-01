# Blog Damiana Cyntlera

Statyczny blog po polsku i angielsku. Generator w Ruście buduje HTML z Markdown, przygotowuje zdjęcia i tworzy kanały RSS. Gotową stronę można umieścić na zwykłym hostingu plików statycznych.

## Uruchomienie

[W pliku `mise.toml`](mise.toml) znajdziesz wersję Rusta i wszystkie zadania projektu. Do budowania potrzebny jest kompilator C dla biblioteki WebP.

Zainstaluj [mise](https://mise.jdx.dev/), a następnie w katalogu projektu zainstaluj wskazaną wersję Rusta i uruchom podgląd.

```sh
mise install
mise run serve
```

Otwórz [polską](http://127.0.0.1:4173/) lub [angielską](http://127.0.0.1:4173/en/) stronę. Po zapisaniu zmian odśwież kartę. Podgląd sam przebuduje pliki. Port można zmienić przez `PORT=8080 mise run serve`. Zatrzymaj serwer skrótem Ctrl+C.

| Polecenie | Wynik |
| --- | --- |
| `mise run serve` | Lokalny podgląd z przebudową po odświeżeniu strony. |
| `mise run build` | Wersja produkcyjna w `dist/`. |
| `mise run test` | Kontrola formatowania, Clippy i testy integracyjne. Wymaga komponentów `rustfmt` i `clippy`. |

## Nowy wpis

1. Utwórz katalog, np. `content/po-probie/`.
2. Dodaj plik `index.pl.md`, `index.en.md` albo oba. Dwa pliki w jednym katalogu to tłumaczenia tego samego artykułu. Mogą mieć inne adresy, tytuły i daty.
3. Umieść zdjęcia obok tekstu i odwołuj się do nich przez względne ścieżki.
4. Odśwież podgląd. Wpisy układają się na liście od najnowszego, wszystkie w tym samym układzie.

Minimalny plik `index.pl.md` ma nagłówek TOML i treść. Tytuł strony trafia do `h1`, dlatego pierwszą sekcję warto rozpocząć od `##`.

```markdown
+++
title = "Po próbie"
description = "Kilka zdań o nagrywaniu pierwszej próby w małej sali."
date = "2026-12-30"
+++

Zostawiłem mikrofon na parapecie.

## Pierwszy odsłuch

W nagraniu najlepiej słychać deszcz.
```

| Opcjonalne pole w nagłówku | Znaczenie |
| --- | --- |
| `slug = "po-probie"` | Fragment adresu. Domyślnie nazwa katalogu. Dozwolone są małe litery a–z, cyfry i łączniki. Nazwy `en`, `fonts`, `licenses` i `media` są zarezerwowane. |
| `updated = "2026-12-31"` | Data modyfikacji, równa dacie publikacji lub późniejsza. |
| `cover = "sala.jpg"` | Okładka, tylko JPG. Pole jest opcjonalne, ale wpis bez okładki wygląda na liście inaczej niż pozostałe. Dołącz tekst alternatywny. |
| `cover_alt = "Mikrofon na parapecie sali prób"` | Opis okładki w języku tego wpisu. |
| `draft = true` | Pomija tę wersję językową podczas budowania, również w podglądzie, RSS i mapie strony. Sama data w przyszłości nie ukrywa wpisu. |
| `allow_html = true` | Zezwala na surowy HTML, także skrypty. Używaj wyłącznie w zaufanej treści. |

Polska strona jest pod `/`, angielska pod `/en/`. Język strony decyduje o interfejsie, dacie i czasie czytania. Obie listy pokazują wszystkie artykuły. Jeśli brakuje tłumaczenia, w obu wersjach widać istniejącą treść, oznaczoną w HTML jej własnym `lang`. Taka kopia wskazuje oryginał jako adres kanoniczny i nie trafia do mapy strony.

## Markdown i zdjęcia

Parser obsługuje CommonMark i rozszerzenia GitHub Flavored Markdown, m.in. tabele, listy zadań, linki, przekreślenia i alerty. Są też przypisy, listy definicji, emoji, wyróżnienia, indeksy górne i dolne oraz wzory `$x^2$` i `$$…$$`. Kod w blokach z nazwą języka, np. `rust` lub `js`, jest kolorowany podczas budowania. Wzory trafiają do HTML jako MathML.

Dwa lub więcej kolejnych obrazów w osobnych wierszach tworzy galerię. Dopuszczalne są puste linie między zdjęciami. Tekst rozdziela galerie. Obraz w zdaniu albo wewnątrz linku zachowuje swoją funkcję.

```markdown
![Klawisze syntezatora w słońcu](keys.png "Źródło dźwięku")
![Efekt na drewnianym biurku](delay.png "Źródło powtórzeń")
```

Tekst w nawiasach kwadratowych to opis alternatywny. Opcjonalny tekst w cudzysłowie jest podpisem. Kliknięcie otwiera pełny kadr, strzałki i gest przesunięcia zmieniają obraz, a Esc zamyka podgląd. Bez skryptów zdjęcia otwierają się przez zwykłe odnośniki.

Generator tworzy responsywne warianty WebP dla lokalnych JPEG, PNG i statycznych WebP. Ustawia też wymiary, koryguje obrót EXIF i przygotowuje podgląd okładki JPEG 1200 × 630. AVIF, GIF, APNG i animowane WebP zachowują oryginalny format. Lokalne obrazy SVG są odrzucane, bo ten format jest zarezerwowany dla logo. Adresy zaczynające się od `/`, `https://` lub `http://` są używane bez przetwarzania. Wspólne pliki można umieścić w `static/` i linkować od korzenia witryny.

Zwykły link do załącznika, np. `[Pobierz kod](przyklady/delay.js)` lub `[Notatki](proba.pdf#page=2)`, dołącza plik z katalogu artykułu. Oba tłumaczenia mogą wskazać ten sam plik. Obsługiwane są popularne formaty obrazów, dźwięku i wideo, pliki PDF, ZIP oraz wybrane formaty kodu i danych. Pełna lista znajduje się w stałej [`ATTACHMENTS`](src/media.rs). Pliki, których nie wskazuje żaden opublikowany wpis, pozostają w katalogu źródłowym.

## Publikacja

W [blog.toml](blog.toml) ustaw nazwę autora, tytuły i opisy oraz docelową domenę. Domyślna wartość `https://blog.cyntler.com` jest założeniem. Można ją nadpisać na czas budowania. Adres powinien wskazywać na główny katalog domeny, bez podścieżki.

```sh
SITE_URL=https://blog.cyntler.com mise run build
```

Opublikuj zawartość `dist/` wraz z katalogiem licencji. Generator odtwarza ten katalog przy każdym udanym budowaniu. Na hostingu ustaw strony błędu `/404.html` i `/en/404.html` z kodem HTTP 404. Pliki w `/media/` mają nazwy zależne od zawartości, więc można je długo przechowywać w pamięci podręcznej. Dla HTML, CSS i skryptów warto włączyć sprawdzanie aktualności oraz kompresję po stronie serwera.

Domena jest używana w adresach kanonicznych, `hreflang`, Open Graph, danych JSON-LD, `robots.txt`, `sitemap.xml` i kanałach `/rss.xml` oraz `/en/rss.xml`. Zmiana domeny wymaga ponownego zbudowania strony.

## Struktura

- [src/content.rs](src/content.rs) czyta wpisy i sprawdza metadane.
- [src/markdown.rs](src/markdown.rs) składa tekst, kod i wzory, a [moduł galerii](src/markdown/gallery.rs) grupuje zdjęcia.
- [src/media.rs](src/media.rs) przetwarza zdjęcia i ponownie wykorzystuje aktualne warianty.
- [src/site.rs](src/site.rs) łączy tłumaczenia i generuje strony, metadane oraz XML.
- [src/bin/serve.rs](src/bin/serve.rs) to lokalny serwer podglądu. Nie jest częścią publikowanej strony.
- [templates/](templates/) zawiera widoki MiniJinja i [etykiety interfejsu](templates/labels.toml).
- [static/](static/) zawiera arkusze stylów, skrypty motywu, favikony i galerii, warianty logo, fonty i licencje.
- [tests/](tests/) sprawdza działanie całego generatora na tymczasowych wpisach.

Dodatkowe informacje zawiera [porównanie darmowych szablonów](docs/szablony.md).
