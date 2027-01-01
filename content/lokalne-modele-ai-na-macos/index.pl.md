+++
title = "Lokalne modele AI na macOS. Co jest czym i od czego zacząć"
description = "LM Studio, Ollama, llama.cpp, MLX, OpenCode, Orca — za co odpowiada każde z tych narzędzi, ile RAM-u potrzeba i jak uruchomić pierwszy lokalny model na Macu."
date = "2026-12-28"
updated = "2026-12-31"
slug = "lokalne-modele-ai-na-macos"
cover = "cover.jpg"
cover_alt = "Mac Studio na ciemnym drewnianym biurku z zapaloną białą diodą na froncie"
+++

Kto próbuje uruchomić model językowy na własnym Macu, szybko trafia na długą listę nazw: LM Studio, Ollama, `llama.cpp`, OpenCode, Hermes, T3 Code, Orca, herdr, Bionic. W dyskusjach padają jedna obok drugiej, więc łatwo uznać te programy za bezpośrednich konkurentów i zacząć szukać „tego najlepszego”.

W praktyce większość z nich rozwiązuje inne problemy i układa się w konkretne warstwy. Poniżej opisuję, za co odpowiada każda z nich, czym da się zastąpić poszczególne elementy, ile pamięci naprawdę potrzeba i jak uruchomić pierwszy lokalny model na macOS.

![Schemat pięciu warstw lokalnego AI na macOS: od pliku modelu, przez silnik i backend, po agenta i orkiestrator](warstwy.png "Pięć warstw lokalnego stosu — od pliku z wagami po pracę wielu agentów")

## Model i program, który go uruchamia

Sam **model** jest po prostu plikiem z wagami. Waży od kilku do kilkudziesięciu gigabajtów i bez dodatkowego oprogramowania nic z nim nie zrobimy. Otwarte modele, które można pobrać i uruchomić u siebie, publikują między innymi Alibaba (**Qwen**), Google (**Gemma**), Mistral (**Devstral**, przeznaczony do programowania) czy OpenAI (**`gpt-oss`**).

Na komputerach domowych niemal zawsze korzysta się z modeli po **kwantyzacji** (najczęściej 4-bitowej), która mocno zmniejsza zapotrzebowanie na pamięć przy niewielkiej stracie jakości. Coraz częściej spotyka się też architekturę *Mixture of Experts* (MoE) — przykładowo zapis `35B-A3B` oznacza 35 mld parametrów łącznie, ale tylko około 3 mld aktywnych przy generowaniu każdego tokenu. Taki model nadal musi się zmieścić w RAM-ie jako całość, ale odpowiada znacznie szybciej niż gęsty model o podobnym rozmiarze.

