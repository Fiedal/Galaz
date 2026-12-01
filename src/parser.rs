use crate::ast::*;
use crate::error::{Blad, Wynik};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
struct Linia {
    nr: usize,
    tekst: String,
}

pub struct Parsed {
    pub program: Program,
    pub vars: HashSet<String>,
    pub structs: HashMap<String, Vec<StructFieldDef>>,
}

type Blok = (Vec<Stmt>, Option<(usize, String)>);

pub fn parsuj(zrodlo: &str) -> Wynik<Parsed> {
    let linie = wczytaj_linie(zrodlo)?;
    let mut parser = Parser {
        linie,
        pos: 0,
        vars: HashSet::new(),
        structs: HashMap::new(),
        nomad_depth: 0,
    };

    let (stmts, terminator) = parser.blok(&[])?;
    if let Some((nr, slowo)) = terminator {
        return Err(Blad::nowy(nr, format!("nieoczekiwany '{slowo}'")));
    }

    sprawdz_stmts(&stmts, &parser.vars, &parser.structs)?;

    Ok(Parsed {
        program: Program { stmts },
        vars: parser.vars,
        structs: parser.structs,
    })
}

struct Parser {
    linie: Vec<Linia>,
    pos: usize,
    vars: HashSet<String>,
    structs: HashMap<String, Vec<StructFieldDef>>,
    nomad_depth: usize,
}

impl Parser {
    fn blok(&mut self, terminatory: &[&str]) -> Wynik<Blok> {
        let mut stmts = Vec::new();

        loop {
            while self.pos < self.linie.len() && self.linie[self.pos].tekst.is_empty() {
                self.pos += 1;
            }
            if self.pos >= self.linie.len() {
                return Ok((stmts, None));
            }

            let (nr, tekst) = {
                let l = &self.linie[self.pos];
                (l.nr, l.tekst.clone())
            };
            let (slowo, _) = podziel(&tekst);

            if terminatory.contains(&slowo) {
                self.pos += 1;
                return Ok((stmts, Some((nr, slowo.to_string()))));
            }
            if slowo == "koniec" || slowo == "inaczej" {
                return Err(Blad::nowy(
                    nr,
                    format!("nieoczekiwany '{slowo}' — nie ma otwartego bloku"),
                ));
            }

            self.pos += 1;
            let stmt = match slowo {
                "szczur" => self.parse_szczur(nr, &tekst)?,
                "powtórz" => {
                    let (_, reszta) = podziel(&tekst);
                    let count = parse_jedno(reszta, nr)?;
                    let (body, term) = self.blok(&["koniec"])?;
                    match term {
                        Some((_, ref s)) if s == "koniec" => {}
                        Some((tnr, s)) => {
                            return Err(Blad::nowy(
                                tnr,
                                format!("oczekiwano 'koniec', a jest '{s}'"),
                            ));
                        }
                        None => {
                            return Err(Blad::nowy(
                                nr,
                                "'powtórz' bez 'koniec'. Pętla jest nieskończona, jak brak pieniędzy w Konarze.",
                            ));
                        }
                    }
                    Stmt::Repeat {
                        count,
                        body,
                        line: nr,
                    }
                }
                "dopóki" => {
                    let (_, reszta) = podziel(&tekst);
                    let cond = parse_jedno(reszta, nr)?;
                    let (body, term) = self.blok(&["koniec"])?;
                    match term {
                        Some((_, ref s)) if s == "koniec" => {}
                        Some((tnr, s)) => {
                            return Err(Blad::nowy(
                                tnr,
                                format!("oczekiwano 'koniec', a jest '{s}'"),
                            ));
                        }
                        None => {
                            return Err(Blad::nowy(
                                nr,
                                "'dopóki' bez 'koniec'. Szczur też nie wie, kiedy przestać.",
                            ));
                        }
                    }
                    Stmt::While {
                        cond,
                        body,
                        line: nr,
                    }
                }
                "jeśli" => {
                    let (_, reszta) = podziel(&tekst);
                    let cond = parse_jedno(reszta, nr)?;
                    let (then_body, term) = self.blok(&["inaczej", "koniec"])?;
                    let else_body = match term {
                        Some((_, ref s)) if s == "koniec" => Vec::new(),
                        Some((_, ref s)) if s == "inaczej" => {
                            let (else_body, term2) = self.blok(&["koniec"])?;
                            match term2 {
                                Some((_, ref s)) if s == "koniec" => {}
                                Some((tnr, s)) => {
                                    return Err(Blad::nowy(
                                        tnr,
                                        format!("oczekiwano 'koniec', a jest '{s}'"),
                                    ));
                                }
                                None => {
                                    return Err(Blad::nowy(nr, "'inaczej' bez 'koniec'."));
                                }
                            }
                            else_body
                        }
                        Some((tnr, s)) => {
                            return Err(Blad::nowy(
                                tnr,
                                format!("oczekiwano 'inaczej' albo 'koniec', a jest '{s}'"),
                            ));
                        }
                        None => {
                            return Err(Blad::nowy(
                                nr,
                                "'jeśli' bez 'koniec'. Nawet Nomad by się zgubił.",
                            ));
                        }
                    };
                    Stmt::If {
                        cond,
                        then_body,
                        else_body,
                        line: nr,
                    }
                }
                _ => self.parse_command_text(nr, &tekst)?,
            };

            stmts.push(stmt);
        }
    }

