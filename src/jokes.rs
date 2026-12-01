//! Rzeczy, które nie mają nic wspólnego z Turingiem, ale mają wszystko
//! wspólnego z kołem KoNaR.

pub const SZCZUR: &str = r#"          \ 
           \   _..----.._    _
            .'  .--.    "-.(0)_
'-.__.-'"'=:|   ,  _)_ \__ . c\'-..
             '''------'---''---'-""#;

fn zawin(tekst: &str, szer: usize) -> Vec<String> {
    let mut linie = Vec::new();
    let mut biezaca = String::new();

    for slowo in tekst.split_whitespace() {
        let dlugosc = slowo.chars().count();

        if dlugosc > szer {
            if !biezaca.is_empty() {
                linie.push(std::mem::take(&mut biezaca));
            }
            let mut kawalek = String::new();
            for znak in slowo.chars() {
                kawalek.push(znak);
                if kawalek.chars().count() == szer {
                    linie.push(std::mem::take(&mut kawalek));
                }
            }
            biezaca = kawalek;
            continue;
        }

        if biezaca.is_empty() {
            biezaca.push_str(slowo);
        } else if biezaca.chars().count() + 1 + dlugosc <= szer {
            biezaca.push(' ');
            biezaca.push_str(slowo);
        } else {
            linie.push(std::mem::take(&mut biezaca));
            biezaca.push_str(slowo);
        }
    }

    if !biezaca.is_empty() || linie.is_empty() {
        linie.push(biezaca);
    }

    linie
}

pub fn dymek(tekst: &str, szer: usize) -> String {
    let linie = zawin(tekst, szer);
    let w = linie.iter().map(|l| l.chars().count()).max().unwrap_or(0);

    let mut out = String::new();
    out.push(' ');
    out.push_str(&"_".repeat(w + 2));
    out.push('\n');

    for linia in &linie {
        let pad = w.saturating_sub(linia.chars().count());
        out.push_str(&format!("| {linia}{} |\n", " ".repeat(pad)));
    }

    out.push(' ');
    out.push_str(&"-".repeat(w + 2));
    out.push('\n');
    out.push_str(SZCZUR);
    out.push('\n');
    out
}
