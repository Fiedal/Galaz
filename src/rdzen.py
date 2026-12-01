import inspect

komendy = {}
zmienne = {}
dokumentacja = {}


def parsuj_doc(doc):
    wynik = {"opis": "", "skladnia": "", "przyklad": ""}
    for i, linia in enumerate((doc or "").splitlines()):
        linia = linia.strip()
        if i == 0:
            wynik["opis"] = linia
        elif linia.lower().startswith("składnia:"):
            wynik["skladnia"] = linia.split(":", 1)[1].strip()
        elif linia.lower().startswith("przykład:"):
            wynik["przyklad"] = linia.split(":", 1)[1].strip()
    return wynik


def komenda(nazwa):
    """Dekorator: rejestruje komendę i jej dokumentację."""

    def d(f):
        komendy[nazwa] = f
        dokumentacja[nazwa] = {**parsuj_doc(inspect.getdoc(f)), "zrodlo": f.__module__}
        return f

    return d


def opisz(nazwa, doc, zrodlo="galaz"):
    """Dla komend, które nie są w słowniku"""
    dokumentacja[nazwa] = {**parsuj_doc(doc), "zrodlo": zrodlo}


def wartosc(s):
    if s in zmienne:
        return zmienne[s]
    try:
        return int(s)
    except ValueError:
        return s
