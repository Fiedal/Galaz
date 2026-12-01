//! Jedno źródło prawdy dla `pomoc` i generowanego `DOKUMENTACJA.md`.

#[derive(Debug, Clone, Copy)]
pub struct KomendaDoc {
    pub nazwa: &'static str,
    pub opis: &'static str,
    pub skladnia: &'static str,
    pub przyklad: &'static str,
    pub grupa: &'static str,
}

pub const GRUPY: &[&str] = &[
    "Podstawowe",
    "Sterowanie",
    "Pamięć i wskaźniki",
    "Customowe",
    "Dokumentacja",
];

pub const KOMENDY: &[KomendaDoc] = &[
    KomendaDoc {
        nazwa: "ustaw",
        opis: "Tworzy lub nadpisuje zmienną 64-bitową.",
        skladnia: "ustaw <zmienna> <wyrażenie>;",
        przyklad: "ustaw x 10;",
        grupa: "Podstawowe",
    },
    KomendaDoc {
        nazwa: "dodaj",
        opis: "Dodaje wartość do istniejącej zmiennej (zawija 64 bity).",
        skladnia: "dodaj <zmienna> <wyrażenie>;",
        przyklad: "dodaj punkty 5;",
        grupa: "Podstawowe",
    },
    KomendaDoc {
        nazwa: "wypisz",
        opis: "Wypisuje tekst; $zmienna wstawia liczbę.",
        skladnia: "wypisz <tekst>;",
        przyklad: "wypisz Punkty: $punkty;",
        grupa: "Podstawowe",
    },
    KomendaDoc {
        nazwa: "wypisz_tekst",
        opis: "Wypisuje tekst spod adresu, aż do zera.",
        skladnia: "wypisz_tekst <adres>;",
        przyklad: "wypisz_tekst $gosc;",
        grupa: "Podstawowe",
    },
    KomendaDoc {
        nazwa: "losuj",
        opis: "Losuje liczbę z zakresu domkniętego.",
        skladnia: "losuj <zmienna> <od> <do>;",
        przyklad: "losuj x 1 100;",
        grupa: "Podstawowe",
    },
    KomendaDoc {
        nazwa: "wybierz",
        opis: "Losuje jeden tekst z listy rozdzielonej | i zapisuje jego adres.",
        skladnia: "wybierz <zmienna> <a>|<b>|...;",
        przyklad: "wybierz gosc Nomad|Sarah|Hefajstos;",
        grupa: "Podstawowe",
    },
    KomendaDoc {
        nazwa: "powtórz",
        opis: "Powtarza blok do 'koniec' podaną liczbę razy.",
        skladnia: "powtórz <wyrażenie>; ... koniec;",
        przyklad: "powtórz 3;",
        grupa: "Sterowanie",
    },
    KomendaDoc {
        nazwa: "dopóki",
        opis: "Powtarza blok, dopóki warunek jest niezerowy.",
        skladnia: "dopóki <warunek>; ... koniec;",
        przyklad: "dopóki $x < 10;",
        grupa: "Sterowanie",
    },
    KomendaDoc {
        nazwa: "jeśli",
        opis: "Wykonuje blok, gdy warunek jest niezerowy; opcjonalny 'inaczej'.",
        skladnia: "jeśli <warunek>; ... [inaczej; ...] koniec;",
        przyklad: "jeśli $x == 0;",
        grupa: "Sterowanie",
    },
    KomendaDoc {
        nazwa: "inaczej",
        opis: "Blok alternatywny dla 'jeśli'.",
        skladnia: "inaczej; ... koniec;",
        przyklad: "inaczej;",
        grupa: "Sterowanie",
    },
    KomendaDoc {
        nazwa: "koniec",
        opis: "Kończy blok 'powtórz', 'dopóki' albo 'jeśli'.",
        skladnia: "koniec;",
        przyklad: "koniec;",
        grupa: "Sterowanie",
    },
    KomendaDoc {
        nazwa: "przerwij",
        opis: "Wychodzi z najbliższej pętli.",
        skladnia: "przerwij;",
        przyklad: "przerwij;",
        grupa: "Sterowanie",
    },
    KomendaDoc {
        nazwa: "dalej",
        opis: "Przechodzi do następnego obiegu pętli.",
        skladnia: "dalej;",
        przyklad: "dalej;",
        grupa: "Sterowanie",
    },
    KomendaDoc {
        nazwa: "wyjdz",
        opis: "Kończy program z podanym kodem wyjścia.",
        skladnia: "wyjdz <kod>;",
        przyklad: "wyjdz 0;",
        grupa: "Sterowanie",
    },
    KomendaDoc {
        nazwa: "alokuj",
        opis: "Rezerwuje wyzerowaną pamięć i zapisuje jej adres.",
        skladnia: "alokuj <zmienna> <bajty>;",
        przyklad: "alokuj q 16;",
        grupa: "Pamięć i wskaźniki",
    },
    KomendaDoc {
        nazwa: "zwolnij",
        opis: "Zwraca pamięć z 'alokuj' do systemu.",
        skladnia: "zwolnij <adres>;",
        przyklad: "zwolnij $q;",
        grupa: "Pamięć i wskaźniki",
    },
    KomendaDoc {
        nazwa: "czytaj",
        opis: "Wczytuje 64-bitowe słowo spod adresu do zmiennej.",
        skladnia: "czytaj <zmienna> <adres>;",
        przyklad: "czytaj y $p;",
        grupa: "Pamięć i wskaźniki",
    },
    KomendaDoc {
        nazwa: "czytaj_bajt",
        opis: "Wczytuje jeden bajt spod adresu do zmiennej.",
        skladnia: "czytaj_bajt <zmienna> <adres>;",
        przyklad: "czytaj_bajt b $p;",
        grupa: "Pamięć i wskaźniki",
    },
    KomendaDoc {
        nazwa: "pisz",
        opis: "Zapisuje 64-bitowe słowo pod adres.",
        skladnia: "pisz <adres> <wartość>;",
        przyklad: "pisz $p 42;",
        grupa: "Pamięć i wskaźniki",
    },
    KomendaDoc {
        nazwa: "pisz_bajt",
        opis: "Zapisuje najmłodszy bajt wartości pod adres.",
        skladnia: "pisz_bajt <adres> <wartość>;",
        przyklad: "pisz_bajt $p 65;",
        grupa: "Pamięć i wskaźniki",
    },
    KomendaDoc {
        nazwa: "dlugosc",
        opis: "Liczy bajty tekstu do pierwszego zera.",
        skladnia: "dlugosc <zmienna> <adres>;",
        przyklad: "dlugosc n $s;",
        grupa: "Pamięć i wskaźniki",
    },
    KomendaDoc {
        nazwa: "wypisz_bajt",
        opis: "Wypisuje jeden bajt (putchar).",
        skladnia: "wypisz_bajt <wartość>;",
        przyklad: "wypisz_bajt 65;",
        grupa: "Pamięć i wskaźniki",
    },
    KomendaDoc {
        nazwa: "wczytaj_bajt",
        opis: "Wczytuje jeden bajt (getchar, EOF = -1).",
        skladnia: "wczytaj_bajt <zmienna>;",
        przyklad: "wczytaj_bajt b;",
        grupa: "Pamięć i wskaźniki",
    },
    KomendaDoc {
        nazwa: "wypisz_hex",
        opis: "Wypisuje liczbę szesnastkowo.",
        skladnia: "wypisz_hex <wartość>;",
        przyklad: "wypisz_hex $p;",
        grupa: "Pamięć i wskaźniki",
    },
    KomendaDoc {
        nazwa: "nomad",
        opis: "Wywołuje inną komendę i wypisuje stan Nomada.",
        skladnia: "nomad <komenda> <argumenty>;",
        przyklad: "nomad wypisz Pozdrawiam;",
        grupa: "Customowe",
    },
    KomendaDoc {
        nazwa: "szczur_mówi",
        opis: "Rysuje szczura z dymkiem (tekst dosłowny).",
        skladnia: "szczur_mówi <tekst>;",
        przyklad: "szczur_mówi Chrup chrup;",
        grupa: "Customowe",
    },
    KomendaDoc {
        nazwa: "wezwij_szczura",
        opis: "20% szans na szczura w kablach i wyjście z błędu.",
        skladnia: "wezwij_szczura;",
        przyklad: "wezwij_szczura;",
        grupa: "Customowe",
    },
    KomendaDoc {
        nazwa: "pomoc",
        opis: "Wypisuje listę komend albo opis jednej z nich.",
        skladnia: "pomoc [komenda];",
        przyklad: "pomoc losuj;",
        grupa: "Dokumentacja",
    },
];

