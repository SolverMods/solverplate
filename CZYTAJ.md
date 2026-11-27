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

- oznaczenie kraju: euroband (UE) albo flaga PL z lat 2000–2006 (dyplomatyczne – bez pasa),
- lista 452 wyróżników powiatów z wyszukiwarką, województwa, wyróżniki wojska i służb, kody państw na tablicach dyplomatycznych,
- sprawdzanie numeru z zasobami z rozporządzenia i losowanie poprawnych numerów,
- nalepka legalizacyjna / ważności: brak, oznaczone miejsce, naklejona,
- naroża znaków ostre (wzór) albo zaokrąglone jak po tłoczeniu, opcjonalny cień wytłoczenia,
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
```

Opcje: `flaga`, `euro`, `nalepka`, `bez-nalepki`, `ostre`, `tloczenie`, `zielone`, `gasienicowy`, `px=<piksele na mm>`.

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

Nie ma tablic systemu z 1976 r. (czarnych) – miały inny krój, którego rozporządzenie nie opisuje.

## Szablon czcionki – folder `czcionka`

| Plik | Zawartość |
|---|---|
| `TabliceRejestracyjnePL-Samochodowe.ttf` | znaki 80 mm (litery szer. 47 / grub. 9, cyfry 43 / 10) |
| `TabliceRejestracyjnePL-Samochodowe-Tloczone.ttf` | to samo z zaokrąglonymi narożami |
| `TabliceRejestracyjnePL-Motocyklowe.ttf` | znaki 45 mm |
| `TabliceRejestracyjnePL-Motorowerowe.ttf` | znaki 30 mm |
| `wzor_znakow_*.svg` | arkusze wzorów z polami znaków |
| `tablice_pl.json` | obrysy wszystkich znaków w milimetrach |

Czcionki TTF można zainstalować w systemie i używać np. w Paint.NET (wielkie litery A–Z bez Q, cyfry).

## Źródła – folder `zrodla`

- `src/tablica.rs` – rodzaje, zasoby numerów, układ znaków; `src/geom.rs` – rysowanie (PNG, SVG);
  `src/main.rs`, `src/motyw.rs` – okno; `src/dane.rs`, `assets/wyrozniki.txt` – słowniki,
- `src/kroj_dane.rs` – krój wygenerowany przez `narzedzia/buduj.py` (Python: shapely, fontTools, opencv, Pillow),
- `zbuduj.ps1` – testy, kompilacja i skopiowanie exe do tego folderu.