    fn parse_szczur(&mut self, nr: usize, tekst: &str) -> Wynik<Stmt> {
        let (_, reszta) = podziel(tekst);
        let reszta = reszta.trim();
        let Some(przed_klamra) = reszta.strip_suffix('{') else {
            return Err(Blad::nowy(
                nr,
                "oczekiwano 'szczur <Nazwa> {' na początku definicji struktury",
            ));
        };
        let struct_name = przed_klamra.trim();
        if !poprawna_nazwa(struct_name) {
            return Err(Blad::nowy(
                nr,
                format!("'{struct_name}' nie jest poprawną nazwą struktury szczur"),
            ));
        }
        if self.structs.contains_key(struct_name) {
            return Err(Blad::nowy(
                nr,
                format!("struktura '{struct_name}' została już zdefiniowana"),
            ));
        }

        let mut fields = Vec::new();
        let mut seen_fields = HashSet::new();

        loop {
            while self.pos < self.linie.len() && self.linie[self.pos].tekst.is_empty() {
                self.pos += 1;
            }
            if self.pos >= self.linie.len() {
                return Err(Blad::nowy(
                    nr,
                    format!("niezamknięta definicja 'szczur {struct_name}' — brak '}};'"),
                ));
            }

            let l_nr = self.linie[self.pos].nr;
            let l_tekst = self.linie[self.pos].tekst.trim().to_string();
            self.pos += 1;

            if l_tekst == "}" {
                break;
            }

            let (field_name, default_str) = podziel(&l_tekst);
            if !poprawna_nazwa(field_name) {
                return Err(Blad::nowy(
                    l_nr,
                    format!("'{field_name}' nie jest poprawną nazwą pola w strukturze '{struct_name}'"),
                ));
            }
            if !seen_fields.insert(field_name.to_string()) {
                return Err(Blad::nowy(
                    l_nr,
                    format!("zduplikowane pole '{field_name}' w strukturze '{struct_name}'"),
                ));
            }

            let default = if default_str.trim().is_empty() {
                Expr::Int(0)
            } else {
                parse_jedno(default_str, l_nr)?
            };

            fields.push(StructFieldDef {
                name: field_name.to_string(),
                default,
            });
        }

        self.structs.insert(struct_name.to_string(), fields.clone());

        Ok(Stmt::StructDef(StructDef {
            name: struct_name.to_string(),
            fields,
            line: nr,
        }))
    }

