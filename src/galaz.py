import sys
import random

from rdzen import komenda, komendy, zmienne, wartosc, opisz, dokumentacja


opisz(
    "powtórz",
    """Powtarza linijki do 'koniec' podaną liczbę razy.
    składnia: powtórz <n> ... koniec
    przykład: powtórz 3""",
)


@komenda("wypisz")
def _(arg):
    """Wypisuje komunikat na ekranie
    składnia: wypisz <komunikat>
    przykład: wypisz $punkty/wypisz Komunikat!
    """
    for nazwa, w in zmienne.items():
        arg = arg.replace("$" + nazwa, str(w))
    print(arg)


@komenda("ustaw")
def _(arg):
    """Tworzy, bądź nadpisuje zmienna wartością
    składnia: ustaw <zmienna> <wartość>
    przykład: ustaw x 10
    """
    nazwa, w = arg.split(maxsplit=1)
    zmienne[nazwa] = wartosc(w)


@komenda("dodaj")
def _(arg):
    """Dodaje wartość do zmiennej.
    składnia: dodaj <zmienna> <wartość>
    przykład: dodaj punkty 5
    """
    nazwa, w = arg.split()
    zmienne[nazwa] += wartosc(w)


@komenda("losuj")
def _(arg):
    """Losuje liczbę z zakresu x1 do x2
    składnia: losuj <zmienna> <x1> <x2>
    przykład: losuj x 12 16
    """
    nazwa, a, b = arg.split()
    zmienne[nazwa] = random.randint(int(a), int(b))


@komenda("wybierz")
def _(arg):
    """Wybiera losow jedna z wartości
    składnia: wybierz x a|b|...|z
    przykład: wybierz zwierze pies|kot|cerber
    """
    nazwa, opcje = arg.split(maxsplit=1)
    zmienne[nazwa] = random.choice(opcje.split("|"))


@komenda("pomoc")
def _(arg):
    """Wypisuje listę komend albo opis jednej komendy.
    składnia: pomoc [komenda]
    przykład: pomoc wypisz
    """
    nazwa = arg.strip()
    if not nazwa:
        for n, d in dokumentacja.items():
            print(f"{n:<14} {d['opis']}")
        return
    try:
        d = dokumentacja[nazwa]
        print(d["opis"])
        if d["skladnia"]:
            print("skladnia:", d["skladnia"])
        if d["przyklad"]:
            print("przyklad:", d["przyklad"])
    except KeyError:
        print(f"{nazwa} nie istnieje")


def wykonaj(linie):
    i = 0
    while i < len(linie):
        l = linie[i].strip()
        if not l or l.startswith("#"):
            i += 1
            continue
        slowo, _, arg = l.partition(" ")
        if slowo == "powtórz":
            glebokosc, j = 1, i + 1
            while j < len(linie):
                s = linie[j].strip().split(" ")[0]
                if s == "powtórz":
                    glebokosc += 1
                elif s == "koniec":
                    glebokosc -= 1
                if glebokosc == 0:
                    break
                j += 1
            else:
                sys.exit(
                    f"linia {i + 1}: 'powtórz' bez 'koniec'. pętla jest nieskonczona, jak nieskończony jest brak pieniędzy w Konarze."
                )
            for _ in range(int(wartosc(arg))):
                wykonaj(linie[i + 1 : j])
            i = j + 1
            continue
        if slowo not in komendy:
            sys.exit(f"linia {i + 1}: '{slowo}'?! Bredzisz!")
        komendy[slowo](arg)
        i += 1


if __name__ == "__main__":
    import custom

    wykonaj(open(sys.argv[1], encoding="utf-8").read().splitlines())
