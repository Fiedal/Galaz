use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

static LICZNIK: AtomicUsize = AtomicUsize::new(0);

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_galaz")
}

fn zrodlo(tresc: &str) -> PathBuf {
    let n = LICZNIK.fetch_add(1, Ordering::SeqCst);
    let sciezka = std::env::temp_dir().join(format!("galaz-test-{}-{n}.konar", std::process::id()));
    fs::write(&sciezka, tresc).expect("nie mogę zapisać testu");
    sciezka
}

fn uruchom(tresc: &str) -> Output {
    let sciezka = zrodlo(tresc);
    let out = Command::new(bin())
        .arg(&sciezka)
        .arg("--ziarno")
        .arg("1")
        .output()
        .expect("nie mogę uruchomić galaz");
    let _ = fs::remove_file(sciezka);
    out
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n")
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).replace("\r\n", "\n")
}

#[test]
fn wypisuje_tekst_i_liczby() {
    let out = uruchom("ustaw x 5;\nwypisz x = $x;\nwypisz 100%;\n");
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(stdout(&out), "x = 5\n100%\n");
}

#[test]
fn wyrazenia_i_pierwszenstwo() {
    let out = uruchom(
        "ustaw a 2 + 3 * 4;\nwypisz $a;\nustaw b (2 + 3) * 4;\nwypisz $b;\nustaw c 1 << 5 | 3;\nwypisz $c;\nustaw d -7 / 2;\nwypisz $d;\n",
    );
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(stdout(&out), "14\n20\n35\n-3\n");
}

#[test]
fn petle_i_warunki() {
    let out = uruchom(
        "ustaw i 0;\ndopóki $i < 3;\n  dodaj i 1;\n  jeśli $i == 2;\n    dalej;\n  koniec;\n  wypisz $i;\nkoniec;\npowtórz 2;\n  wypisz raz;\nkoniec;\n",
    );
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(stdout(&out), "1\n3\nraz\nraz\n");
}

#[test]
fn przerwij_wychodzi_z_petli() {
    let out = uruchom(
        "ustaw i 0;\ndopóki 1;\n  dodaj i 1;\n  jeśli $i == 4;\n    przerwij;\n  koniec;\nkoniec;\nwypisz $i;\n",
    );
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(stdout(&out), "4\n");
}

#[test]
fn wskazniki_i_alokacja() {
    let out = uruchom(
        "alokuj q 32;\npisz $q 4242;\nczytaj v $q;\nwypisz $v;\npisz_bajt $q + 8 65;\nczytaj_bajt b $q + 8;\nwypisz_bajt $b;\nwypisz;\ndlugosc n $q + 8;\nwypisz $n;\nzwolnij $q;\n",
    );
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(stdout(&out), "4242\nA\n1\n");
}

#[test]
fn adres_zmiennej_i_deref() {
    let out =
        uruchom("ustaw x 77;\nustaw p &x;\npisz $p 88;\nwypisz $x;\nustaw y *$p;\nwypisz $y;\n");
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(stdout(&out), "88\n88\n");
}

#[test]
fn wybor_i_losowanie_sa_powtarzalne() {
    let zrodlo = "losuj x 1 100;\nwypisz $x;\nwybierz g a|b|c;\nwypisz_tekst $g;\n";
    let a = uruchom(zrodlo);
    let b = uruchom(zrodlo);
    assert!(a.status.success(), "{}", stderr(&a));
    assert_eq!(stdout(&a), stdout(&b));
}

#[test]
fn brainfuck_jest_zupełny() {
    let sciezka = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/bf.konar");
    let out = Command::new(bin())
        .arg(&sciezka)
        .arg("--ziarno")
        .arg("1")
        .output()
        .expect("nie mogę uruchomić galaz");
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(stdout(&out), "Hello World!\n");
}

#[test]
fn blad_skladni_podaje_linie() {
    let out = uruchom("ustaw x 1;\nwypisz $nie_ma;\n");
    assert!(!out.status.success());
    let e = stderr(&out);
    assert!(e.contains("linia 2"), "{e}");
    assert!(e.contains("nie_ma"), "{e}");
}

#[test]
fn nieznana_komenda_to_blad() {
    let out = uruchom("tańcz;");
    assert!(!out.status.success());
    assert!(stderr(&out).contains("Bredzisz"), "{}", stderr(&out));
}

#[test]
fn niezamkniety_blok_to_blad() {
    let out = uruchom("powtórz 2;\nwypisz raz;\n");
    assert!(!out.status.success());
    assert!(stderr(&out).contains("koniec"), "{}", stderr(&out));
}

#[test]
fn dodaj_wymaga_istniejacej_zmiennej() {
    let out = uruchom("dodaj x 1;\n");
    assert!(!out.status.success());
    assert!(stderr(&out).contains("nie istnieje"), "{}", stderr(&out));
}

#[test]
fn dzielenie_przez_zero_konczy_program() {
    let out = uruchom("ustaw x 1;\nustaw y 0;\nustaw z $x / $y;\nwypisz $z;\n");
    assert!(!out.status.success());
    assert!(stderr(&out).contains("Szczur"), "{}", stderr(&out));
}

#[test]
fn wypisz_tekst_i_dlugosc() {
    let out = uruchom(
        "ustaw s \"zażółć\";\nwypisz_tekst $s;\ndlugosc n $s;\nwypisz $n;\nwypisz koszt: \\$5;\n",
    );
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(stdout(&out), "zażółć\n10\nkoszt: $5\n");
}

#[test]
fn brak_srednika_to_blad() {
    let out = uruchom("ustaw x 1\nwypisz $x;\n");
    assert!(!out.status.success());
    let e = stderr(&out);
    assert!(e.contains("linia 1"), "{e}");
    assert!(e.contains(";"), "{e}");
}

#[test]
fn sredniki_w_tekscie_sa_mozliwe() {
    let out = uruchom("wypisz a;b;\nwypisz koniec;;\nustaw s \"a;b\";\nwypisz_tekst $s;\n");
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(stdout(&out), "a;b\nkoniec;\na;b\n");
}

#[test]
fn pomoc_i_dokumentacja_znaja_komendy() {
    let pomoc = Command::new(bin())
        .arg("pomoc")
        .arg("czytaj_bajt")
        .output()
        .expect("nie mogę uruchomić galaz");
    assert!(pomoc.status.success());
    assert!(stdout(&pomoc).contains("czytaj_bajt"));

    let docs = Command::new(bin())
        .arg("dokumentacja")
        .output()
        .expect("nie mogę uruchomić galaz");
    assert!(docs.status.success());
    let tekst = stdout(&docs);
    for komenda in [
        "ustaw",
        "dodaj",
        "wypisz",
        "wypisz_tekst",
        "powtórz",
        "dopóki",
        "jeśli",
        "alokuj",
        "pisz_bajt",
        "wezwij_szczura",
    ] {
        assert!(tekst.contains(komenda), "brak {komenda} w dokumentacji");
    }
}
#[test]
fn struktury_szczur_dzialaja() {
    let kod = "\
szczur Punkt {
    x 5;
    y 10;
};
nowy_szczur p Punkt;
wypisz $p.x $p.y;
ustaw p.x 20;
dodaj p.y 7;
ustaw suma $p.x + $p.y;
wypisz $suma;
ustaw adr &p.x;
pisz $adr 100;
wypisz $p.x;
rozmiar sz Punkt;
wypisz $sz;
";
    let out = uruchom(kod);
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(stdout(&out), "5 10\n37\n100\n16\n");
}