import sys
import textwrap
import random

from rdzen import komenda, komendy, wartosc

### SZCZUR

SZCZUR = r"""
          \ 
           \   _..----.._    _
            .'  .--.    "-.(0)_
'-.__.-'"'=:|   ,  _)_ \__ . c\'-..
             '''------'---''---'-"
"""


def dymek(tekst, szer=30):
    linie = textwrap.wrap(tekst, szer) or [""]
    w = max(len(l) for l in linie)
    wynik = [" " + "_" * (w + 2)]
    for l in linie:
        wynik.append(f"| {l.ljust(w)} |")
    wynik.append(" " + "-" * (w + 2))
    return "\n".join(wynik)


@komenda("szczur_mówi")
def _(arg):
    """Uwaga szczur przemawia! Szczurowy odpowiednik cowsay
    składnia: szczur_mówi <komunikat>
    przykład: szczur_mówi Koło strategiczne dla Nomada!
    """
    print(dymek(arg))
    print(SZCZUR)


### END SZCZUR

### NOMAD


@komenda("nomad")
def _(arg):
    """Ciekawy sposob na wywoływanie komend
    składnia: nomad <komenda> <argumenty>
    przykład: nomad wypisz Test
    """
    slowo, _, reszta = arg.partition(" ")
    if slowo not in komendy:
        sys.exit(
            f"nomad: nie znam słowa '{slowo}', tak samo jak nie znam pojęcia 'Działające podwozie'"
        )
    komendy[slowo](reszta)
    print("Stan Nomada: nie jeździ")


### END NOMAD

### WEZWIJ_SZCZURA


@komenda("wezwij_szczura")
def _(arg):
    """Wywołanie typowe zachowania szczura piwniczaka.
    składnia: wezwij_szczura
    przykład: wezwij_szczura
    """
    errors = [
        ConnectionError("Szczur przegryzl skretke. Brak polaczenia."),
        MemoryError(
            "Szczur wyniosl kosc RAM do gniazda. Aktualny budżet kola: -1000zl"
        ),
        KeyboardInterrupt("Szczur przebiegl po klawiaturze i wcisnal Ctrl+C."),
    ]
    if random.random() < 0.2:
        raise random.choice(errors)
    print("Slychac ciche chrupanie w kablach, ale serwer jeszcze zyje.")


### END WEZWIJ_SZCZURA