    fn parse_command_text(&mut self, nr: usize, tekst: &str) -> Wynik<Stmt> {
        let (slowo, reszta) = podziel(tekst);

        match slowo {
            "nowy_szczur" => {
                let (var_name, dalej) = nazwa_i_reszta(reszta, nr, "nowy_szczur")?;
                let struct_name = dalej.trim();
                if !poprawna_nazwa(struct_name) {
                    return Err(Blad::nowy(
                        nr,
                        format!("'{struct_name}' nie jest poprawną nazwą struktury"),
                    ));
                }
                self.vars.insert(var_name.clone());
                Ok(Stmt::NewStruct {
                    var_name,
                    struct_name: struct_name.to_string(),
                    line: nr,
                })
            }
            "rozmiar" => {
                let (var_name, dalej) = nazwa_i_reszta(reszta, nr, "rozmiar")?;
                let struct_name = dalej.trim();
                if !poprawna_nazwa(struct_name) {
                    return Err(Blad::nowy(
                        nr,
                        format!("'{struct_name}' nie jest poprawną nazwą struktury"),
                    ));
                }
                self.vars.insert(var_name.clone());
                Ok(Stmt::SizeOfStruct {
                    var_name,
                    struct_name: struct_name.to_string(),
                    line: nr,
                })
            }
            "ustaw" => {
                let (cel, wartosc) = cel_i_reszta(reszta, nr, "ustaw")?;
                let value = parse_jedno(wartosc, nr)?;
                if let Some((var_name, field_name)) = cel.split_once('.') {
                    Ok(Stmt::SetField {
                        var_name: var_name.to_string(),
                        field_name: field_name.to_string(),
                        value,
                        line: nr,
                    })
                } else {
                    self.vars.insert(cel.clone());
                    Ok(Stmt::Set {
                        name: cel,
                        value,
                        line: nr,
                    })
                }
            }
            "dodaj" => {
                let (cel, wartosc) = cel_i_reszta(reszta, nr, "dodaj")?;
                let value = parse_jedno(wartosc, nr)?;
                if let Some((var_name, field_name)) = cel.split_once('.') {
                    Ok(Stmt::AddField {
                        var_name: var_name.to_string(),
                        field_name: field_name.to_string(),
                        value,
                        line: nr,
                    })
                } else {
                    Ok(Stmt::Add {
                        name: cel,
                        value,
                        line: nr,
                    })
                }
            }
            "wypisz" => Ok(Stmt::Print {
                text: reszta.trim_start().to_string(),
                line: nr,
            }),
            "losuj" => {
                let (name, args) = nazwa_i_reszta(reszta, nr, "losuj")?;
                let (lo, hi) = parse_dwa(args, nr)?;
                self.vars.insert(name.clone());
                Ok(Stmt::Random {
                    name,
                    lo,
                    hi,
                    line: nr,
                })
            }
            "wybierz" => {
                let (name, args) = nazwa_i_reszta(reszta, nr, "wybierz")?;
                let options = parse_opcje(args, nr)?;
                self.vars.insert(name.clone());
                Ok(Stmt::Choose {
                    name,
                    options,
                    line: nr,
                })
            }
            "przerwij" => {
                if !reszta.trim().is_empty() {
                    return Err(Blad::nowy(nr, "'przerwij' nie przyjmuje argumentów"));
                }
                Ok(Stmt::Break { line: nr })
            }
            "dalej" => {
                if !reszta.trim().is_empty() {
                    return Err(Blad::nowy(nr, "'dalej' nie przyjmuje argumentów"));
                }
                Ok(Stmt::Continue { line: nr })
            }
            "wyjdz" => Ok(Stmt::Exit {
                code: parse_jedno(reszta.trim(), nr)?,
                line: nr,
            }),
            "nomad" => {
                let cel = reszta.trim();
                if cel.is_empty() {
                    return Err(Blad::nowy(nr, "'nomad' potrzebuje komendy do wywołania"));
                }
                if self.nomad_depth >= 32 {
                    return Err(Blad::nowy(
                        nr,
                        "nomad w nomadzie w nomadzie... Szczur się zapętlił.",
                    ));
                }
                self.nomad_depth += 1;
                let wynik = self.parse_command_text(nr, cel);
                self.nomad_depth -= 1;
                let inner = wynik?;
                Ok(Stmt::Nomad {
                    inner: Box::new(inner),
                    line: nr,
                })
            }
            "szczur_mówi" => Ok(Stmt::Rat {
                text: reszta.trim_start().to_string(),
                line: nr,
            }),
            "wezwij_szczura" => {
                if !reszta.trim().is_empty() {
                    return Err(Blad::nowy(nr, "'wezwij_szczura' nie przyjmuje argumentów"));
                }
                Ok(Stmt::SummonRat { line: nr })
            }
            "pomoc" => {
                let arg = reszta.trim();
                Ok(Stmt::Help {
                    arg: if arg.is_empty() {
                        None
                    } else {
                        Some(arg.to_string())
                    },
                    line: nr,
                })
            }
            "alokuj" => {
                let (name, args) = nazwa_i_reszta(reszta, nr, "alokuj")?;
                let size = parse_jedno(args, nr)?;
                self.vars.insert(name.clone());
                Ok(Stmt::Alloc {
                    name,
                    size,
                    line: nr,
                })
            }
            "zwolnij" => Ok(Stmt::Free {
                ptr: parse_jedno(reszta.trim(), nr)?,
                line: nr,
            }),
            "czytaj" => self.load_cmd(nr, reszta, false),
            "czytaj_bajt" => self.load_cmd(nr, reszta, true),
            "pisz" => self.store_cmd(nr, reszta, false),
            "pisz_bajt" => self.store_cmd(nr, reszta, true),
            "dlugosc" => {
                let (name, args) = nazwa_i_reszta(reszta, nr, "dlugosc")?;
                let ptr = parse_jedno(args, nr)?;
                self.vars.insert(name.clone());
                Ok(Stmt::Strlen {
                    name,
                    ptr,
                    line: nr,
                })
            }
            "wypisz_tekst" => Ok(Stmt::PrintText {
                ptr: parse_jedno(reszta.trim(), nr)?,
                line: nr,
            }),
            "wypisz_bajt" => Ok(Stmt::PrintByte {
                value: parse_jedno(reszta.trim(), nr)?,
                line: nr,
            }),
            "wypisz_hex" => Ok(Stmt::PrintHex {
                value: parse_jedno(reszta.trim(), nr)?,
                line: nr,
            }),
            "wczytaj_bajt" => {
                let (name, dalej) = podziel(reszta.trim_start());
                if name.is_empty() {
                    return Err(Blad::nowy(nr, "'wczytaj_bajt' potrzebuje nazwy zmiennej"));
                }
                if !poprawna_nazwa(name) {
                    return Err(Blad::nowy(
                        nr,
                        format!("'{name}' nie jest poprawną nazwą zmiennej"),
                    ));
                }
                if !dalej.trim().is_empty() {
                    return Err(Blad::nowy(
                        nr,
                        "'wczytaj_bajt' przyjmuje tylko nazwę zmiennej",
                    ));
                }
                self.vars.insert(name.to_string());
                Ok(Stmt::ReadByte {
                    name: name.to_string(),
                    line: nr,
                })
            }
            "szczur" | "powtórz" | "dopóki" | "jeśli" => Err(Blad::nowy(
                nr,
                format!("'{slowo}' otwiera blok i nie może stać w środku 'nomad'"),
            )),
            "inaczej" | "koniec" => Err(Blad::nowy(nr, format!("nieoczekiwany '{slowo}'"))),
            "" => Err(Blad::nowy(nr, "pusta komenda")),
            _ => Err(Blad::nowy(nr, format!("'{slowo}'?! Bredzisz!"))),
        }
    }

    fn load_cmd(&mut self, nr: usize, reszta: &str, byte: bool) -> Wynik<Stmt> {
        let nazwa = if byte { "czytaj_bajt" } else { "czytaj" };
        let (name, args) = nazwa_i_reszta(reszta, nr, nazwa)?;
        let addr = parse_jedno(args, nr)?;
        self.vars.insert(name.clone());
        Ok(Stmt::Load {
            name,
            addr,
            byte,
            line: nr,
        })
    }

    fn store_cmd(&mut self, nr: usize, reszta: &str, byte: bool) -> Wynik<Stmt> {
        let (addr, wartosc) = parse_dwa(reszta.trim(), nr)?;
        Ok(Stmt::Store {
            addr,
            value: wartosc,
            byte,
            line: nr,
        })
    }
}

