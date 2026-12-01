# Gałąź

Ezoteryczny, Turing-zupełny język programowania koła naukowego KoNaR. Programy
piszesz w plikach `.konar`, kompilator zamienia je na LLVM IR, a potem na
obiekt, który jest linkowany przez `cc` albo `clang` do zwykłego programu
wykonywalnego. Bez interpretera, bez maszyny wirtualnej, bez litości.

Ma jedną wartość — 64-bitowe słowo — oraz surowe
wskaźniki. Tekst jest wyłącznie umową: to adres bajtów zakończonych zerem.
Możesz pisać po dowolnym adresie, czytać dowolny bajt i modyfikować własny
stos. Jeśli to zrobisz źle, proces dostanie `SIGSEGV`.

## Szybki start

Potrzebujesz:

- Rust 1.88+ (wydanie 2024),
- LLVM 23.1 wraz z nagłówkami i bibliotekami (`llvm-config` w `PATH`),
- `cc` albo `clang` do linkowania.

Skompiluj kompilator:

```
cargo build --release
```

Uruchom program:

```
cargo run --release -- examples/hello.konar
```

Albo zbuduj samodzielny plik wykonywalny:

```
cargo run --release -- build examples/hello.konar -o hello
./hello
```

## Zasady języka

- Jedna linijka to jedna komenda: `komenda argumenty;`.
- Każda komenda kończy się średnikiem `;`, jak w C. Brak średnika to błąd kompilacji.
- Wcięcia nie mają znaczenia, służą tylko czytelności.
- Puste linijki oraz `#` po białym znaku są pomijane.
- Średnik w tekście `wypisz`/`szczur_mówi` jest zwykłym znakiem, dopóki nie jest ostatni; końcowy średnik uzyskasz, pisząc `;;`.
- Każda wartość to `i64`. Arytmetyka zawija się modulo 2⁶⁴.
- Zmienne tworzysz przez `ustaw`, a czytasz przez `$nazwa`.
- `&nazwa` daje adres komórki zmiennej; `&"tekst"` daje adres literału.
- Samotny identyfikator w wyrażeniu (`abc`) jest literałem tekstowym.
- `*wyrażenie` wczytuje 64-bitowe słowo spod adresu.
- Wyrażenia znają `+ - * / %`, porównania, `& | ^`, `<< >>`, `! ~` i nawiasy.
- Nie ma typów. `dodaj` na wskaźniku przesuwa adres o liczbę bajtów.
- Nie ma zakresów. Wszystkie zmienne są globalne.
- as god intended.

### Sterowanie

```text
powtórz 3;
  wypisz raz;
koniec;

dopóki $x < 10;
  dodaj x 1;
koniec;

jeśli $x == 10;
  wypisz dziesięć;
inaczej;
  wypisz nie dziesięć;
koniec;
```

Dostępne są też `przerwij` (wyjście z pętli), `dalej` (następny obieg) oraz
`wyjdz <kod>` (natychmiastowe zakończenie procesu).

### Pamięć i wskaźniki

```text
alokuj bufor 64;        # calloc(64, 1), adres w $bufor
pisz $bufor 42;         # zapis 64-bitowego słowa
czytaj x $bufor;        # odczyt 64-bitowego słowa
pisz_bajt $bufor 65;    # zapis jednego bajtu
czytaj_bajt b $bufor;   # odczyt jednego bajtu
dlugosc n $bufor;       # strlen
wypisz_tekst $bufor;    # puts
wypisz_bajt 65;         # putchar
wczytaj_bajt b;         # getchar (EOF = -1)
wypisz_hex $bufor;      # printf("0x%llx")
zwolnij $bufor;         # free
```

`alokuj` zeruje pamięć i zgłasza błąd przy ujemnym rozmiarze. Wszystkie
odczyty i zapisy przez `czytaj`/`pisz` są `volatile` i mają wyrównanie 1,
więc kompilator nie poskłada ich w dziwny sposób. Wskaźniki są zwykłymi
liczbami: możesz je dodawać, odejmować, porównywać i wpisywać w nie inne
wskaźniki.

Przykład `examples/bf.konar` to interpreter Brainfucka napisany w całości w
Gałęzi. Skoro język potrafi uruchomić Brainfucka, jest Turing-zupełny.

### Bezpieczeństwo

Nie ma go.

## Komendy