pub fn znajdz(nazwa: &str) -> Option<&'static KomendaDoc> {
    KOMENDY.iter().find(|k| k.nazwa == nazwa)
}

pub fn pomoc(arg: Option<&str>) -> String {
    match arg.map(str::trim).filter(|s| !s.is_empty()) {
        None => {
            let szer = KOMENDY
                .iter()
                .map(|k| k.nazwa.chars().count())
                .max()
                .unwrap_or(12);
            let mut out = String::new();
            out.push_str("Każda komenda kończy się ';'. Jedna komenda na linię.\n\n");
            for grupa in GRUPY {
                out.push_str(&format!("[{grupa}]\n"));
                for k in KOMENDY.iter().filter(|k| k.grupa == *grupa) {
                    out.push_str(&format!("{:<szer$}  {}\n", k.nazwa, k.opis, szer = szer));
                }
            }
            out
        }
        Some(nazwa) => match znajdz(nazwa) {
            Some(k) => format!(
                "{}\nskładnia: {}\nprzykład: {}\n",
                k.opis, k.skladnia, k.przyklad
            ),
            None => format!("{nazwa} nie istnieje\n"),
        },
    }
}

fn esc(s: &str) -> String {
    s.replace('|', "\\|")
}

pub fn markdown() -> String {
    let mut out = String::from("# Dokumentacja komend\n\n");
    out.push_str("Plik generowany przez `galaz dokumentacja`. Nie edytuj ręcznie.\n\n");
    out.push_str("Każda komenda kończy się `;`. Jedna komenda na linię.\n\n");
    for grupa in GRUPY {
        out.push_str(&format!("## {grupa}\n\n"));
        out.push_str("| Komenda | Opis | Składnia | Przykład |\n");
        out.push_str("|---|---|---|---|\n");
        for k in KOMENDY.iter().filter(|k| k.grupa == *grupa) {
            out.push_str(&format!(
                "| `{}` | {} | `{}` | `{}` |\n",
                k.nazwa,
                esc(k.opis),
                esc(k.skladnia),
                esc(k.przyklad)
            ));
        }
        out.push('\n');
    }
    out
}