fn wczytaj_linie(zrodlo: &str) -> Wynik<Vec<Linia>> {
    let mut linie = Vec::new();

    for (i, raw) in zrodlo.lines().enumerate() {
        let nr = i + 1;
        let bez_komentarza = usun_komentarz(raw);
        let przycieta = bez_komentarza.trim();

        if przycieta.is_empty() {
            linie.push(Linia {
                nr,
                tekst: String::new(),
            });
            continue;
        }

        // Nagłówek definicji `szczur Nazwa {` nie wymaga średnika po `{`
        if przycieta.starts_with("szczur ") && przycieta.ends_with('{') {
            linie.push(Linia {
                nr,
                tekst: przycieta.to_string(),
            });
            continue;
        }

        let Some(bez_srednika) = przycieta.strip_suffix(';') else {
            return Err(Blad::nowy(
                nr,
                "brak ';' na końcu komendy. Teraz jesteśmy C, nie Python.",
            ));
        };

        linie.push(Linia {
            nr,
            tekst: bez_srednika.trim_end().to_string(),
        });
    }

    Ok(linie)
}

fn usun_komentarz(linia: &str) -> String {
    let mut out = String::new();
    let mut w_tekscie = false;
    let mut escape = false;
    let mut poprzedni_bialy = true;

    for ch in linia.chars() {
        if w_tekscie {
            out.push(ch);
            if escape {
                escape = false;
            } else if ch == '\\' {
                escape = true;
            } else if ch == '"' {
                w_tekscie = false;
            }
            continue;
        }

        if ch == '"' {
            w_tekscie = true;
            out.push(ch);
            poprzedni_bialy = false;
            continue;
        }

        if ch == '#' && poprzedni_bialy {
            break;
        }

        out.push(ch);
        poprzedni_bialy = ch.is_whitespace();
    }

    out
}

fn podziel(tekst: &str) -> (&str, &str) {
    match tekst.split_once(char::is_whitespace) {
        Some((a, b)) => (a, b),
        None => (tekst, ""),
    }
}

fn poprawna_nazwa(nazwa: &str) -> bool {
    let mut znaki = nazwa.chars();
    match znaki.next() {
        Some(c) if c.is_alphabetic() || c == '_' => {}
        _ => return false,
    }
    znaki.all(|c| c.is_alphanumeric() || c == '_')
}

fn poprawny_cel(cel: &str) -> bool {
    if let Some((a, b)) = cel.split_once('.') {
        poprawna_nazwa(a) && poprawna_nazwa(b)
    } else {
        poprawna_nazwa(cel)
    }
}

fn nazwa_i_reszta<'a>(reszta: &'a str, nr: usize, komenda: &str) -> Wynik<(String, &'a str)> {
    let reszta = reszta.trim_start();
    let (nazwa, dalej) = podziel(reszta);
    if nazwa.is_empty() {
        return Err(Blad::nowy(
            nr,
            format!("'{komenda}' potrzebuje nazwy zmiennej i wartości"),
        ));
    }
    if !poprawna_nazwa(nazwa) {
        return Err(Blad::nowy(
            nr,
            format!("'{nazwa}' nie jest poprawną nazwą zmiennej"),
        ));
    }
    if dalej.trim().is_empty() {
        return Err(Blad::nowy(
            nr,
            format!("'{komenda}' potrzebuje wartości po nazwie '{nazwa}'"),
        ));
    }
    Ok((nazwa.to_string(), dalej.trim_start()))
}

fn cel_i_reszta<'a>(reszta: &'a str, nr: usize, komenda: &str) -> Wynik<(String, &'a str)> {
    let reszta = reszta.trim_start();
    let (cel, dalej) = podziel(reszta);
    if cel.is_empty() {
        return Err(Blad::nowy(
            nr,
            format!("'{komenda}' potrzebuje nazwy zmiennej (lub zmienna.pole) i wartości"),
        ));
    }
    if !poprawny_cel(cel) {
        return Err(Blad::nowy(
            nr,
            format!("'{cel}' nie jest poprawną nazwą zmiennej ani pola"),
        ));
    }
    if dalej.trim().is_empty() {
        return Err(Blad::nowy(
            nr,
            format!("'{komenda}' potrzebuje wartości po '{cel}'"),
        ));
    }
    Ok((cel.to_string(), dalej.trim_start()))
}

fn parse_opcje(tekst: &str, nr: usize) -> Wynik<Vec<String>> {
    let tekst = tekst.trim();
    if tekst.is_empty() {
        return Err(Blad::nowy(
            nr,
            "'wybierz' potrzebuje przynajmniej jednej opcji",
        ));
    }

    let mut czesci = Vec::new();
    let mut biezaca = String::new();
    let mut w_cudzyslowie = false;
    let mut escape = false;

    for ch in tekst.chars() {
        if w_cudzyslowie {
            biezaca.push(ch);
            if escape {
                escape = false;
            } else if ch == '\\' {
                escape = true;
            } else if ch == '"' {
                w_cudzyslowie = false;
            }
            continue;
        }

        match ch {
            '"' => {
                w_cudzyslowie = true;
                biezaca.push(ch);
            }
            '|' => czesci.push(std::mem::take(&mut biezaca)),
            _ => biezaca.push(ch),
        }
    }

    if w_cudzyslowie {
        return Err(Blad::nowy(nr, "brak kończącego cudzysłowu w 'wybierz'"));
    }
    czesci.push(biezaca);

    let mut wynik = Vec::new();
    for czesc in czesci {
        wynik.push(dekoduj_tekst(czesc.trim(), nr)?);
    }
    Ok(wynik)
}

