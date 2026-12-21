# Generator tablic rejestracyjnych

Aplikacja w Ruście (egui) do rysowania polskich tablic rejestracyjnych. Wygląd wzorowany na menu
openOMSI: grafitowe powierzchnie, bursztynowy akcent `#f0a511`, krój Inter.

Uruchomienie: **`Generator tablic.exe`** (nie wymaga instalacji).

## Co potrafi

| Rodzaj | Formaty |
|---|---|
| Zwyczajne, Zabytkowe, Elektryczne, Tymczasowe | jednorzędowa 520×114, dwurzędowa 305×214, zmniejszona 305×114, motocyklowa 190×150, motorowerowa 140×114 |
| Indywidualne, Wojskowe, Służby państwowe | jednorzędowa, dwurzędowa, motocyklowa |
| Badawcze | jednorzędowa, dwurzędowa |
| Sportowe | jednorzędowa, zmniejszona |
| Profesjonalne, Dyplomatyczne | jednorzędowa, dwurzędowa, motocyklowa, motorowerowa |
| **Wzór 1976** (czarne, 1976–2000) | jednorzędowa 520×120, dwurzędowa 290×230 (dyplomatyczna 330×230), motocyklowa 190×150 |

- oznaczenie kraju: euroband (UE) albo flaga PL z lat 2000–2006 (dyplomatyczne – bez pasa),
- lista 452 wyróżników powiatów z wyszukiwarką, województwa, wyróżniki wojska i służb, kody państw na tablicach dyplomatycznych,
- sprawdzanie numeru z zasobami z rozporządzenia i losowanie poprawnych numerów,
- nalepka legalizacyjna / ważności: brak, oznaczone miejsce, naklejona,
- naroża znaków ostre (wzór) albo zaokrąglone jak po tłoczeniu, opcjonalny cień wytłoczenia,
- tablice wzoru 1976: odmiany zwyczajna (czarna), próbna (czerwona, X), cudzoziemska (zielona, I) i dyplomatyczna
  (niebieska, WA + 5 cyfr), 49 województw z wyróżnikami, opcjonalne otwory montażowe,
- eksport PNG (2, 4 lub 8 px/mm, przezroczyste naroża), SVG w milimetrach, kopiowanie do schowka.

Numer spoza zasobów też zostanie narysowany – aplikacja tylko oznaczy go jako fikcyjny.

## Zapis bez otwierania okna

```
"Generator tablic.exe" --zapisz <plik.png|.svg> <rodzaj> <format> <miejsce> <pojazd> [opcje]
```

Przykłady:

```
"Generator tablic.exe" --zapisz sb.png zwyczajne jedno SB 101AU
"Generator tablic.exe" --zapisz so.svg zabytkowe moto SO 82J
"Generator tablic.exe" --zapisz ua.png wojskowe jedno UA 0275 gasienicowy px=8
"Generator tablic.exe" --zapisz kw.png wzor1976 jedno KW U2208 otwory
"Generator tablic.exe" --zapisz cd.png wzor1976 dwu WA 06420 dyplomatyczna
```

Opcje: `flaga`, `euro`, `nalepka`, `bez-nalepki`, `ostre`, `tloczenie`, `zielone`, `gasienicowy`, `px=<piksele na mm>`.
Dla rodzaju `wzor1976` dodatkowo: `probna`, `cudzoziemska`, `dyplomatyczna`, `otwory`.

## Skąd wymiary i krój

Wszystko pochodzi z rozporządzenia Ministra Infrastruktury z 8 listopada 2024 r. w sprawie rejestracji
i oznaczania pojazdów (Dz.U. 2024 poz. 1709), załącznik nr 12:

- rys. 1 – wymiary tablic, rys. 2 – ramka obrzeża, rys. 3–4 – symbole pojazdów zabytkowych,
- rys. 7 – wzory liter i cyfr (trzy rozmiary: 80, 45 i 30 mm), rys. 27 – prostokąty zastępcze,
- rys. 8 – euroband i litery PL, rys. 9–26 – rozmieszczenie znaków w każdej odmianie.

