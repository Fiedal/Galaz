mod ast;
mod codegen;
mod docs;
mod error;
mod jokes;
mod link;
mod parser;

use crate::error::{Blad, Wynik};
use inkwell::context::Context;
use inkwell::module::Module;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

struct Opcje {
    seed: Option<i64>,
    zachowaj: bool,
    cc: String,
    output: Option<PathBuf>,
}

fn main() {
    if let Err(e) = run() {
        eprintln!("galaz: {e}");
        std::process::exit(2);
    }
}

fn run() -> Wynik<()> {
    let mut args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        return Err(Blad::bez_linii("podaj plik .konar (albo --help)"));
    }

    let pierwszy = args.remove(0);
    match pierwszy.as_str() {
        "-h" | "--help" => {
            pomoc_cli();
            Ok(())
        }
        "-V" | "--version" => {
            println!("galaz {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        "dokumentacja" => {
            print!("{}", docs::markdown());
            Ok(())
        }
        "pomoc" => {
            print!("{}", docs::pomoc(args.first().map(String::as_str)));
            Ok(())
        }
        "ir" => {
            let (plik, opcje) = parse_opts(args)?;
            kompiluj(&plik, opcje.seed, |module| {
                let ir = module.print_to_string().to_string();
                match &opcje.output {
                    Some(sciezka) => fs::write(sciezka, ir).map_err(|e| {
                        Blad::bez_linii(format!("nie mogę zapisać {}: {e}", sciezka.display()))
                    }),
                    None => {
                        print!("{ir}");
                        Ok(())
                    }
                }
            })
        }
        "obj" => {
            let (plik, opcje) = parse_opts(args)?;
            let wyjscie = opcje
                .output
                .clone()
                .ok_or_else(|| Blad::bez_linii("'obj' wymaga -o <plik.o>"))?;
            kompiluj(&plik, opcje.seed, |module| {
                link::zbuduj_obiekt(module, &wyjscie)
            })
        }
        "build" => {
            let (plik, opcje) = parse_opts(args)?;
            let wyjscie = opcje
                .output
                .clone()
                .ok_or_else(|| Blad::bez_linii("'build' wymaga -o <program>"))?;
            let dir = temp_dir();
            fs::create_dir_all(&dir).map_err(|e| {
                Blad::bez_linii(format!("nie mogę stworzyć {}: {e}", dir.display()))
            })?;
            let obj = dir.join("program.o");
            let wynik = (|| -> Wynik<()> {
                kompiluj(&plik, opcje.seed, |module| {
                    link::zbuduj_obiekt(module, &obj)
                })?;
                link::linkuj(&obj, &wyjscie, &opcje.cc)
            })();
            posprzataj(&dir, opcje.zachowaj);
            wynik
        }
        "run" => {
            let (plik, opcje) = parse_opts(args)?;
            uruchom(&plik, opcje)
        }
        _ => {
            let mut reszta = args;
            reszta.insert(0, pierwszy);
            let (plik, opcje) = parse_opts(reszta)?;
            uruchom(&plik, opcje)
        }
    }
}

fn uruchom(plik: &Path, opcje: Opcje) -> Wynik<()> {
    let dir = temp_dir();
    fs::create_dir_all(&dir)
        .map_err(|e| Blad::bez_linii(format!("nie mogę stworzyć {}: {e}", dir.display())))?;
    let obj = dir.join("program.o");
    let exe = dir.join("program");

    let wynik = (|| -> Wynik<std::process::ExitStatus> {
        kompiluj(plik, opcje.seed, |module| link::zbuduj_obiekt(module, &obj))?;
        link::linkuj(&obj, &exe, &opcje.cc)?;
        Command::new(&exe)
            .status()
            .map_err(|e| Blad::bez_linii(format!("nie mogę odpalić programu: {e}")))
    })();

    posprzataj(&dir, opcje.zachowaj);
    let status = wynik?;

    if let Some(kod) = status.code()
        && kod != 0
    {
        std::process::exit(kod);
    }
    Ok(())
}

fn kompiluj<T>(
    sciezka: &Path,
    seed: Option<i64>,
    akcja: impl FnOnce(&Module<'_>) -> Wynik<T>,
) -> Wynik<T> {
    let zrodlo = fs::read_to_string(sciezka)
        .map_err(|e| Blad::bez_linii(format!("nie mogę przeczytać {}: {e}", sciezka.display())))?;
    let sparsowane = parser::parsuj(&zrodlo)?;
    let context = Context::create();
    let module = codegen::generuj(
        &context,
        &sparsowane.program,
        &sparsowane.vars,
        &sparsowane.structs,
        seed,
    )?;
    akcja(&module)
}

fn parse_opts(args: Vec<String>) -> Wynik<(PathBuf, Opcje)> {
    let mut plik = None;
    let mut opcje = Opcje {
        seed: None,
        zachowaj: false,
        cc: env::var("CC").unwrap_or_else(|_| "cc".to_string()),
        output: None,
    };

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--ziarno" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    return Err(Blad::bez_linii("--ziarno potrzebuje liczby"));
                };
                opcje.seed =
                    Some(v.parse::<i64>().map_err(|_| {
                        Blad::bez_linii(format!("'{v}' to nie jest ziarno losowania"))
                    })?);
            }
            "--zachowaj" => opcje.zachowaj = true,
            "--cc" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    return Err(Blad::bez_linii("--cc potrzebuje nazwy programu"));
                };
                opcje.cc = v.clone();
            }
            "-o" | "--output" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    return Err(Blad::bez_linii("-o potrzebuje ścieżki"));
                };
                opcje.output = Some(PathBuf::from(v));
            }
            arg if arg.starts_with('-') => {
                return Err(Blad::bez_linii(format!("nie znam opcji '{arg}'")));
            }
            arg => {
                if plik.is_some() {
                    return Err(Blad::bez_linii(format!(
                        "podano więcej niż jeden plik (drugi to '{arg}')"
                    )));
                }
                plik = Some(PathBuf::from(arg));
            }
        }
        i += 1;
    }

    let plik = plik.ok_or_else(|| Blad::bez_linii("podaj plik .konar"))?;
    Ok((plik, opcje))
}

fn temp_dir() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    env::temp_dir().join(format!("galaz-{}-{nanos}", std::process::id()))
}

fn posprzataj(dir: &Path, zachowaj: bool) {
    if zachowaj {
        eprintln!("galaz: zostawiam pliki w {}", dir.display());
    } else {
        let _ = fs::remove_dir_all(dir);
    }
}

fn pomoc_cli() {
    println!(
        r#"Gałąź — esolang kompilowany przez LLVM/inkwell.

Użycie:
  galaz <plik.konar> [opcje]        skompiluj i uruchom
  galaz run <plik.konar> [opcje]    to samo
  galaz build <plik.konar> -o plik  skompiluj do programu
  galaz obj <plik.konar> -o plik.o  zapisz obiekt
  galaz ir <plik.konar> [-o plik]   wypisz LLVM IR
  galaz dokumentacja                wypisz Markdown z komendami
  galaz pomoc [komenda]             wypisz pomoc języka

Opcje:
  --ziarno N       ziarno losowania (domyślnie czas)
  --zachowaj       zostaw pliki tymczasowe
  --cc PROGRAM     kompilator C do linkowania (domyślnie cc, potem clang)

Każda komenda kończy się średnikiem, jak w C. Jedna komenda na linię.
Wartości są 64-bitowe. Tekst to adres bajtów zakończonych zerem.
Wskaźniki są surowe. Szczur nie odpowiada za segfaulty."#
    );
}