fn dekoduj_tekst(tekst: &str, nr: usize) -> Wynik<String> {
    if tekst.len() >= 2 && tekst.starts_with('"') && tekst.ends_with('"') {
        let toks = Lexer::new(tekst, nr).zbierz()?;
        match toks.as_slice() {
            [Tok::Str(s)] => Ok(s.clone()),
            _ => Err(Blad::nowy(nr, format!("zły tekst: {tekst}"))),
        }
    } else {
        Ok(tekst.to_string())
    }
}

fn parse_jedno(tekst: &str, nr: usize) -> Wynik<Expr> {
    let mut parser = ExprParser::new(tekst, nr)?;
    let expr = parser.parse_expr()?;
    parser.expect_end()?;
    Ok(expr)
}

fn parse_dwa(tekst: &str, nr: usize) -> Wynik<(Expr, Expr)> {
    let mut parser = ExprParser::new(tekst, nr)?;
    let a = parser.parse_expr()?;
    let b = parser.parse_expr()?;
    parser.expect_end()?;
    Ok((a, b))
}

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Int(i64),
    Str(String),
    Ident(String),
    Var(String),
    Dot,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    EqEq,
    NotEq,
    Lt,
    Le,
    Gt,
    Ge,
    Amp,
    Pipe,
    Caret,
    Shl,
    Shr,
    Bang,
    Tilde,
    LParen,
    RParen,
}

impl Tok {
    fn opis(&self) -> String {
        match self {
            Tok::Int(v) => format!("liczba {v}"),
            Tok::Str(s) => format!("tekst {s:?}"),
            Tok::Ident(s) => format!("słowo '{s}'"),
            Tok::Var(s) => format!("${s}"),
            Tok::Dot => "'.'".into(),
            Tok::Plus => "'+'".into(),
            Tok::Minus => "'-'".into(),
            Tok::Star => "'*'".into(),
            Tok::Slash => "'/'".into(),
            Tok::Percent => "'%'".into(),
            Tok::EqEq => "'=='".into(),
            Tok::NotEq => "'!='".into(),
            Tok::Lt => "'<'".into(),
            Tok::Le => "'<='".into(),
            Tok::Gt => "'>'".into(),
            Tok::Ge => "'>='".into(),
            Tok::Amp => "'&'".into(),
            Tok::Pipe => "'|'".into(),
            Tok::Caret => "'^'".into(),
            Tok::Shl => "'<<'".into(),
            Tok::Shr => "'>>'".into(),
            Tok::Bang => "'!'".into(),
            Tok::Tilde => "'~'".into(),
            Tok::LParen => "'('".into(),
            Tok::RParen => "')'".into(),
        }
    }
}

struct Lexer {
    znaki: Vec<char>,
    pos: usize,
    nr: usize,
}

impl Lexer {
    fn new(tekst: &str, nr: usize) -> Self {
        Self {
            znaki: tekst.chars().collect(),
            pos: 0,
            nr,
        }
    }

    fn peek(&self) -> Option<char> {
        self.znaki.get(self.pos).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek();
        if c.is_some() {
            self.pos += 1;
        }
        c
    }

    fn zbierz(mut self) -> Wynik<Vec<Tok>> {
        let mut toks = Vec::new();

        loop {
            while matches!(self.peek(), Some(c) if c.is_whitespace()) {
                self.pos += 1;
            }
            let Some(c) = self.peek() else {
                break;
            };

            if c.is_ascii_digit() {
                toks.push(Tok::Int(self.liczba()?));
                continue;
            }
            if c == '"' {
                toks.push(Tok::Str(self.tekst()?));
                continue;
            }
            if c == '\'' {
                toks.push(Tok::Int(self.znak()?));
                continue;
            }
            if c == '$' {
                self.pos += 1;
                let nazwa = self.ident()?;
                toks.push(Tok::Var(nazwa));
                continue;
            }
            if c.is_alphabetic() || c == '_' {
                toks.push(Tok::Ident(self.ident()?));
                continue;
            }

            self.pos += 1;
            match c {
                '.' => toks.push(Tok::Dot),
                '+' => toks.push(Tok::Plus),
                '-' => toks.push(Tok::Minus),
                '*' => toks.push(Tok::Star),
                '/' => toks.push(Tok::Slash),
                '%' => toks.push(Tok::Percent),
                '~' => toks.push(Tok::Tilde),
                '(' => toks.push(Tok::LParen),
                ')' => toks.push(Tok::RParen),
                '^' => toks.push(Tok::Caret),
                '|' => toks.push(Tok::Pipe),
                '&' => toks.push(Tok::Amp),
                '=' => {
                    if self.bump() != Some('=') {
                        return Err(Blad::nowy(self.nr, "samotny '=' — chciałeś '=='?"));
                    }
                    toks.push(Tok::EqEq);
                }
                '!' => {
                    if self.peek() == Some('=') {
                        self.pos += 1;
                        toks.push(Tok::NotEq);
                    } else {
                        toks.push(Tok::Bang);
                    }
                }
                '<' => match self.peek() {
                    Some('=') => {
                        self.pos += 1;
                        toks.push(Tok::Le);
                    }
                    Some('<') => {
                        self.pos += 1;
                        toks.push(Tok::Shl);
                    }
                    _ => toks.push(Tok::Lt),
                },
                '>' => match self.peek() {
                    Some('=') => {
                        self.pos += 1;
                        toks.push(Tok::Ge);
                    }
                    Some('>') => {
                        self.pos += 1;
                        toks.push(Tok::Shr);
                    }
                    _ => toks.push(Tok::Gt),
                },
                _ => {
                    return Err(Blad::nowy(
                        self.nr,
                        format!("nie rozumiem znaku '{c}' w wyrażeniu"),
                    ));
                }
            }
        }

        Ok(toks)
    }