> Do pracy z kodem często poleca się dziś Qwena. W [grudniowym teście Fora Soft](https://www.forasoft.com/blog/article/best-local-llm-for-coding) Qwen4-35B-A3B zaliczył 86,1% prób i wyprzedził siedem innych modeli lokalnych, choć przy 12 zadaniach trudno mówić o rozstrzygającym wyniku.

Obliczenia wykonuje **silnik**. Na Macu w grę wchodzą zwykle dwa:

- **`llama.cpp`** — korzysta z plików `GGUF`, jest bardzo dojrzały i działa również na Windowsie oraz Linuksie.
- **`MLX`** — przygotowany przez Apple specjalnie dla własnych procesorów. Korzysta bezpośrednio ze zunifikowanej pamięci Apple Silicon, więc na Macu zwykle działa szybciej i oszczędniej niż odpowiedniki `GGUF`.

Często wymieniany `vLLM` powstał z myślą o serwerach z kartami graficznymi i w domu raczej się nie przyda. Silnika nie instaluje się zresztą ręcznie — dostarcza go **backend**, czyli program, który pobiera modele, ładuje je do pamięci i wystawia lokalne API (zgodne ze standardem OpenAI) dla innych aplikacji.

Z backendów najłatwiej zacząć od **[LM Studio](https://lmstudio.ai/)**, bo ma zwykłe okno, wyszukiwarkę modeli, podgląd zużycia pamięci i wbudowany czat. **[Ollama](https://ollama.com/)** robi w zasadzie to samo, tyle że głównie z terminala i ma otwarty kod. Na macOS jest jeszcze **[oMLX](https://omlx.ai/)** — lekki serwer MLX działający z paska menu, który zapisuje przetworzony kontekst (*KV cache*) na dysku SSD. Dzięki temu w długiej sesji model nie musi za każdym razem przeliczać całej rozmowy od początku.

> [!NOTE]
> Jedno wyjaśnienie, bo te trzy nazwy regularnie się mylą: **Llama** to rodzina modeli Mety, **`llama.cpp`** to silnik obliczeniowy, a **Ollama** to backend.

## Agent, czyli model z dostępem do plików

W czacie model może co najwyżej napisać, co należałoby zmienić w kodzie. Żeby sam otworzył plik, wprowadził poprawkę, uruchomił testy i sprawdził, czy program działa, potrzebuje *agenta* — w tekstach po angielsku nazywanego zwykle *harness*. Taka współpraca wymaga od modelu i backendu poprawnej obsługi wywoływania narzędzi (*tool calling*), bo agent przekazuje modelowi strukturę komend, a nie tylko zwykły tekst.

Wybór zależy głównie od tego, za co już płacimy. Subskrybenci Claude mają do dyspozycji **Claude Code**, a użytkownicy ChatGPT — **Codexa**. **[OpenCode](https://opencode.ai/)** nie jest przywiązany do jednego producenta: obsługuje ponad 75 dostawców oraz lokalne serwery modeli, więc do eksperymentów na własnym komputerze pasuje najlepiej. **Hermes Agent** od Nous Research ma inne zadanie — zapamiętuje wcześniejsze sesje i buduje własną bazę wiedzy, więc bliżej mu do osobistego asystenta niż do narzędzia programisty.

Zamieszanie wprowadza też **LM Studio Bionic**. Nazwa sugeruje nową wersję LM Studio, a to oddzielna aplikacja, w której backend i agent są połączone pod jednym dachem. Współpracuje z modelami otwartymi, więc bywa wygodną alternatywą dla zestawu OpenCode + LM Studio.

## Tu wkracza orkiestrator

Aplikacje takie jak **T3 Code**, **Orca** i **[herdr](https://herdr.dev/)** służą do pilnowania kilku agentów naraz. Samych agentów trzeba mieć zainstalowanych osobno — najczęściej jako narzędzia CLI.

- **T3 Code** zbiera w jednym oknie między innymi Claude Code, Codexa i OpenCode, a postęp prac można podejrzeć także w przeglądarce i na telefonie.
- **Orca** daje każdemu agentowi własną kopię roboczą repozytorium (*git worktree*), dzięki czemu dwa agenty mogą równolegle pracować nad tym samym projektem i nie nadpisują sobie zmian.
- **herdr** działa w terminalu i najszybciej odnajdą się w nim użytkownicy `tmux`.

Przy jednym projekcie i jednym agencie taki program niewiele wnosi. Zaczyna mieć sens, gdy pracujemy równolegle nad kilkoma zadaniami albo chcemy w jednym miejscu przełączać się między modelami z chmury i lokalnymi. Wystarczy wtedy np. odpowiednio skonfigurowana Orca z OpenCode (agentem niezależnym od dostawcy) i LM Studio (źródłem modeli otwartych).

| Scenariusz | Wystarczający zestaw |
| :--- | :--- |
| Prywatny czat offline | LM Studio + model MLX |
| Lokalny agent do jednego projektu | LM Studio (lub oMLX) + OpenCode albo LM Studio Bionic |
| Kilka zadań naraz, chmura + lokalnie | Orca (lub T3 Code / herdr) + OpenCode + LM Studio |

## Ile pamięci potrzeba do pracy z modelami lokalnymi?

O tym, jaki model w ogóle da się uruchomić, przesądza RAM. macOS domyślnie oddaje układowi graficznemu [około trzech czwartych pamięci](https://insiderllm.com/guides/best-local-llms-mac-2026/) i w tym limicie musi się zmieścić zarówno sam model, jak i **kontekst** — czyli cały tekst, który model bierze pod uwagę podczas generowania odpowiedzi (w pamięci trzymany jako *KV cache*). Reszta zostaje dla systemu, przeglądarki i edytora.

Do zwykłej rozmowy wystarcza 8–16 tysięcy tokenów. Agent czyta pliki, diffy i wyniki poleceń z terminala, więc sensowne minimum to około 64 tysiące. Ustawienia domyślne w backendach bywają dużo niższe i trzeba je zwiększyć ręcznie.

Warto też pamiętać o **przepustowości pamięci**. Podczas generowania odpowiedzi model przy każdym tokenie musi odczytać swoje wagi z RAM-u, więc ten sam plik będzie wyraźnie szybszy na układzie z serii Pro, Max lub Ultra niż na bazowym M1–M4 — nawet przy identycznej pojemności pamięci.

Przy modelach w wersji 4-bitowej zacząłbym od takiego podziału:

| Pamięć RAM | Model na start (4-bit) | Realne zastosowanie |
| :--- | :--- | :--- |
| 16 GB | Gemma 4 12B | Czat, pytania techniczne, małe fragmenty kodu |
| 24 GB | gpt-oss-20b | Czat, dłuższy kontekst, proste zadania na plikach |
| 32–36 GB | Qwen3.8-27B | Regularna praca z kodem i lokalny agent |
| 48 GB i więcej | Qwen4-35B-A3B | Szybki agent z dużym kontekstem (64 tys. tokenów) |

![MacBook Pro z ciemnym terminalem i krawędź Maca Studio połączone czarnym przewodem na drewnianym biurku](stanowisko.jpg "Lokalny backend i agent na jednym biurku")
![Zbliżenie na aluminiową krawędź i czarną klawiaturę laptopa w ciepłym świetle z okna](offline.jpg "Wszystkie obliczenia w pamięci zunifikowanej, bez połączenia z siecią")

## Pierwsze uruchomienie

Potrzebny jest Mac z procesorem Apple Silicon (M1 lub nowszym) i macOS co najmniej 14. LM Studio zaleca minimum 16 GB RAM-u.

1. Pobierz [LM Studio](https://lmstudio.ai/). Jeśli masz je od dawna, zaktualizuj program przynajmniej do wersji `0.4.31` — we wcześniejszych Qwen4 w formacie MLX nie radził sobie poprawnie z używaniem narzędzi.
2. Znajdź w wyszukiwarce model z tabeli powyżej. Jeżeli jest dostępny w formacie **MLX**, wybierz ten wariant zamiast GGUF.
3. Załaduj model i ręcznie ustaw długość kontekstu (8–16 tys. do czatu albo 64 tys. do pracy z agentem).
4. Zadaj kilka pytań z dziedziny, na której dobrze się znasz. Szybko zobaczysz, na ile możesz mu ufać.
5. Wyłącz Wi-Fi i zapytaj jeszcze raz — model powinien odpowiadać dokładnie tak samo jak wcześniej.

Do samego czatu nic więcej nie potrzeba. Jeśli model ma pracować na plikach w repozytorium, zwiększ długość kontekstu, włącz w LM Studio lokalny serwer i zainstaluj OpenCode:

```bash
curl -fsSL https://opencode.ai/v2/install | bash
cd ~/twoj-projekt
opencode
```

Po wpisaniu `/models` na liście powinny pojawić się modele wystawione przez LM Studio.

> [!TIP]
> Na początek uruchom agenta na kopii projektu lub osobnej gałęzi Git, bo zmienia pliki naprawdę. Na Macu z 16 GB RAM-u etap z agentem lepiej na razie pominąć — kontekst potrzebny do sensownej pracy z kodem raczej się tam nie zmieści.

## Czy warto?

Do trudnych, wieloetapowych zadań modele w chmurze (Claude Code, Codex, Grok Build czy Antigravity) nadal dają zwykle lepsze wyniki i wymagają mniej ręcznego pilnowania. Lokalny model ma jednak konkretne miejsce w codziennej pracy: przydaje się, gdy pliki nie powinny opuszczać komputera, nie ma dostępu do internetu albo w płatnej usłudze skończył się limit.

---

*Pierwotna wersja tego tekstu ukazała się w [wątku na X](https://x.com/cyntler/status/2137555873106907310). Jeśli używasz lokalnych modeli na co dzień, daj tam znać, jakich i na jakim sprzęcie.*
