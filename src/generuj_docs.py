import galaz, custom
from rdzen import dokumentacja

NAGLOWKI = {"galaz": "Komendy podstawowe", "custom": "Komendy customowe"}


def esc(s):
    return s.replace("|", "\\|")


linie = ["# Dokumentacja komend", ""]
grupy = {}
for nazwa, d in dokumentacja.items():
    grupy.setdefault(d["zrodlo"], []).append((nazwa, d))

for zrodlo, komendy_grupy in grupy.items():
    linie += [
        f"## {NAGLOWKI.get(zrodlo, zrodlo)}",
        "",
        "| Komenda | Opis | Składnia | Przykład |",
        "|---|---|---|---|",
    ]

    for nazwa, d in komendy_grupy:
        linie.append(
            f"| `{nazwa}` | {esc(d['opis'])} | `{esc(d['skladnia'])}` | `{esc(d['przyklad'])}` |"
        )
    linie.append("")

open("DOKUMENTACJA.md", "w", encoding="utf-8").write("\n".join(linie))