Pełna lista komend z opisem, składnią i przykładem jest w pliku
[`DOKUMENTACJA.md`](DOKUMENTACJA.md). Plik jest generowany z jednego źródła w
`src/docs.rs`, więc `pomoc` w programie i dokumentacja zawsze mówią to samo.

W programie `.konar`:

```text
pomoc;            # lista wszystkich komend
pomoc losuj;      # opis jednej komendy
```

Z terminala:

```
cargo run --release -- dokumentacja > DOKUMENTACJA.md
cargo run --release -- pomoc
cargo run --release -- pomoc losuj
```

## Interfejs wiersza poleceń

```
galaz <plik.konar> [opcje]        skompiluj i uruchom
galaz run <plik.konar> [opcje]    to samo
galaz build <plik.konar> -o plik  zbuduj samodzielny program
galaz obj <plik.konar> -o plik.o  zapisz obiekt LLVM
galaz ir <plik.konar> [-o plik]   wypisz LLVM IR
galaz dokumentacja                wypisz Markdown z komendami
galaz pomoc [komenda]             wypisz pomoc języka
```

Opcje:

- `--ziarno N` — ziarno `srand` (domyślnie czas),
- `--zachowaj` — zostaw pliki tymczasowe i wypisz ich ścieżkę,
- `--cc PROGRAM` — kompilator C do linkowania (domyślnie `cc`, potem `clang`).

## Struktura projektu

| Plik | Zawartość |
| --- | --- |
| `src/ast.rs` | Drzewo składniowe: program, komendy, wyrażenia, operatory. |
| `src/parser.rs` | Lexer wyrażeń, parser bloków i walidacja zmiennych. |
| `src/codegen.rs` | Generator LLVM IR przez inkwell: zmienne, pętle, libc, wskaźniki i obsługa sygnałów. |
| `src/link.rs` | Emisja obiektu dla natywnej architektury i wywołanie `cc`. |
| `src/docs.rs` | Jedno źródło prawdy dla `pomoc` i `DOKUMENTACJA.md`. |
| `src/jokes.rs` | Szczur, dymek i zawijanie tekstu. |
| `src/error.rs` | Wspólny typ błędu z numerem linii. |
| `src/main.rs` | CLI i orkiestracja kompilacji. |
| `examples/` | Programy przykładowe, w tym interpreter Brainfucka. |
| `LICENSE` | Tekst licencji Apache License 2.0. |
| `NOTICE` | Atrybucja oryginalnej implementacji i autora. |

Kompilator nie ma zależności poza `inkwell`. LLVM wykonuje całą brudną
robotę, a my tylko udajemy, że wiemy, co robimy.

## Znane dziwactwa

- `wypisz` zawsze dokłada znak nowej linii, bo `printf` jest zbyt cywilizowany.
- `wypisz` traktuje `$` jako interpolację liczby; żeby wypisać dolara, napisz `\$`.
- `%` w tekście `wypisz` jest escapowany do `%%`, więc nie zjesz formatu.
- `wypisz a;b;` wypisze `a;b`; ostatni średnik jest terminatorem, nie tekstem.
- `losuj` przy odwróconym zakresie kończy program błędem runtime.
- Dzielenie przez zero i `INT64_MIN / -1` kończą program błędem runtime.
- `nomad` wywołuje dokładnie jedną komendę i zawsze dopisuje
  `Stan Nomada: nie jeździ`.
- `wezwij_szczura` ma 20% szans na błąd runtime. Szczur nie negocjuje.
- `szczur_mówi` nie interpoluje zmiennych; to tekst dosłowny.
- Kolejność deklaracji w LLVM jest posortowana, więc `ir` jest powtarzalny.

## Zastosowanie AI

Projekt został zrobiony przez Deepseeka. Dziękujemy więc Chińczykom, za stałe wsparcie naszego koła naukowego KoNaR.

## Historia i licencja

Pierwotna wersję Gałęzi napisał **Damian Rados**: interpreter w Pythonie z
komendami `wypisz`, `ustaw`, `dodaj`, `losuj`, `wybierz`, `powtórz`,
`szczur_mówi`, `nomad` i `wezwij_szczura`.

Obecna wersja jest niezależnym kompilatorem AOT do LLVM, przepisanym w Rust.

Kod obecnej wersji jest udostępniany na licencji **Apache License 2.0**
(pełny tekst w pliku [`LICENSE`](LICENSE)).