    fn liczba(&mut self) -> Wynik<i64> {
        let mut tekst = String::new();
        let mut radix = 10;

        if self.peek() == Some('0') {
            tekst.push(self.bump().unwrap());
            match self.peek() {
                Some('x') | Some('X') => {
                    tekst.clear();
                    self.pos += 1;
                    radix = 16;
                }
                Some('b') | Some('B') => {
                    tekst.clear();
                    self.pos += 1;
                    radix = 2;
                }
                _ => {}
            }
        }

        while let Some(c) = self.peek() {
            let ok = match radix {
                16 => c.is_ascii_hexdigit(),
                2 => c == '0' || c == '1',
                _ => c.is_ascii_digit(),
            };
            if !ok {
                break;
            }
            tekst.push(c);
            self.pos += 1;
        }

        if tekst.is_empty() {
            return Err(Blad::nowy(self.nr, "liczba bez cyfr"));
        }

        i64::from_str_radix(&tekst, radix).map_err(|_| {
            Blad::nowy(
                self.nr,
                format!("liczba {tekst} nie mieści się w 64 bitach"),
            )
        })
    }

    fn ident(&mut self) -> Wynik<String> {
        let mut wynik = String::new();
        match self.peek() {
            Some(c) if c.is_alphabetic() || c == '_' => {
                wynik.push(c);
                self.pos += 1;
            }
            _ => return Err(Blad::nowy(self.nr, "tu miała być nazwa zmiennej")),
        }
        while let Some(c) = self.peek() {
            if c.is_alphanumeric() || c == '_' {
                wynik.push(c);
                self.pos += 1;
            } else {
                break;
            }
        }
        Ok(wynik)
    }

    fn tekst(&mut self) -> Wynik<String> {
        self.pos += 1; // "
        let mut wynik = String::new();

        loop {
            let Some(c) = self.bump() else {
                return Err(Blad::nowy(self.nr, "brak kończącego cudzysłowu"));
            };
            match c {
                '"' => return Ok(wynik),
                '\\' => wynik.push(self.escape()?),
                _ => wynik.push(c),
            }
        }
    }

    fn znak(&mut self) -> Wynik<i64> {
        self.pos += 1; // '
        let c = match self.bump() {
            Some('\\') => self.escape()?,
            Some(c) => c,
            None => return Err(Blad::nowy(self.nr, "brak znaku w '...'")),
        };
        if self.bump() != Some('\'') {
            return Err(Blad::nowy(self.nr, "brak kończącego ' w znaku"));
        }
        Ok(c as i64)
    }

    fn escape(&mut self) -> Wynik<char> {
        let Some(c) = self.bump() else {
            return Err(Blad::nowy(self.nr, "urwany escape na końcu tekstu"));
        };
        Ok(match c {
            'n' => '\n',
            't' => '\t',
            'r' => '\r',
            '\\' => '\\',
            '"' => '"',
            '\'' => '\'',
            '0' => '\0',
            'x' => {
                let mut hex = String::new();
                for _ in 0..2 {
                    match self.bump() {
                        Some(c) if c.is_ascii_hexdigit() => hex.push(c),
                        _ => return Err(Blad::nowy(self.nr, "\\x potrzebuje dwóch cyfr hex")),
                    }
                }
                let v = u32::from_str_radix(&hex, 16).unwrap();
                char::from_u32(v).unwrap_or('\u{fffd}')
            }
            _ => return Err(Blad::nowy(self.nr, format!("nie znam escape '\\{c}'"))),
        })
    }
}

struct ExprParser {
    toks: Vec<Tok>,
    pos: usize,
    nr: usize,
}