Krój nie jest gotową czcionką z internetu: każdy znak jest zbudowany z prostych i łuków dokładnie wg
tabeli wymiarów z rys. 7 (skrypt `zrodla/narzedzia/kroj.py`).

Czego w rozporządzeniu nie ma, a jest w aplikacji na podstawie opisu i zdjęć: pas z flagą PL (2000–2006),
układ tablic profesjonalnych i badawczych, wygląd naklejonych nalepek. Barwy są przybliżeniem sRGB pól
barwowych z tablicy 2.

## Tablice wzoru 1976

- **Wymiary, barwy, układ numeru, otwory:** zarządzenie Ministra Komunikacji z 15 marca 1976 r. (M.P. 1976 nr 14
  poz. 67). Położenie znaków zmierzono na wzorach z załącznika (zgodność w granicach grubości linii rysunku).
- **Krój znaków:** norma PN-S-73200 (krój szeroki, „niezwężony”: litery 80×54, cyfry 80×43, grubość 10 mm;
  motocyklowe 45×32/28, grubość 7). Obrysy wyciągnięto wektorowo z rysunków w skali z załącznika nr 16 do
  rozporządzenia z 11 grudnia 2017 r. (Dz.U. 2017 poz. 2355) – skrypt `zrodla/narzedzia/wyciagnij_szerokie.py`.
  Że to ten sam krój, potwierdza Dz.U. 1999 nr 59 poz. 632 (zał. 4 pkt 2.10: znaki wg PN-S-73200 poza A, M, W
  i literami zwężonymi).
- **Odtworzone, nie skopiowane:** M (szer. 60 mm, wg rysunku z 1976 r.) i W (przez analogię do M, zgodne ze
  zdjęciami); litera A przyjęta jak w kroju szerokim; w zestawie motocyklowym K i 9 (w źródle uszkodzone)
  zbudowane z proporcji znaków samochodowych. Obrzeże bez białej ramki – tak jak na zachowanych tablicach.
- **Czego nie ma:** tablic tymczasowych z 1981 r. (żółte znaki) i motorowerowych z 1983 r. – nie znalazłem
  dla nich urzędowych rysunków.

## Szablon czcionki – folder `czcionka`

| Plik | Zawartość |
|---|---|
| `TabliceRejestracyjnePL-Samochodowe.ttf` | znaki 80 mm (litery szer. 47 / grub. 9, cyfry 43 / 10) |
| `TabliceRejestracyjnePL-Samochodowe-Tloczone.ttf` | to samo z zaokrąglonymi narożami |
| `TabliceRejestracyjnePL-Motocyklowe.ttf` | znaki 45 mm |
| `TabliceRejestracyjnePL-Motorowerowe.ttf` | znaki 30 mm |
| `TabliceRejestracyjnePL-Wzor1976.ttf` | krój szeroki z czarnych tablic: znaki 80 mm (litery 54 / 10, M i W 60, cyfry 43 / 10) |
| `TabliceRejestracyjnePL-Wzor1976-Motocyklowe.ttf` | krój szeroki 45 mm (litery 32 / 7, cyfry 28) |
| `wzor_znakow_*.svg` | arkusze wzorów z polami znaków |
| `tablice_pl.json` | obrysy wszystkich znaków w milimetrach |

Czcionki TTF można zainstalować w systemie i używać np. w Paint.NET (wielkie litery A–Z bez Q, cyfry).

## Źródła – folder `zrodla`

- `src/tablica.rs` – rodzaje, zasoby numerów, układ znaków; `src/geom.rs` – rysowanie (PNG, SVG);
  `src/main.rs`, `src/motyw.rs` – okno; `src/dane.rs`, `assets/wyrozniki.txt` – słowniki,
- `src/kroj_dane.rs` – krój wygenerowany przez `narzedzia/buduj.py` (Python: shapely, fontTools, opencv, Pillow),
- `narzedzia/wyciagnij_szerokie.py` + `narzedzia/wzory/kroj_szeroki.json` – krój szeroki wyciągnięty z PDF Dz.U. 2017 poz. 2355,
- `zbuduj.ps1` – testy, kompilacja i skopiowanie exe do tego folderu.
