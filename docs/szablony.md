# Wybór szablonu

30 grudnia 2026 r. Gemini Neon porównał 12 darmowych motywów dla Zoli, Hugo i Astro. Uzupełniłem to porównanie o Blank Magazine i sprawdziłem układ z jednym wpisem demonstracyjnym po polsku i angielsku. Punktem odniesienia był prosty nagłówek na [cyntler.com](https://cyntler.com/).

## Decyzja

Najlepiej dopasowany gotowy motyw z pierwszej dwunastki to [Tabi](https://github.com/welpo/tabi). Ma dobry kontrast, obsługuje tłumaczenia i pozwala wrócić do ustawień systemowych. Dwie kolejne propozycje to [PaperMod](https://github.com/adityatelange/hugo-PaperMod) z polskimi etykietami oraz [AstroPaper](https://github.com/satnaing/astro-paper) z narzędziami do tworzenia podglądów wpisów w mediach społecznościowych.

Wizualnie najlepiej sprawdził się [Blank Magazine](https://github.com/codesign2020/blank-magazine/tree/f0d103f75759f9c00b7ae3f8a4d7453f97b43aa2). Na liście wszystkie wpisy mają ten sam układ: zdjęcie, tytuł i krótki wstęp. Każdy kolejny tekst trafia na początek. W samym wpisie kolumna tekstu ma do 720 px, a okładka i galeria do 928 px przy domyślnej wielkości pisma.

Układ zaadaptowałem w szablonach MiniJinja i CSS, zachowując [licencję MIT](../static/licenses/blank-magazine.txt). Własny generator w Ruście grupuje sąsiadujące zdjęcia już podczas parsowania Markdown. Dzięki temu autor wstawia zdjęcia w dowolnym miejscu tekstu, w każdej wersji językowej osobno. Do zbudowania strony wystarcza Cargo.

## Porównanie

W tabeli są odnośniki do kodu i przykładów oraz uwagi istotne dla tego projektu. Uwagi dotyczą sprawdzonych wersji motywów i ich demonstracji. Dodatkowe funkcje można uzyskać przez konfigurację lub zmianę szablonów.

| Motyw | Silnik | Co przemawia za wyborem | Co trzeba dostosować |
| --- | --- | --- | --- |
| [Tabi](https://github.com/welpo/tabi) · [demo](https://welpo.github.io/tabi/) | Zola | Przełącznik języków, odsyłacze hreflang, kontrastowy wariant monochromatyczny | Polski słownik i galerie pomiędzy akapitami |
| [Serene](https://github.com/isunjn/serene) · [demo](https://serene-demo.pages.dev/) | Zola | Oszczędny układ i powiększanie zdjęć | Połączenie tłumaczeń, siatka zdjęć i trwały wybór motywu |
| [Apollo](https://github.com/not-matthias/apollo) · [demo](https://not-matthias.github.io/apollo/) | Zola | Trzy tryby kolorystyczne i prosty skład tekstu | Nawigacja PL/EN i metadane dla tłumaczeń |
| [Duckquill](https://codeberg.org/daudix/duckquill) · [demo](https://duckquill.daudix.one/) | Zola | Wielojęzyczność i jawne trzy tryby | Uproszczenie nagłówka i polskie etykiety |
| [PaperMod](https://github.com/adityatelange/hugo-PaperMod) · [demo](https://adityatelange.github.io/hugo-PaperMod/) | Hugo | Polskie tłumaczenie, dane strukturalne i oszczędne skrypty | Powrót do trybu systemowego oraz galeria |
| [Congo](https://github.com/jpanther/congo) · [demo](https://jpanther.github.io/congo/) | Hugo | Obsługa PL/EN, przetwarzanie zdjęć i dane strukturalne | Ułatwienie wyboru trybu systemowego na telefonie |
| [Typo](https://github.com/tomfran/typo) · [demo](https://tomfran.github.io/typo-wiki/) | Hugo | Zwarta strona tekstowa, niewielkie arkusze stylów | Ręczny wybór motywu, przełączanie języków i zdjęcia |
| [Hugo Bear Blog](https://github.com/janraasch/hugo-bearblog) · [demo](https://janraasch.github.io/hugo-bearblog/) | Hugo | Bardzo mała strona bez skryptów w demonstracji | Wyróżniona okładka, przełączniki i wygodne oglądanie zdjęć |
| [AstroPaper](https://github.com/satnaing/astro-paper) · [demo](https://astro-paper.pages.dev/) | Astro | Dobre wsparcie artykułów technicznych, generowanie grafik Open Graph | Powiązanie wersji językowych i galeria w Markdown |
| [Astro Micro](https://github.com/trevortylerlee/astro-micro) · [demo](https://astro-micro.vercel.app/) | Astro | Osobne przyciski dla trzech trybów kolorystycznych | Tłumaczenia i ograniczenie dodatkowych skryptów |
| [Astro Cactus](https://github.com/chrismwilliams/astro-theme-cactus) · [demo](https://astro-cactus.chriswilliams.dev/) | Astro | Mało skryptów w demonstracji i przetwarzanie obrazów | Nawigacja po tłumaczeniach i układ wyróżnionego wpisu |
| [Astro Chiri](https://github.com/the3ash/astro-chiri) · [demo](https://chiri.the3ash.com/) | Astro | Optymalizacja zdjęć i wbudowane powiększenie | Grupowanie zdjęć w siatkę i obsługa PL/EN |
| [Blank Magazine](https://github.com/codesign2020/blank-magazine) · [podgląd](https://github.com/codesign2020/blank-magazine/blob/main/images/full-home.jpg) | Hugo | Szeroka okładka, przejrzysta hierarchia i galerie z lokalnych plików | Lato, motywy, PL/EN i wykrywanie zdjęć w samej treści |

## Typografia i identyfikacja

Logo w dwóch wariantach, favicon i ikona dla urządzeń Apple pochodzą ze strony Damiana Cyntlera. [Lato](https://fontsource.org/fonts/lato) jest przechowywane lokalnie z [licencją OFL](../static/licenses/lato.txt). Font ma polskie znaki, dwie grubości i osobne kroje kursywne.

| Kontrast względem tła | Jasny | Ciemny |
| --- | ---: | ---: |
| Nagłówki | 18,26∶1 | 16,41∶1 |
| Tekst artykułu | 10,68∶1 | 12,59∶1 |
| Data, czas czytania i podpisy | 5,55∶1 | 8,13∶1 |

## Sprawdzenie gotowego układu

30 grudnia 2026 r. w lokalnym podglądzie sprawdziłem stronę główną i artykuł w obu językach na 13 szerokościach od 320 do 1920 px. Żadna z 52 kombinacji nie wymagała przewijania całej strony w poziomie. Długie wiersze kodu można przewijać wewnątrz bloku.

Mobilny Lighthouse 13.9.1 w symulacji 412 × 823 px dał czterem stronom po 100/100 w kategoriach wydajności, dostępności, dobrych praktyk i SEO. Największy element strony pojawił się po około 1,28 s na stronie głównej i 1,65 s w artykule. Wskaźnik przesunięć układu (CLS) wyniósł 0. Pomiary dotyczą przykładowego wpisu na lokalnym serwerze. Warto powtórzyć je po wdrożeniu na docelowej domenie.
