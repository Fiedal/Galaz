use crate::error::{Blad, Wynik};
use inkwell::OptimizationLevel;
use inkwell::module::Module;
use inkwell::targets::{
    CodeModel, FileType, InitializationConfig, RelocMode, Target, TargetMachine,
};
use std::path::Path;
use std::process::Command;

pub fn zbuduj_obiekt(module: &Module, sciezka: &Path) -> Wynik<()> {
    Target::initialize_native(&InitializationConfig::default())
        .map_err(|e| Blad::bez_linii(format!("LLVM nie wystartował: {e}")))?;

    let triple = TargetMachine::get_default_triple();
    module.set_triple(&triple);
    let target = Target::from_triple(&triple)
        .map_err(|e| Blad::bez_linii(format!("nie znam tej architektury: {e}")))?;
    let maszyna = target
        .create_target_machine(
            &triple,
            "generic",
            "",
            OptimizationLevel::None,
            RelocMode::PIC,
            CodeModel::Default,
        )
        .ok_or_else(|| Blad::bez_linii("LLVM nie umie zrobić maszyny dla tej architektury"))?;

    module.set_data_layout(&maszyna.get_target_data().get_data_layout());
    maszyna
        .write_to_file(module, FileType::Object, sciezka)
        .map_err(|e| Blad::bez_linii(format!("nie mogę zapisać obiektu: {e}")))?;
    Ok(())
}

pub fn linkuj(obiekt: &Path, wyjscie: &Path, cc: &str) -> Wynik<()> {
    let mut kandydaci = vec![cc.to_string()];
    if cc == "cc" {
        kandydaci.push("clang".to_string());
    }

    let mut ostatni = String::new();
    for kompilator in kandydaci {
        match Command::new(&kompilator)
            .arg("-O0")
            .arg(obiekt)
            .arg("-o")
            .arg(wyjscie)
            .output()
        {
            Ok(output) => {
                if output.status.success() {
                    return Ok(());
                }
                ostatni = format!(
                    "{} nie dał rady:\n{}",
                    kompilator,
                    String::from_utf8_lossy(&output.stderr)
                );
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                ostatni = format!("nie ma kompilatora '{kompilator}' w PATH");
            }
            Err(e) => {
                ostatni = format!("nie mogę odpalić '{kompilator}': {e}");
            }
        }
    }

    Err(Blad::bez_linii(format!("linkowanie padło: {ostatni}")))
}
