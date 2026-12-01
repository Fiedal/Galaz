# Gałąź

Profesjonalny język programowania koła KoNaR. Programy piszesz w plikach `.konar`, a interpreter (`galaz.py`) wykonuje je linijka po linijce. Język jest mały specjalnie: całą dokumentację widać na jednej stronie, a nową komendę dodaje się w kilku linijkach Pythona. Dokumentacja komend jest zapisana w kodzie i sama się generuje (patrz sekcja *Dokumentacja i pomoc*).

## Szybki start

Potrzebujesz Pythona 3. Zapisz program w pliku, np. `test.konar`, i uruchom:

```
python src/galaz.py test.konar
```

Wszystkie pliki z kodem (`galaz.py`, `custom.py`, `rdzen.py`) leżą w folderze `src/` i muszą zostać razem.

## Przykładowy program

```
# komentarz zaczyna się od # i musi być na początku linijki
wybierz gosc Nomad|Sarah|Hefajstos
losuj punkty 1 100
wypisz Dziś gościem koła jest: $gosc
powtórz 3
  dodaj punkty 10
  wypisz Punkty: $punkty
koniec
szczur_mówi Chrup chrup
nomad wypisz Pozdrawiam
pomoc losuj
```

## Zasady języka

- Jedna linijka to jedna komenda: `komenda argumenty`.
- Wcięcia nie mają znaczenia, służą tylko czytelności.
- Puste linijki i linijki zaczynające się od `#` są pomijane.
- Zmienne tworzysz komendą `ustaw`, a w tekście odwołujesz się do nich przez `$nazwa`.
- Wartość to liczba całkowita albo tekst.

## Komendy

Pełna lista komend (opis, składnia i przykład każdej z nich) jest w pliku [`src/DOKUMENTACJA.md`](src/DOKUMENTACJA.md). Plik jest generowany automatycznie z docstringów w kodzie, więc odpowiada temu, co interpreter faktycznie potrafi.

W samym programie `.konar` to samo wypiszesz komendą `pomoc` (lista wszystkich komend) albo `pomoc <komenda>` (opis jednej komendy).

## Struktura projektu

Kod leży w folderze `src/`.

| Plik | Zawartość |
| --- | --- |
| `rdzen.py` | Słowniki `komendy`, `zmienne` i `dokumentacja`, dekorator `@komenda`, funkcje `wartosc()`, `parsuj_doc()` i `opisz()`. Wspólna baza dla pozostałych plików. |
| `galaz.py` | Podstawowe  komendy, `pomoc` i funkcja `wykonaj()` czytająca program i obsługująca `powtórz`. To ten plik uruchamiasz. |
| `custom.py` | Customowe komendy: `szczur_mówi`, `nomad`, `wezwij_szczura`. Tu dopisujemy kolejne żarty. |
| `generuj_docs.py` | Generator dokumentacji: zbiera opisy komend i zapisuje `DOKUMENTACJA.md`. |
| `DOKUMENTACJA.md` | Wygenerowana lista komend. Nie edytuj jej ręcznie, uruchom generator. |

Interpreter ładuje `custom.py` przy starcie (`import custom` w `galaz.py`), więc każda komenda zarejestrowana w tym pliku od razu działa w programach `.konar`.

## Dokumentacja i pomoc

Dokumentacja komendy to jej **docstring**, czyli tekst w potrójnych cudzysłowach tuż pod `def`. Dekorator `@komenda` odczytuje go przy rejestracji komendy, więc opis zawsze leży obok kodu i nie da się o nim zapomnieć. Format jest stały:

```python
@komenda("dodaj")
def _(arg):
    """Dodaje wartość do zmiennej.
    składnia: dodaj <zmienna> <wartość>
    przykład: dodaj punkty 5
    """
    nazwa, w = arg.split()
    zmienne[nazwa] += wartosc(w)
```

- **Pierwsza linijka** to opis komendy.
- **`składnia:`** to wzór użycia (z polskimi znakami, inaczej linijka jest pomijana).
- **`przykład:`** to jeden przykład użycia.

Z tego korzystają dwie rzeczy:

- Komenda `pomoc` w programach `.konar` (`pomoc` albo `pomoc wypisz`).
- Generator: `python generuj_docs.py` zapisuje plik `DOKUMENTACJA.md` (w repo: `src/DOKUMENTACJA.md`) z tabelą komend pogrupowanych według plików (`galaz.py` jako komendy podstawowe, `custom.py` jako customowe). Uruchamiaj go z folderu `src/` po dodaniu lub zmianie komend i **zawsze przed pushem**.

`powtórz` nie jest zwykłą komendą (obsługuje je `wykonaj()`), więc jest opisana osobno funkcją `opisz()` w `galaz.py`.

## Jak dodać własną komendę

W `custom.py` napisz funkcję z dekoratorem `@komenda("nazwa")` i docstringiem w formacie powyżej. Funkcja dostaje jeden argument: tekst, który w programie stoi po nazwie komendy.

```python
from rdzen import komenda, zmienne

@komenda("przykladowa_komenda")
def _(arg):
    """Przykład tworzenia komend.
    składnia: przykładowa_komenda <komunikat>
    przykład: przykładowa_komenda Cześć koło
    """
    print(f"Przykładowa_komenda: {arg}")
```

W programie:

```
przykładowa_komenda Cześć koło
```

Potem odpal `python generuj_docs.py` (z folderu `src/`), a Twoja komenda pojawi się w `src/DOKUMENTACJA.md` i w `pomoc`.

