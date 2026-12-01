# Dokumentacja komend

Plik generowany przez `galaz dokumentacja`. Nie edytuj ręcznie.

Każda komenda kończy się `;`. Jedna komenda na linię.

## Podstawowe

| Komenda | Opis | Składnia | Przykład |
|---|---|---|---|
| `ustaw` | Tworzy lub nadpisuje zmienną 64-bitową. | `ustaw <zmienna> <wyrażenie>;` | `ustaw x 10;` |
| `dodaj` | Dodaje wartość do istniejącej zmiennej (zawija 64 bity). | `dodaj <zmienna> <wyrażenie>;` | `dodaj punkty 5;` |
| `wypisz` | Wypisuje tekst; $zmienna wstawia liczbę. | `wypisz <tekst>;` | `wypisz Punkty: $punkty;` |
| `wypisz_tekst` | Wypisuje tekst spod adresu, aż do zera. | `wypisz_tekst <adres>;` | `wypisz_tekst $gosc;` |
| `losuj` | Losuje liczbę z zakresu domkniętego. | `losuj <zmienna> <od> <do>;` | `losuj x 1 100;` |
| `wybierz` | Losuje jeden tekst z listy rozdzielonej \| i zapisuje jego adres. | `wybierz <zmienna> <a>\|<b>\|...;` | `wybierz gosc Nomad\|Sarah\|Hefajstos;` |

## Sterowanie

| Komenda | Opis | Składnia | Przykład |
|---|---|---|---|
| `powtórz` | Powtarza blok do 'koniec' podaną liczbę razy. | `powtórz <wyrażenie>; ... koniec;` | `powtórz 3;` |
| `dopóki` | Powtarza blok, dopóki warunek jest niezerowy. | `dopóki <warunek>; ... koniec;` | `dopóki $x < 10;` |
| `jeśli` | Wykonuje blok, gdy warunek jest niezerowy; opcjonalny 'inaczej'. | `jeśli <warunek>; ... [inaczej; ...] koniec;` | `jeśli $x == 0;` |
| `inaczej` | Blok alternatywny dla 'jeśli'. | `inaczej; ... koniec;` | `inaczej;` |
| `koniec` | Kończy blok 'powtórz', 'dopóki' albo 'jeśli'. | `koniec;` | `koniec;` |
| `przerwij` | Wychodzi z najbliższej pętli. | `przerwij;` | `przerwij;` |
| `dalej` | Przechodzi do następnego obiegu pętli. | `dalej;` | `dalej;` |
| `wyjdz` | Kończy program z podanym kodem wyjścia. | `wyjdz <kod>;` | `wyjdz 0;` |

## Pamięć i wskaźniki

| Komenda | Opis | Składnia | Przykład |
|---|---|---|---|
| `alokuj` | Rezerwuje wyzerowaną pamięć i zapisuje jej adres. | `alokuj <zmienna> <bajty>;` | `alokuj q 16;` |
| `zwolnij` | Zwraca pamięć z 'alokuj' do systemu. | `zwolnij <adres>;` | `zwolnij $q;` |
| `czytaj` | Wczytuje 64-bitowe słowo spod adresu do zmiennej. | `czytaj <zmienna> <adres>;` | `czytaj y $p;` |
| `czytaj_bajt` | Wczytuje jeden bajt spod adresu do zmiennej. | `czytaj_bajt <zmienna> <adres>;` | `czytaj_bajt b $p;` |
| `pisz` | Zapisuje 64-bitowe słowo pod adres. | `pisz <adres> <wartość>;` | `pisz $p 42;` |
| `pisz_bajt` | Zapisuje najmłodszy bajt wartości pod adres. | `pisz_bajt <adres> <wartość>;` | `pisz_bajt $p 65;` |
| `dlugosc` | Liczy bajty tekstu do pierwszego zera. | `dlugosc <zmienna> <adres>;` | `dlugosc n $s;` |
| `wypisz_bajt` | Wypisuje jeden bajt (putchar). | `wypisz_bajt <wartość>;` | `wypisz_bajt 65;` |
| `wczytaj_bajt` | Wczytuje jeden bajt (getchar, EOF = -1). | `wczytaj_bajt <zmienna>;` | `wczytaj_bajt b;` |
| `wypisz_hex` | Wypisuje liczbę szesnastkowo. | `wypisz_hex <wartość>;` | `wypisz_hex $p;` |

## Customowe

| Komenda | Opis | Składnia | Przykład |
|---|---|---|---|
| `nomad` | Wywołuje inną komendę i wypisuje stan Nomada. | `nomad <komenda> <argumenty>;` | `nomad wypisz Pozdrawiam;` |
| `szczur_mówi` | Rysuje szczura z dymkiem (tekst dosłowny). | `szczur_mówi <tekst>;` | `szczur_mówi Chrup chrup;` |
| `wezwij_szczura` | 20% szans na szczura w kablach i wyjście z błędu. | `wezwij_szczura;` | `wezwij_szczura;` |

## Dokumentacja

| Komenda | Opis | Składnia | Przykład |
|---|---|---|---|
| `pomoc` | Wypisuje listę komend albo opis jednej z nich. | `pomoc [komenda];` | `pomoc losuj;` |

