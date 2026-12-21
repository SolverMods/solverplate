# SolverPlate – generator polskich tablic rejestracyjnych

Darmowa aplikacja do tworzenia polskich tablic rejestracyjnych zgodnych z rozporządzeniem
(Dz.U. 2024 poz. 1709, zał. 12). Krój znaków odtworzony z wymiarów z rozporządzenia, bez instalacji.

![Podgląd](podglad.png)

## Pobierz

| System | Plik |
|---|---|
| 🪟 Windows | [generator-tablic-windows-x64.exe](https://github.com/SolverMods/solverplate/releases/latest/download/generator-tablic-windows-x64.exe) |
| 🐧 Linux | [generator-tablic-linux-x64.tar.gz](https://github.com/SolverMods/solverplate/releases/latest/download/generator-tablic-linux-x64.tar.gz) |
| 🔤 Czcionki TTF | [czcionki-tablice-pl.zip](https://github.com/SolverMods/solverplate/releases/latest/download/czcionki-tablice-pl.zip) |

Wszystkie wersje: [Releases](https://github.com/SolverMods/solverplate/releases) · Pomoc i propozycje: **[Discord](https://discord.gg/eRCjjx6Kt)**

## Funkcje

- **Rodzaje tablic:** zwyczajne, indywidualne, zabytkowe, elektryczne, tymczasowe, badawcze,
  sportowe, profesjonalne, dyplomatyczne, wojskowe i służb państwowych.
- **Tablice wzoru 1976 (czarne):** zwyczajne, próbne, cudzoziemskie i dyplomatyczne, z szerokim krojem
  wg PN-S-73200 i układem ze wzorów z M.P. 1976 nr 14 poz. 67.
- **Formaty:** jednorzędowa, dwurzędowa, zmniejszona, motocyklowa, motorowerowa.
- **Numery:** 452 wyróżniki powiatów z wyszukiwarką, sprawdzanie zgodności z zasobami i losowanie poprawnych numerów.
- **Wygląd:** euroband lub flaga PL (2000–2006), nalepka legalizacyjna, ostre lub tłoczone naroża, efekt wytłoczenia.
- **Eksport:** PNG (do 8 px/mm, przezroczyste naroża), SVG w milimetrach, kopiowanie do schowka.
- **Wiersz poleceń:** zapis bez otwierania okna, np.
  `generator-tablic --zapisz sb.png zwyczajne jedno SB 101AU px=8`

Szczegóły (wszystkie opcje, źródła wymiarów, czcionki): [CZYTAJ.md](CZYTAJ.md).

## Uruchomienie

- **Windows:** pobierz `.exe` i uruchom.
- **Linux:** `tar -xzf generator-tablic-linux-x64.tar.gz && ./generator-tablic` (okna zapisu wymagają GTK3).

## Kompilacja ze źródeł

```sh
cd zrodla
cargo build --release
```

Nowa wersja: wypchnij tag `vX.Y.Z` – GitHub Actions zbuduje Windows i Linux i opublikuje wydanie.