impl ExprParser {
    fn new(tekst: &str, nr: usize) -> Wynik<Self> {
        let toks = Lexer::new(tekst, nr).zbierz()?;
        if toks.is_empty() {
            return Err(Blad::nowy(nr, "brak wyrażenia"));
        }
        Ok(Self { toks, pos: 0, nr })
    }

    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }

    fn bump(&mut self) -> Option<Tok> {
        let tok = self.peek().cloned();
        if tok.is_some() {
            self.pos += 1;
        }
        tok
    }

    fn expect_end(&self) -> Wynik<()> {
        match self.peek() {
            None => Ok(()),
            Some(tok) => Err(Blad::nowy(
                self.nr,
                format!("nieoczekiwany {} na końcu wyrażenia", tok.opis()),
            )),
        }
    }

    fn parse_expr(&mut self) -> Wynik<Expr> {
        self.parse_cmp()
    }

    fn parse_cmp(&mut self) -> Wynik<Expr> {
        let mut lhs = self.parse_bitor()?;
        loop {
            let op = match self.peek() {
                Some(Tok::EqEq) => BinOp::Eq,
                Some(Tok::NotEq) => BinOp::Ne,
                Some(Tok::Lt) => BinOp::Lt,
                Some(Tok::Le) => BinOp::Le,
                Some(Tok::Gt) => BinOp::Gt,
                Some(Tok::Ge) => BinOp::Ge,
                _ => break,
            };
            self.pos += 1;
            let rhs = self.parse_bitor()?;
            lhs = Expr::Binary(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn parse_bitor(&mut self) -> Wynik<Expr> {
        let mut lhs = self.parse_bitxor()?;
        while matches!(self.peek(), Some(Tok::Pipe)) {
            self.pos += 1;
            let rhs = self.parse_bitxor()?;
            lhs = Expr::Binary(BinOp::BitOr, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn parse_bitxor(&mut self) -> Wynik<Expr> {
        let mut lhs = self.parse_bitand()?;
        while matches!(self.peek(), Some(Tok::Caret)) {
            self.pos += 1;
            let rhs = self.parse_bitand()?;
            lhs = Expr::Binary(BinOp::BitXor, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn parse_bitand(&mut self) -> Wynik<Expr> {
        let mut lhs = self.parse_shift()?;
        while matches!(self.peek(), Some(Tok::Amp)) {
            self.pos += 1;
            let rhs = self.parse_shift()?;
            lhs = Expr::Binary(BinOp::BitAnd, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn parse_shift(&mut self) -> Wynik<Expr> {
        let mut lhs = self.parse_add()?;
        loop {
            let op = match self.peek() {
                Some(Tok::Shl) => BinOp::Shl,
                Some(Tok::Shr) => BinOp::Shr,
                _ => break,
            };
            self.pos += 1;
            let rhs = self.parse_add()?;
            lhs = Expr::Binary(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn parse_add(&mut self) -> Wynik<Expr> {
        let mut lhs = self.parse_mul()?;
        loop {
            let op = match self.peek() {
                Some(Tok::Plus) => BinOp::Add,
                Some(Tok::Minus) => BinOp::Sub,
                _ => break,
            };
            self.pos += 1;
            let rhs = self.parse_mul()?;
            lhs = Expr::Binary(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn parse_mul(&mut self) -> Wynik<Expr> {
        let mut lhs = self.parse_unary()?;
        loop {
            let op = match self.peek() {
                Some(Tok::Star) => BinOp::Mul,
                Some(Tok::Slash) => BinOp::Div,
                Some(Tok::Percent) => BinOp::Rem,
                _ => break,
            };
            self.pos += 1;
            let rhs = self.parse_unary()?;
            lhs = Expr::Binary(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn parse_unary(&mut self) -> Wynik<Expr> {
        match self.peek() {
            Some(Tok::Minus) => {
                self.pos += 1;
                Ok(Expr::Unary(UnOp::Neg, Box::new(self.parse_unary()?)))
            }
            Some(Tok::Bang) => {
                self.pos += 1;
                Ok(Expr::Unary(UnOp::Not, Box::new(self.parse_unary()?)))
            }
            Some(Tok::Tilde) => {
                self.pos += 1;
                Ok(Expr::Unary(UnOp::BitNot, Box::new(self.parse_unary()?)))
            }
            Some(Tok::Amp) => {
                self.pos += 1;
                match self.bump() {
                    Some(Tok::Ident(name)) => {
                        if matches!(self.peek(), Some(Tok::Dot)) {
                            self.pos += 1;
                            match self.bump() {
                                Some(Tok::Ident(field)) => Ok(Expr::AddrField { var: name, field }),
                                _ => Err(Blad::nowy(self.nr, "po '.' podaj nazwę pola struktury")),
                            }
                        } else {
                            Ok(Expr::AddrVar(name))
                        }
                    }
                    Some(Tok::Str(s)) => Ok(Expr::AddrStr(s)),
                    Some(tok) => Err(Blad::nowy(
                        self.nr,
                        format!(
                            "po '&' podaj nazwę zmiennej albo tekst, a nie {}",
                            tok.opis()
                        ),
                    )),
                    None => Err(Blad::nowy(self.nr, "po '&' nic nie ma")),
                }
            }
            Some(Tok::Star) => {
                self.pos += 1;
                Ok(Expr::Deref(Box::new(self.parse_unary()?)))
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Wynik<Expr> {
        match self.bump() {
            Some(Tok::Int(v)) => Ok(Expr::Int(v)),
            Some(Tok::Str(s)) => Ok(Expr::Str(s)),
            Some(Tok::Var(name)) => {
                if matches!(self.peek(), Some(Tok::Dot)) {
                    self.pos += 1;
                    match self.bump() {
                        Some(Tok::Ident(field)) => Ok(Expr::FieldGet { var: name, field }),
                        _ => Err(Blad::nowy(self.nr, "po '.' podaj nazwę pola struktury")),
                    }
                } else {
                    Ok(Expr::Var(name))
                }
            }
            Some(Tok::Ident(name)) => Ok(Expr::Str(name)),
            Some(Tok::LParen) => {
                let expr = self.parse_expr()?;
                match self.bump() {
                    Some(Tok::RParen) => Ok(expr),
                    _ => Err(Blad::nowy(self.nr, "brak ')' w wyrażeniu")),
                }
            }
            Some(tok) => Err(Blad::nowy(
                self.nr,
                format!("nieoczekiwany {} w wyrażeniu", tok.opis()),
            )),
            None => Err(Blad::nowy(self.nr, "urwane wyrażenie")),
        }
    }
}

fn sprawdz_stmts(
    stmts: &[Stmt],
    vars: &HashSet<String>,
    structs: &HashMap<String, Vec<StructFieldDef>>,
) -> Wynik<()> {
    for stmt in stmts {
        sprawdz_stmt(stmt, vars, structs)?;
    }
    Ok(())
}

fn sprawdz_stmt(
    stmt: &Stmt,
    vars: &HashSet<String>,
    structs: &HashMap<String, Vec<StructFieldDef>>,
) -> Wynik<()> {
    match stmt {
        Stmt::StructDef(def) => {
            for field in &def.fields {
                sprawdz_expr(&field.default, vars, def.line)?;
            }
            Ok(())
        }
        Stmt::NewStruct {
            struct_name, line, ..
        }
        | Stmt::SizeOfStruct {
            struct_name, line, ..
        } => {
            if !structs.contains_key(struct_name) {
                return Err(Blad::nowy(
                    *line,
                    format!("struktura szczur '{struct_name}' nie istnieje"),
                ));
            }
            Ok(())
        }
        Stmt::SetField {
            var_name,
            value,
            line,
            ..
        }
        | Stmt::AddField {
            var_name,
            value,
            line,
            ..
        } => {
            if !vars.contains(var_name) {
                return Err(Blad::nowy(
                    *line,
                    format!("zmienna struktury '{var_name}' nie istnieje"),
                ));
            }
            sprawdz_expr(value, vars, *line)
        }
        Stmt::Set { value, line, .. } => sprawdz_expr(value, vars, *line),
        Stmt::Add { name, value, line } => {
            if !vars.contains(name) {
                return Err(Blad::nowy(
                    *line,
                    format!("'dodaj': zmienna '{name}' nie istnieje. Najpierw 'ustaw'."),
                ));
            }
            sprawdz_expr(value, vars, *line)
        }
        Stmt::Print { text, line } => sprawdz_tekst(text, vars, *line),
        Stmt::Random { lo, hi, line, .. } => {
            sprawdz_expr(lo, vars, *line)?;
            sprawdz_expr(hi, vars, *line)
        }
        Stmt::Choose { .. } => Ok(()),
        Stmt::Repeat { count, body, line } => {
            sprawdz_expr(count, vars, *line)?;
            sprawdz_stmts(body, vars, structs)
        }
        Stmt::While { cond, body, line } => {
            sprawdz_expr(cond, vars, *line)?;
            sprawdz_stmts(body, vars, structs)
        }
        Stmt::If {
            cond,
            then_body,
            else_body,
            line,
        } => {
            sprawdz_expr(cond, vars, *line)?;
            sprawdz_stmts(then_body, vars, structs)?;
            sprawdz_stmts(else_body, vars, structs)
        }
        Stmt::Break { .. } | Stmt::Continue { .. } => Ok(()),
        Stmt::Exit { code, line } => sprawdz_expr(code, vars, *line),
        Stmt::Nomad { inner, .. } => sprawdz_stmt(inner, vars, structs),
        Stmt::Help { .. } | Stmt::Rat { .. } | Stmt::SummonRat { .. } => Ok(()),
        Stmt::Alloc { size, line, .. } => sprawdz_expr(size, vars, *line),
        Stmt::Free { ptr, line } => sprawdz_expr(ptr, vars, *line),
        Stmt::Load { addr, line, .. } => sprawdz_expr(addr, vars, *line),
        Stmt::Store {
            addr, value, line, ..
        } => {
            sprawdz_expr(addr, vars, *line)?;
            sprawdz_expr(value, vars, *line)
        }
        Stmt::Strlen { ptr, line, .. } => sprawdz_expr(ptr, vars, *line),
        Stmt::PrintText { ptr, line } => sprawdz_expr(ptr, vars, *line),
        Stmt::PrintByte { value, line } => sprawdz_expr(value, vars, *line),
        Stmt::ReadByte { .. } => Ok(()),
        Stmt::PrintHex { value, line } => sprawdz_expr(value, vars, *line),
    }
}

fn sprawdz_expr(expr: &Expr, vars: &HashSet<String>, line: usize) -> Wynik<()> {
    match expr {
        Expr::Int(_) | Expr::Str(_) | Expr::AddrStr(_) => Ok(()),
        Expr::Var(name) | Expr::FieldGet { var: name, .. } => {
            if !vars.contains(name) {
                return Err(Blad::nowy(line, format!("zmienna '${name}' nie istnieje")));
            }
            Ok(())
        }
        Expr::AddrVar(name) | Expr::AddrField { var: name, .. } => {
            if !vars.contains(name) {
                return Err(Blad::nowy(
                    line,
                    format!("nie ma zmiennej '{name}', więc nie ma czego adresować"),
                ));
            }
            Ok(())
        }
        Expr::Deref(inner) | Expr::Unary(_, inner) => sprawdz_expr(inner, vars, line),
        Expr::Binary(_, a, b) => {
            sprawdz_expr(a, vars, line)?;
            sprawdz_expr(b, vars, line)
        }
    }
}

fn sprawdz_tekst(tekst: &str, vars: &HashSet<String>, line: usize) -> Wynik<()> {
    let znaki: Vec<char> = tekst.chars().collect();
    let mut i = 0;

    while i < znaki.len() {
        if znaki[i] == '\\' && znaki.get(i + 1) == Some(&'$') {
            i += 2;
            continue;
        }
        if znaki[i] != '$' {
            i += 1;
            continue;
        }

        i += 1;
        let start = i;
        while i < znaki.len() && (znaki[i].is_alphanumeric() || znaki[i] == '_') {
            i += 1;
        }
        if start == i {
            return Err(Blad::nowy(
                line,
                "samotny '$' w 'wypisz'. Użyj '\\$', żeby wypisać dolara.",
            ));
        }
        let nazwa: String = znaki[start..i].iter().collect();
        if !vars.contains(&nazwa) {
            return Err(Blad::nowy(line, format!("zmienna '${nazwa}' nie istnieje")));
        }

        if znaki.get(i) == Some(&'.') {
            i += 1;
            let f_start = i;
            while i < znaki.len() && (znaki[i].is_alphanumeric() || znaki[i] == '_') {
                i += 1;
            }
            if f_start == i {
                return Err(Blad::nowy(
                    line,
                    format!("brak nazwy pola po '${nazwa}.' w 'wypisz'"),
                ));
            }
        }
    }

    Ok(())
}