Przydatne rzeczy z `rdzen.py`:

- `zmienne`: słownik ze wszystkimi zmiennymi programu (`zmienne["x"] = 5`).
- `wartosc(s)`: zamienia napis na wartość (nazwa zmiennej, liczba całkowita albo zwykły tekst).
- `komendy`: słownik wszystkich zarejestrowanych komend (używa go `nomad`).
- `dokumentacja`: słownik opisów komend (używa go `pomoc`).

Ważne: nie przypisuj od nowa `komendy = {}`, `zmienne = {}` ani `dokumentacja = {}` w innych plikach, bo powstałby osobny słownik i wszystko się rozjedzie. Modyfikować (`komendy[x] = ...`) można bez problemu.

## Znane błędy

Lista rzeczy, które na razie nie działają tak, jak można by oczekiwać. Część z nich to po prostu brakujące funkcje.

### Błędy Pythona

- `dodaj` na nieistniejącej zmiennej: `KeyError`. Najpierw trzeba dać `ustaw`.
- `dodaj` tekstu do liczby (albo odwrotnie): `TypeError`.
- `dodaj imie Jan Kowalski` (więcej niż dwa słowa): `ValueError`. Komenda przyjmuje dokładnie dwa słowa i nie ma jeszcze cudzysłowów, więc nie da się dodać tekstu ze spacją.
- `ustaw x` bez wartości, `wybierz x` bez opcji, `losuj` ze złą liczbą argumentów albo z nieliczbami: `ValueError`.
- `losuj x 10 1` (początek większy niż koniec): `ValueError`.
- `powtórz` bez liczby albo z tekstem zamiast liczby (`powtórz abc`): `ValueError`.
- `galaz.py` uruchomiony bez nazwy pliku: `IndexError`. Nieistniejący plik: `FileNotFoundError`. Rozszerzenie `.konar` nie jest sprawdzane.

### Zmienne i tekst

- **Nie da się ustawić tekstu równego nazwie istniejącej zmiennej.** `wartosc()` najpierw szuka zmiennej, więc po `ustaw Jan 5` komenda `ustaw imie Jan` zapisze `5`, a nie tekst `Jan`.
- **Nazwa zmiennej może być liczbą.** `ustaw 5 3` tworzy zmienną o nazwie `5`, a potem każde `5` w programie oznacza `3`.
- **Brak liczb dziesiętnych.** `ustaw x 3.5` zapisuje tekst `"3.5"`, a nie liczbę, więc `dodaj x 1` skończy się `TypeError`.
- **Zmienne o podobnych nazwach.** `wypisz` podmienia zmienne po kolei, w kolejności ich tworzenia. Jeśli istnieją `x` i `xd`, to `$xd` może zostać przerobione jako wartość `x` + litera `d`.
- **`szczur_mówi` nie podmienia zmiennych.** `szczur_mówi Wynik to $x` wypisze dosłownie `$x`, w przeciwieństwie do `wypisz`.
- **Zmienne są globalne.** Nie ma zakresów, więc `nomad` i pętle widzą i zmieniają te same zmienne.

### Pętle i wykonywanie

- **Numery linii w błędach wewnątrz `powtórz` są złe.** Ciało pętli jest wykonywane jako osobny fragment, więc komunikat `linia N` liczy od początku fragmentu, a nie od początku pliku.
- **`nomad powtórz 3` nie działa.** `powtórz` jest obsługiwane w `wykonaj()`, a nie w słowniku `komendy`, więc `nomad` go nie widzi.
- **Komentarze tylko na początku linijki.** `wypisz hej # komentarz` wypisze też `# komentarz`.
- **Pętla czyta tylko pierwsze słowo rozdzielone spacją.** Tabulator zamiast spacji po `powtórz` albo `koniec` może pomylić wyszukiwanie końca pętli.

### Dokumentacja i `pomoc`

- **Parser docstringów jest dosłowny.** Linijka `skladnia:` (bez `ł`) albo `przyklad:` (bez `ł`) jest po cichu ignorowana. Opis dłuższy niż jedna linijka jest obcinany do pierwszej, a przy kilku linijkach `przykład:` zostaje tylko ostatnia.
- **Docstring bez pierwszej linijki z opisem** daje pusty wiersz w tabeli i na liście `pomoc`. Generator o tym nie ostrzega.
- **`DOKUMENTACJA.md` nie aktualizuje się sam.** Trzeba ręcznie uruchomić `generuj_docs.py` (przed każdym pushem), a plik zapisuje się w folderze, z którego go odpalasz, a nie w folderze skryptu, więc odpalaj go z `src/`.
- **Zarejestrowanie dwóch komend o tej samej nazwie** po cichu nadpisuje zarówno komendę, jak i jej opis.

### Komendy customowe

- `szczur_mówi` zawija tekst co 30 znaków, a bardzo długie słowa są łamane w środku.

## Pomysły na przyszłość

- Cudzysłowy w argumentach (`dodaj imie " Kowalski"`), żeby dało się operować na tekstach ze spacjami.
- Wspólna funkcja podmiany zmiennych dla wszystkich komend wypisujących.
- Własne komunikaty zamiast tracebacków (opakowanie wykonywania komend w `try/except`).
- Ostrzeżenie w generatorze przy komendach bez opisu.
- Instalacja przez `pip` i komenda `galaz program.konar` w terminalu.
