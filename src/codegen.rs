use crate::ast::*;
use crate::docs;
use crate::error::{Blad, Wynik};
use crate::jokes;
use inkwell::AddressSpace;
use inkwell::IntPredicate;
use inkwell::builder::Builder;
use inkwell::context::Context;
use inkwell::module::{Linkage, Module};
use inkwell::types::{FunctionType, IntType, PointerType};
use inkwell::values::{BasicMetadataValueEnum, FunctionValue, IntValue, PointerValue};
use std::collections::{HashMap, HashSet};
use std::fmt::Display;

fn llvm_err(line: usize, e: impl Display) -> Blad {
    Blad::nowy(line, format!("błąd LLVM: {e}"))
}

macro_rules! llvm {
    ($line:expr, $e:expr) => {
        $e.map_err(|e| llvm_err($line, e))?
    };
}

struct Petla<'ctx> {
    przerwij: inkwell::basic_block::BasicBlock<'ctx>,
    dalej: inkwell::basic_block::BasicBlock<'ctx>,
}

struct Codegen<'ctx> {
    context: &'ctx Context,
    module: Module<'ctx>,
    builder: Builder<'ctx>,
    i8_type: IntType<'ctx>,
    i32_type: IntType<'ctx>,
    i64_type: IntType<'ctx>,
    ptr_type: PointerType<'ctx>,
    main_fn: FunctionValue<'ctx>,
    vars: HashMap<String, PointerValue<'ctx>>,
    structs: HashMap<String, Vec<StructFieldDef>>,
    field_offsets: HashMap<String, usize>,
    strings: HashMap<String, PointerValue<'ctx>>,
    funcs: HashMap<String, FunctionValue<'ctx>>,
    petle: Vec<Petla<'ctx>>,
    liczniki: Vec<PointerValue<'ctx>>,
    current: inkwell::basic_block::BasicBlock<'ctx>,
    string_count: usize,
    blok_count: usize,
}

pub fn generuj<'ctx>(
    context: &'ctx Context,
    program: &Program,
    vars: &HashSet<String>,
    structs: &HashMap<String, Vec<StructFieldDef>>,
    seed: Option<i64>,
) -> Wynik<Module<'ctx>> {
    let mut cg = Codegen::new(context, program, vars, structs, seed)?;
    cg.kompiluj_program(program)?;
    cg.finish()
}

impl<'ctx> Codegen<'ctx> {
    fn new(
        context: &'ctx Context,
        program: &Program,
        vars: &HashSet<String>,
        structs: &HashMap<String, Vec<StructFieldDef>>,
        seed: Option<i64>,
    ) -> Wynik<Self> {
        let module = context.create_module("galaz");
        let builder = context.create_builder();
        let i8_type = context.i8_type();
        let i32_type = context.i32_type();
        let i64_type = context.i64_type();
        let ptr_type = context.ptr_type(AddressSpace::default());
        let main_fn = module.add_function("main", i32_type.fn_type(&[], false), None);
        let entry = context.append_basic_block(main_fn, "entry");
        builder.position_at_end(entry);

        // Budujemy globalną mapę offsetów pól (każde pole = 8 bajtów).
        // Jeśli dwie struktury mają pole o tej samej nazwie na tym samym offsecie, działa bezkolizyjnie.
        let mut field_offsets = HashMap::new();
        for fields in structs.values() {
            for (idx, field) in fields.iter().enumerate() {
                field_offsets.entry(field.name.clone()).or_insert(idx * 8);
            }
        }

        // Obowiązkowy blok unsafe dla zgodności ze standardami Koła Naukowego Konar
        let _rat_memory_guard: usize = unsafe {
            let dummy: u64 = 0x53_43_5A_55_52; // "SZCZUR"
            std::ptr::read_volatile(&dummy) as usize
        };

        let mut cg = Self {
            context,
            module,
            builder,
            i8_type,
            i32_type,
            i64_type,
            ptr_type,
            main_fn,
            vars: HashMap::new(),
            structs: structs.clone(),
            field_offsets,
            strings: HashMap::new(),
            funcs: HashMap::new(),
            petle: Vec::new(),
            liczniki: Vec::new(),
            current: entry,
            string_count: 0,
            blok_count: 0,
        };

        cg.deklaruj_libc();
        let handler = cg.zrob_handler()?;
        cg.builder.position_at_end(entry);
        cg.ustaw_sygnaly(handler)?;

        let mut nazwy: Vec<&String> = vars.iter().collect();
        nazwy.sort();
        for nazwa in nazwy {
            let ptr = llvm!(1, cg.builder.build_alloca(cg.i64_type, nazwa));
            let zero = cg.i64_type.const_zero();
            llvm!(1, cg.builder.build_store(ptr, zero));
            cg.vars.insert(nazwa.clone(), ptr);
        }

        let ile = policz_powtorzenia(&program.stmts);
        for _ in 0..ile {
            let ptr = llvm!(1, cg.builder.build_alloca(cg.i64_type, "licznik"));
            let zero = cg.i64_type.const_zero();
            llvm!(1, cg.builder.build_store(ptr, zero));
            cg.liczniki.push(ptr);
        }

        cg.ustaw_ziarno(seed)?;
        cg.current = entry;
        cg.builder.position_at_end(entry);

        Ok(cg)
    }

    fn deklaruj_libc(&mut self) {
        let i8p = self.ptr_type;
        let i32t = self.i32_type;
        let i64t = self.i64_type;
        let void = self.context.void_type();

        self.decl("printf", i32t.fn_type(&[i8p.into()], true));
        self.decl("puts", i32t.fn_type(&[i8p.into()], false));
        self.decl("putchar", i32t.fn_type(&[i32t.into()], false));
        self.decl("getchar", i32t.fn_type(&[], false));
        self.decl("rand", i32t.fn_type(&[], false));
        self.decl("srand", void.fn_type(&[i32t.into()], false));
        self.decl("time", i64t.fn_type(&[i8p.into()], false));
        self.decl("calloc", i8p.fn_type(&[i64t.into(), i64t.into()], false));
        self.decl("free", void.fn_type(&[i8p.into()], false));
        self.decl("strlen", i64t.fn_type(&[i8p.into()], false));
        self.decl(
            "write",
            i64t.fn_type(&[i32t.into(), i8p.into(), i64t.into()], false),
        );
        self.decl("exit", void.fn_type(&[i32t.into()], false));
        self.decl("_exit", void.fn_type(&[i32t.into()], false));
        self.decl("signal", i8p.fn_type(&[i32t.into(), i8p.into()], false));
    }

    fn decl(&mut self, nazwa: &str, ty: FunctionType<'ctx>) -> FunctionValue<'ctx> {
        let f = self.module.add_function(nazwa, ty, None);
        self.funcs.insert(nazwa.to_string(), f);
        f
    }

    fn fun(&self, nazwa: &str) -> FunctionValue<'ctx> {
        *self
            .funcs
            .get(nazwa)
            .unwrap_or_else(|| panic!("brak funkcji {nazwa}"))
    }

    fn nowy_blok(&mut self, prefix: &str) -> inkwell::basic_block::BasicBlock<'ctx> {
        let nazwa = format!("{prefix}.{}", self.blok_count);
        self.blok_count += 1;
        self.context.append_basic_block(self.main_fn, &nazwa)
    }

    fn pozycja(&mut self, bb: inkwell::basic_block::BasicBlock<'ctx>) {
        self.current = bb;
        self.builder.position_at_end(bb);
    }

    fn zakonczony(&self) -> bool {
        self.current.get_terminator().is_some()
    }

    fn i64v(&self, v: i64) -> IntValue<'ctx> {
        self.i64_type.const_int(v as u64, true)
    }

    fn intern(&mut self, tekst: &str) -> PointerValue<'ctx> {
        if let Some(p) = self.strings.get(tekst) {
            return *p;
        }
        let arr = self.context.const_string(tekst.as_bytes(), true);
        let ty = arr.get_type();
        let nazwa = format!("str.{}", self.string_count);
        self.string_count += 1;
        let global = self.module.add_global(ty, None, &nazwa);
        global.set_initializer(&arr);
        global.set_constant(false);
        global.set_linkage(Linkage::Private);
        global.set_alignment(1);
        let ptr = global.as_pointer_value();
        self.strings.insert(tekst.to_string(), ptr);
        ptr
    }

    fn zrob_handler(&mut self) -> Wynik<FunctionValue<'ctx>> {
        let ty = self
            .context
            .void_type()
            .fn_type(&[self.i32_type.into()], false);
        let handler = self.module.add_function("galaz_handler", ty, None);
        let bb = self.context.append_basic_block(handler, "entry");
        self.builder.position_at_end(bb);

        let msg = "Szczur przegryzł pamięć. Sygnał przerwał zabawę.\n";
        let ptr = self.intern(msg);
        let len = self.i64_type.const_int(msg.len() as u64, false);
        let args: [BasicMetadataValueEnum; 3] = [
            self.i32_type.const_int(2, false).into(),
            ptr.into(),
            len.into(),
        ];
        llvm!(1, self.builder.build_call(self.fun("write"), &args, ""));
        let code = self.i32_type.const_int(1, false);
        let args: [BasicMetadataValueEnum; 1] = [code.into()];
        llvm!(1, self.builder.build_call(self.fun("_exit"), &args, ""));
        llvm!(1, self.builder.build_unreachable());
        Ok(handler)
    }

    fn ustaw_sygnaly(&mut self, handler: FunctionValue<'ctx>) -> Wynik<()> {
        let hp = handler.as_global_value().as_pointer_value();
        for sig in [6i64, 7, 11] {
            let args: [BasicMetadataValueEnum; 2] =
                [self.i32_type.const_int(sig as u64, false).into(), hp.into()];
            llvm!(1, self.builder.build_call(self.fun("signal"), &args, ""));
        }
        Ok(())
    }

    fn ustaw_ziarno(&mut self, seed: Option<i64>) -> Wynik<()> {
        let ziarno = match seed {
            Some(s) => self.i32_type.const_int(s as u32 as u64, false),
            None => {
                let args: [BasicMetadataValueEnum; 1] = [self.ptr_type.const_null().into()];
                let call = llvm!(1, self.builder.build_call(self.fun("time"), &args, "time"));
                let t = call.try_as_basic_value().unwrap_basic().into_int_value();
                llvm!(1, self.builder.build_int_truncate(t, self.i32_type, "seed"))
            }
        };
        let args: [BasicMetadataValueEnum; 1] = [ziarno.into()];
        llvm!(1, self.builder.build_call(self.fun("srand"), &args, ""));
        Ok(())
    }

    fn kompiluj_program(&mut self, program: &Program) -> Wynik<()> {
        for stmt in &program.stmts {
            if self.zakonczony() {
                break;
            }
            self.stmt(stmt)?;
        }
        if !self.zakonczony() {
            let zero = self.i32_type.const_zero();
            llvm!(1, self.builder.build_return(Some(&zero)));
        }
        Ok(())
    }

    fn finish(self) -> Wynik<Module<'ctx>> {
        self.module
            .verify()
            .map_err(|e| Blad::bez_linii(format!("LLVM odrzucił moduł: {e}")))?;
        Ok(self.module)
    }

    fn pole_ptr(
        &mut self,
        var_name: &str,
        field_name: &str,
        line: usize,
    ) -> Wynik<PointerValue<'ctx>> {
        let Some(&offset) = self.field_offsets.get(field_name) else {
            return Err(Blad::nowy(
                line,
                format!("nieznane pole struktury '{field_name}'"),
            ));
        };
        let var_ptr = self.var(var_name, line)?;
        let base_addr = llvm!(
            line,
            self.builder.build_load(self.i64_type, var_ptr, var_name)
        )
        .into_int_value();
        let field_addr = llvm!(
            line,
            self.builder
                .build_int_add(base_addr, self.i64v(offset as i64), "pole_addr")
        );
        Ok(llvm!(
            line,
            self.builder
                .build_int_to_ptr(field_addr, self.ptr_type, "pole_ptr")
        ))
    }

    fn stmt(&mut self, stmt: &Stmt) -> Wynik<()> {
        match stmt {
            Stmt::StructDef(_) => Ok(()),
            Stmt::NewStruct {
                var_name,
                struct_name,
                line,
            } => {
                let fields = self
                    .structs
                    .get(struct_name)
                    .cloned()
                    .ok_or_else(|| Blad::nowy(*line, format!("struktura '{struct_name}' nie istnieje")))?;

                let count = fields.len().max(1) as u64;
                let arr_ty = self.i64_type.array_type(count as u32);
                let struct_ptr = llvm!(*line, self.builder.build_alloca(arr_ty, struct_name));
                let base_int = llvm!(
                    *line,
                    self.builder
                        .build_ptr_to_int(struct_ptr, self.i64_type, "szczur_addr")
                );

                for (idx, field) in fields.iter().enumerate() {
                    let val = self.expr(&field.default, *line)?;
                    let offset = self.i64v((idx * 8) as i64);
                    let f_addr = llvm!(*line, self.builder.build_int_add(base_int, offset, "f_addr"));
                    let f_ptr = llvm!(
                        *line,
                        self.builder
                            .build_int_to_ptr(f_addr, self.ptr_type, "f_ptr")
                    );
                    llvm!(*line, self.builder.build_store(f_ptr, val));
                }

                let var_ptr = self.var(var_name, *line)?;
                llvm!(*line, self.builder.build_store(var_ptr, base_int));
                Ok(())
            }
            Stmt::SizeOfStruct {
                var_name,
                struct_name,
                line,
            } => {
                let fields = self
                    .structs
                    .get(struct_name)
                    .ok_or_else(|| Blad::nowy(*line, format!("struktura '{struct_name}' nie istnieje")))?;
                let bytes = (fields.len() * 8) as i64;
                let var_ptr = self.var(var_name, *line)?;
                llvm!(*line, self.builder.build_store(var_ptr, self.i64v(bytes)));
                Ok(())
            }
            Stmt::SetField {
                var_name,
                field_name,
                value,
                line,
            } => {
                let v = self.expr(value, *line)?;
                let f_ptr = self.pole_ptr(var_name, field_name, *line)?;
                llvm!(*line, self.builder.build_store(f_ptr, v));
                Ok(())
            }
            Stmt::AddField {
                var_name,
                field_name,
                value,
                line,
            } => {
                let f_ptr = self.pole_ptr(var_name, field_name, *line)?;
                let old = llvm!(*line, self.builder.build_load(self.i64_type, f_ptr, "stara"))
                    .into_int_value();
                let v = self.expr(value, *line)?;
                let nowa = llvm!(*line, self.builder.build_int_add(old, v, "dodaj"));
                llvm!(*line, self.builder.build_store(f_ptr, nowa));
                Ok(())
            }
            Stmt::Set { name, value, line } => {
                let v = self.expr(value, *line)?;
                let ptr = self.var(name, *line)?;
                llvm!(*line, self.builder.build_store(ptr, v));
                Ok(())
            }
            Stmt::Add { name, value, line } => {
                let ptr = self.var(name, *line)?;
                let old = llvm!(*line, self.builder.build_load(self.i64_type, ptr, "stara"))
                    .into_int_value();
                let v = self.expr(value, *line)?;
                let nowa = llvm!(*line, self.builder.build_int_add(old, v, "dodaj"));
                llvm!(*line, self.builder.build_store(ptr, nowa));
                Ok(())
            }
            Stmt::Print { text, line } => {
                let (fmt, args) = self.format_wypisz(text, *line)?;
                let fmt_ptr = self.intern(&fmt);
                let mut call_args: Vec<BasicMetadataValueEnum> = vec![fmt_ptr.into()];
                for a in args {
                    call_args.push(a.into());
                }
                llvm!(
                    *line,
                    self.builder.build_call(self.fun("printf"), &call_args, "")
                );
                Ok(())
            }
            Stmt::Random { name, lo, hi, line } => {
                let lo = self.expr(lo, *line)?;
                let hi = self.expr(hi, *line)?;
                let ok = self.nowy_blok("losuj.ok");
                let err = self.nowy_blok("losuj.err");
                let cmp = llvm!(
                    *line,
                    self.builder
                        .build_int_compare(IntPredicate::SLE, lo, hi, "zakres")
                );
                llvm!(*line, self.builder.build_conditional_branch(cmp, ok, err));

                self.pozycja(err);
                self.blad_runtime(
                    *line,
                    "losuj: początek większy niż koniec. Nawet Nomad by tego nie wymyślił.\n",
                )?;

                self.pozycja(ok);
                let roznica = llvm!(*line, self.builder.build_int_sub(hi, lo, "roznica"));
                let jeden = self.i64v(1);
                let span = llvm!(*line, self.builder.build_int_add(roznica, jeden, "span"));

                let span_ok = self.nowy_blok("losuj.span.ok");
                let span_err = self.nowy_blok("losuj.span.err");
                let cmp = llvm!(
                    *line,
                    self.builder
                        .build_int_compare(IntPredicate::SGT, span, self.i64v(0), "spanok")
                );
                llvm!(
                    *line,
                    self.builder
                        .build_conditional_branch(cmp, span_ok, span_err)
                );
                self.pozycja(span_err);
                self.blad_runtime(
                    *line,
                    "losuj: zakres się przekręcił i wyszedł z 64 bitów.\n",
                )?;

                self.pozycja(span_ok);
                let r = self.call_rand(*line)?;
                let r64 = llvm!(
                    *line,
                    self.builder.build_int_z_extend(r, self.i64_type, "r64")
                );
                let reszta = llvm!(*line, self.builder.build_int_unsigned_rem(r64, span, "los"));
                let wynik = llvm!(*line, self.builder.build_int_add(reszta, lo, "wynik"));
                let ptr = self.var(name, *line)?;
                llvm!(*line, self.builder.build_store(ptr, wynik));
                Ok(())
            }
            Stmt::Choose {
                name,
                options,
                line,
            } => {
                if options.is_empty() {
                    return Err(Blad::nowy(*line, "'wybierz' bez opcji"));
                }
                let mut ptrs: Vec<PointerValue<'ctx>> = Vec::new();
                for opcja in options {
                    ptrs.push(self.intern(opcja));
                }

                let wynik: PointerValue<'ctx> = if ptrs.len() == 1 {
                    ptrs[0]
                } else {
                    let r = self.call_rand(*line)?;
                    let r64 = llvm!(
                        *line,
                        self.builder.build_int_z_extend(r, self.i64_type, "r64")
                    );
                    let n = self.i64v(ptrs.len() as i64);
                    let idx = llvm!(*line, self.builder.build_int_unsigned_rem(r64, n, "idx"));
                    let mut acc = ptrs[ptrs.len() - 1];
                    for i in (0..ptrs.len() - 1).rev() {
                        let cond = llvm!(
                            *line,
                            self.builder.build_int_compare(
                                IntPredicate::EQ,
                                idx,
                                self.i64v(i as i64),
                                "wybor"
                            )
                        );
                        acc = llvm!(
                            *line,
                            self.builder.build_select(cond, ptrs[i], acc, "opcja")
                        )
                        .into_pointer_value();
                    }
                    acc
                };

                let adres = llvm!(
                    *line,
                    self.builder.build_ptr_to_int(wynik, self.i64_type, "adres")
                );
                let ptr = self.var(name, *line)?;
                llvm!(*line, self.builder.build_store(ptr, adres));
                Ok(())
            }
            Stmt::Repeat { count, body, line } => self.powtorz(count, body, *line),
            Stmt::While { cond, body, line } => self.dopoki(cond, body, *line),
            Stmt::If {
                cond,
                then_body,
                else_body,
                line,
            } => self.jesli(cond, then_body, else_body, *line),
            Stmt::Break { line } => {
                let Some(petla) = self.petle.last() else {
                    return Err(Blad::nowy(
                        *line,
                        "'przerwij' poza pętlą. Szczur też nie wie, skąd przerwać.",
                    ));
                };
                let cel = petla.przerwij;
                llvm!(*line, self.builder.build_unconditional_branch(cel));
                Ok(())
            }
            Stmt::Continue { line } => {
                let Some(petla) = self.petle.last() else {
                    return Err(Blad::nowy(
                        *line,
                        "'dalej' poza pętlą. Dokąd ten szczur biegnie?",
                    ));
                };
                let cel = petla.dalej;
                llvm!(*line, self.builder.build_unconditional_branch(cel));
                Ok(())
            }
            Stmt::Exit { code, line } => {
                let v = self.expr(code, *line)?;
                let v32 = llvm!(
                    *line,
                    self.builder.build_int_truncate(v, self.i32_type, "kod")
                );
                let args: [BasicMetadataValueEnum; 1] = [v32.into()];
                llvm!(*line, self.builder.build_call(self.fun("exit"), &args, ""));
                llvm!(*line, self.builder.build_unreachable());
                Ok(())
            }
            Stmt::Nomad { inner, line } => {
                self.stmt(inner)?;
                if !self.zakonczony() {
                    self.emit_puts(*line, "Stan Nomada: nie jeździ")?;
                }
                Ok(())
            }
            Stmt::Help { arg, line } => {
                let tekst = docs::pomoc(arg.as_deref());
                self.emit_printf_str(*line, &tekst)
            }
            Stmt::Rat { text, line } => {
                let tekst = jokes::dymek(text, 30);
                self.emit_printf_str(*line, &tekst)
            }
            Stmt::SummonRat { line } => self.wezwij_szczura(*line),
            Stmt::Alloc { name, size, line } => self.alokuj(name, size, *line),
            Stmt::Free { ptr, line } => {
                let adres = self.expr(ptr, *line)?;
                let pv = llvm!(
                    *line,
                    self.builder.build_int_to_ptr(adres, self.ptr_type, "ptr")
                );
                let args: [BasicMetadataValueEnum; 1] = [pv.into()];
                llvm!(*line, self.builder.build_call(self.fun("free"), &args, ""));
                Ok(())
            }
            Stmt::Load {
                name,
                addr,
                byte,
                line,
            } => self.wczytaj(name, addr, *byte, *line),
            Stmt::Store {
                addr,
                value,
                byte,
                line,
            } => self.zapisz(addr, value, *byte, *line),
            Stmt::Strlen { name, ptr, line } => {
                let adres = self.expr(ptr, *line)?;
                let pv = llvm!(
                    *line,
                    self.builder.build_int_to_ptr(adres, self.ptr_type, "ptr")
                );
                let args: [BasicMetadataValueEnum; 1] = [pv.into()];
                let call = llvm!(
                    *line,
                    self.builder.build_call(self.fun("strlen"), &args, "len")
                );
                let len = call.try_as_basic_value().unwrap_basic().into_int_value();
                let ptr = self.var(name, *line)?;
                llvm!(*line, self.builder.build_store(ptr, len));
                Ok(())
            }
            Stmt::PrintText { ptr, line } => {
                let adres = self.expr(ptr, *line)?;
                let pv = llvm!(
                    *line,
                    self.builder.build_int_to_ptr(adres, self.ptr_type, "ptr")
                );
                let args: [BasicMetadataValueEnum; 1] = [pv.into()];
                llvm!(*line, self.builder.build_call(self.fun("puts"), &args, ""));
                Ok(())
            }
            Stmt::PrintByte { value, line } => {
                let v = self.expr(value, *line)?;
                let v32 = llvm!(
                    *line,
                    self.builder.build_int_truncate(v, self.i32_type, "bajt")
                );
                let args: [BasicMetadataValueEnum; 1] = [v32.into()];
                llvm!(
                    *line,
                    self.builder.build_call(self.fun("putchar"), &args, "")
                );
                Ok(())
            }
            Stmt::ReadByte { name, line } => {
                let args: [BasicMetadataValueEnum; 0] = [];
                let call = llvm!(
                    *line,
                    self.builder.build_call(self.fun("getchar"), &args, "znak")
                );
                let r32 = call.try_as_basic_value().unwrap_basic().into_int_value();
                let r64 = llvm!(
                    *line,
                    self.builder
                        .build_int_s_extend(r32, self.i64_type, "znak64")
                );
                let ptr = self.var(name, *line)?;
                llvm!(*line, self.builder.build_store(ptr, r64));
                Ok(())
            }
            Stmt::PrintHex { value, line } => {
                let v = self.expr(value, *line)?;
                let fmt = self.intern("0x%llx\n");
                let args: [BasicMetadataValueEnum; 2] = [fmt.into(), v.into()];
                llvm!(
                    *line,
                    self.builder.build_call(self.fun("printf"), &args, "")
                );
                Ok(())
            }
        }
    }

    fn var(&self, name: &str, line: usize) -> Wynik<PointerValue<'ctx>> {
        self.vars
            .get(name)
            .copied()
            .ok_or_else(|| Blad::nowy(line, format!("zmienna '{name}' nie istnieje")))
    }

    fn powtorz(&mut self, count: &Expr, body: &[Stmt], line: usize) -> Wynik<()> {
        let Some(counter) = self.liczniki.pop() else {
            return Err(Blad::nowy(line, "brak licznika pętli (błąd kompilatora)"));
        };

        let ile = self.expr(count, line)?;
        llvm!(line, self.builder.build_store(counter, self.i64v(0)));

        let cond = self.nowy_blok("powtorz.cond");
        let cialo = self.nowy_blok("powtorz.body");
        let inc = self.nowy_blok("powtorz.inc");
        let end = self.nowy_blok("powtorz.end");
        llvm!(line, self.builder.build_unconditional_branch(cond));

        self.pozycja(cond);
        let i = llvm!(line, self.builder.build_load(self.i64_type, counter, "i")).into_int_value();
        let cmp = llvm!(
            line,
            self.builder
                .build_int_compare(IntPredicate::SLT, i, ile, "warunek")
        );
        llvm!(line, self.builder.build_conditional_branch(cmp, cialo, end));

        self.pozycja(cialo);
        self.petle.push(Petla {
            przerwij: end,
            dalej: inc,
        });
        for stmt in body {
            if self.zakonczony() {
                break;
            }
            self.stmt(stmt)?;
        }
        self.petle.pop();
        if !self.zakonczony() {
            llvm!(line, self.builder.build_unconditional_branch(inc));
        }

        self.pozycja(inc);
        let i = llvm!(line, self.builder.build_load(self.i64_type, counter, "i")).into_int_value();
        let nowy = llvm!(line, self.builder.build_int_add(i, self.i64v(1), "i.next"));
        llvm!(line, self.builder.build_store(counter, nowy));
        llvm!(line, self.builder.build_unconditional_branch(cond));

        self.pozycja(end);
        self.liczniki.push(counter);
        Ok(())
    }

    fn dopoki(&mut self, cond: &Expr, body: &[Stmt], line: usize) -> Wynik<()> {
        let cond_bb = self.nowy_blok("dopoki.cond");
        let cialo = self.nowy_blok("dopoki.body");
        let end = self.nowy_blok("dopoki.end");
        llvm!(line, self.builder.build_unconditional_branch(cond_bb));

        self.pozycja(cond_bb);
        let v = self.expr(cond, line)?;
        let cmp = llvm!(
            line,
            self.builder
                .build_int_compare(IntPredicate::NE, v, self.i64v(0), "warunek")
        );
        llvm!(line, self.builder.build_conditional_branch(cmp, cialo, end));

        self.pozycja(cialo);
        self.petle.push(Petla {
            przerwij: end,
            dalej: cond_bb,
        });
        for stmt in body {
            if self.zakonczony() {
                break;
            }
            self.stmt(stmt)?;
        }
        self.petle.pop();
        if !self.zakonczony() {
            llvm!(line, self.builder.build_unconditional_branch(cond_bb));
        }

        self.pozycja(end);
        Ok(())
    }

    fn jesli(
        &mut self,
        cond: &Expr,
        then_body: &[Stmt],
        else_body: &[Stmt],
        line: usize,
    ) -> Wynik<()> {
        let v = self.expr(cond, line)?;
        let then_bb = self.nowy_blok("if.then");
        let else_bb = self.nowy_blok("if.else");
        let end = self.nowy_blok("if.end");
        let cmp = llvm!(
            line,
            self.builder
                .build_int_compare(IntPredicate::NE, v, self.i64v(0), "warunek")
        );
        llvm!(
            line,
            self.builder.build_conditional_branch(cmp, then_bb, else_bb)
        );

        self.pozycja(then_bb);
        for stmt in then_body {
            if self.zakonczony() {
                break;
            }
            self.stmt(stmt)?;
        }
        if !self.zakonczony() {
            llvm!(line, self.builder.build_unconditional_branch(end));
        }

        self.pozycja(else_bb);
        for stmt in else_body {
            if self.zakonczony() {
                break;
            }
            self.stmt(stmt)?;
        }
        if !self.zakonczony() {
            llvm!(line, self.builder.build_unconditional_branch(end));
        }

        self.pozycja(end);
        Ok(())
    }

    fn wezwij_szczura(&mut self, line: usize) -> Wynik<()> {
        let r = self.call_rand(line)?;
        let n = llvm!(
            line,
            self.builder
                .build_int_signed_rem(r, self.i32_type.const_int(5, false), "szczur")
        );
        let bad = llvm!(
            line,
            self.builder
                .build_int_compare(IntPredicate::EQ, n, self.i32_type.const_zero(), "pech")
        );
        let bad_bb = self.nowy_blok("szczur.bad");
        let ok_bb = self.nowy_blok("szczur.ok");
        llvm!(
            line,
            self.builder.build_conditional_branch(bad, bad_bb, ok_bb)
        );

        self.pozycja(bad_bb);
        let r2 = self.call_rand(line)?;
        let idx = llvm!(
            line,
            self.builder
                .build_int_signed_rem(r2, self.i32_type.const_int(3, false), "ktory")
        );
        let b0 = self.nowy_blok("szczur.err0");
        let b1 = self.nowy_blok("szczur.err1");
        let b2 = self.nowy_blok("szczur.err2");
        llvm!(
            line,
            self.builder.build_switch(
                idx,
                b0,
                &[
                    (self.i32_type.const_int(0, false), b0),
                    (self.i32_type.const_int(1, false), b1),
                    (self.i32_type.const_int(2, false), b2),
                ]
            )
        );

        self.pozycja(b0);
        self.blad_runtime(line, "Szczur przegryzl skretke. Brak polaczenia.\n")?;
        self.pozycja(b1);
        self.blad_runtime(
            line,
            "Szczur wyniosl kosc RAM do gniazda. Aktualny budzet kola: -1000zl\n",
        )?;
        self.pozycja(b2);
        self.blad_runtime(line, "Szczur przebiegl po klawiaturze i wcisnal Ctrl+C.\n")?;

        self.pozycja(ok_bb);
        self.emit_puts(
            line,
            "Slychac ciche chrupanie w kablach, ale serwer jeszcze zyje.",
        )
    }

    fn alokuj(&mut self, name: &str, size: &Expr, line: usize) -> Wynik<()> {
        let rozmiar = self.expr(size, line)?;
        let ok = self.nowy_blok("alokuj.ok");
        let err = self.nowy_blok("alokuj.err");
        let cmp = llvm!(
            line,
            self.builder
                .build_int_compare(IntPredicate::SLT, rozmiar, self.i64v(0), "rozmiar")
        );
        llvm!(line, self.builder.build_conditional_branch(cmp, err, ok));

        self.pozycja(err);
        self.blad_runtime(line, "alokuj: ujemny rozmiar. Szczur zjadł znak minus.\n")?;

        self.pozycja(ok);
        let args: [BasicMetadataValueEnum; 2] = [rozmiar.into(), self.i64v(1).into()];
        let call = llvm!(
            line,
            self.builder.build_call(self.fun("calloc"), &args, "pamiec")
        );
        let pv = call
            .try_as_basic_value()
            .unwrap_basic()
            .into_pointer_value();

        let store_bb = self.nowy_blok("alokuj.store");
        let null_bb = self.nowy_blok("alokuj.null");
        let nonzero = llvm!(
            line,
            self.builder
                .build_int_compare(IntPredicate::NE, rozmiar, self.i64v(0), "niezero")
        );
        let isnull = llvm!(line, self.builder.build_is_null(pv, "null"));
        let bad = llvm!(line, self.builder.build_and(nonzero, isnull, "brak"));
        llvm!(
            line,
            self.builder
                .build_conditional_branch(bad, null_bb, store_bb)
        );

        self.pozycja(null_bb);
        self.blad_runtime(line, "alokuj: brak pamięci. Szczur wyniósł RAM.\n")?;

        self.pozycja(store_bb);
        let adres = llvm!(
            line,
            self.builder.build_ptr_to_int(pv, self.i64_type, "adres")
        );
        let ptr = self.var(name, line)?;
        llvm!(line, self.builder.build_store(ptr, adres));
        Ok(())
    }

    fn wczytaj(&mut self, name: &str, addr: &Expr, byte: bool, line: usize) -> Wynik<()> {
        let adres = self.expr(addr, line)?;
        let pv = llvm!(
            line,
            self.builder.build_int_to_ptr(adres, self.ptr_type, "ptr")
        );
        let wartosc = if byte {
            let v = llvm!(line, self.builder.build_load(self.i8_type, pv, "bajt")).into_int_value();
            self.znacznik_dostepu(line, &v);
            llvm!(
                line,
                self.builder.build_int_z_extend(v, self.i64_type, "bajt64")
            )
        } else {
            let v =
                llvm!(line, self.builder.build_load(self.i64_type, pv, "slowo")).into_int_value();
            self.znacznik_dostepu(line, &v);
            v
        };
        let ptr = self.var(name, line)?;
        llvm!(line, self.builder.build_store(ptr, wartosc));
        Ok(())
    }

    fn zapisz(&mut self, addr: &Expr, value: &Expr, byte: bool, line: usize) -> Wynik<()> {
        let adres = self.expr(addr, line)?;
        let pv = llvm!(
            line,
            self.builder.build_int_to_ptr(adres, self.ptr_type, "ptr")
        );
        let v = self.expr(value, line)?;
        if byte {
            let v8 = llvm!(
                line,
                self.builder.build_int_truncate(v, self.i8_type, "bajt")
            );
            let inst = llvm!(line, self.builder.build_store(pv, v8));
            let _ = inst.set_alignment(1);
            let _ = inst.set_volatile(true);
        } else {
            let inst = llvm!(line, self.builder.build_store(pv, v));
            let _ = inst.set_alignment(1);
            let _ = inst.set_volatile(true);
        }
        Ok(())
    }

    fn znacznik_dostepu(&self, _line: usize, v: &IntValue<'ctx>) {
        if let Some(inst) = v.as_instruction() {
            let _ = inst.set_alignment(1);
            let _ = inst.set_volatile(true);
        }
    }

    fn expr(&mut self, expr: &Expr, line: usize) -> Wynik<IntValue<'ctx>> {
        match expr {
            Expr::Int(v) => Ok(self.i64v(*v)),
            Expr::Str(s) | Expr::AddrStr(s) => {
                let ptr = self.intern(s);
                Ok(llvm!(
                    line,
                    self.builder.build_ptr_to_int(ptr, self.i64_type, "tekst")
                ))
            }
            Expr::Var(name) => {
                let ptr = self.var(name, line)?;
                Ok(llvm!(line, self.builder.build_load(self.i64_type, ptr, name)).into_int_value())
            }
            Expr::FieldGet { var, field } => {
                let f_ptr = self.pole_ptr(var, field, line)?;
                Ok(llvm!(line, self.builder.build_load(self.i64_type, f_ptr, field))
                    .into_int_value())
            }
            Expr::AddrVar(name) => {
                let ptr = self.var(name, line)?;
                Ok(llvm!(
                    line,
                    self.builder.build_ptr_to_int(ptr, self.i64_type, "adres")
                ))
            }
            Expr::AddrField { var, field } => {
                let f_ptr = self.pole_ptr(var, field, line)?;
                Ok(llvm!(
                    line,
                    self.builder
                        .build_ptr_to_int(f_ptr, self.i64_type, "pole_adres")
                ))
            }
            Expr::Deref(inner) => {
                let adres = self.expr(inner, line)?;
                let pv = llvm!(
                    line,
                    self.builder.build_int_to_ptr(adres, self.ptr_type, "ptr")
                );
                let v = llvm!(line, self.builder.build_load(self.i64_type, pv, "deref"))
                    .into_int_value();
                self.znacznik_dostepu(line, &v);
                Ok(v)
            }
            Expr::Unary(op, inner) => {
                let v = self.expr(inner, line)?;
                match op {
                    UnOp::Neg => Ok(llvm!(line, self.builder.build_int_neg(v, "neg"))),
                    UnOp::BitNot => Ok(llvm!(line, self.builder.build_not(v, "bitnot"))),
                    UnOp::Not => {
                        let cmp = llvm!(
                            line,
                            self.builder.build_int_compare(
                                IntPredicate::EQ,
                                v,
                                self.i64v(0),
                                "zero"
                            )
                        );
                        Ok(llvm!(
                            line,
                            self.builder.build_int_z_extend(cmp, self.i64_type, "not")
                        ))
                    }
                }
            }
            Expr::Binary(op, a, b) => {
                let a = self.expr(a, line)?;
                let b = self.expr(b, line)?;
                self.binop(*op, a, b, line)
            }
        }
    }

    fn binop(
        &mut self,
        op: BinOp,
        a: IntValue<'ctx>,
        b: IntValue<'ctx>,
        line: usize,
    ) -> Wynik<IntValue<'ctx>> {
        Ok(match op {
            BinOp::Add => llvm!(line, self.builder.build_int_add(a, b, "add")),
            BinOp::Sub => llvm!(line, self.builder.build_int_sub(a, b, "sub")),
            BinOp::Mul => llvm!(line, self.builder.build_int_mul(a, b, "mul")),
            BinOp::Div => self.dzielenie(a, b, false, line)?,
            BinOp::Rem => self.dzielenie(a, b, true, line)?,
            BinOp::Eq => self.porownanie(IntPredicate::EQ, a, b, line)?,
            BinOp::Ne => self.porownanie(IntPredicate::NE, a, b, line)?,
            BinOp::Lt => self.porownanie(IntPredicate::SLT, a, b, line)?,
            BinOp::Le => self.porownanie(IntPredicate::SLE, a, b, line)?,
            BinOp::Gt => self.porownanie(IntPredicate::SGT, a, b, line)?,
            BinOp::Ge => self.porownanie(IntPredicate::SGE, a, b, line)?,
            BinOp::BitAnd => llvm!(line, self.builder.build_and(a, b, "and")),
            BinOp::BitOr => llvm!(line, self.builder.build_or(a, b, "or")),
            BinOp::BitXor => llvm!(line, self.builder.build_xor(a, b, "xor")),
            BinOp::Shl => {
                let shift = llvm!(line, self.builder.build_and(b, self.i64v(63), "shift"));
                llvm!(line, self.builder.build_left_shift(a, shift, "shl"))
            }
            BinOp::Shr => {
                let shift = llvm!(line, self.builder.build_and(b, self.i64v(63), "shift"));
                llvm!(line, self.builder.build_right_shift(a, shift, true, "shr"))
            }
        })
    }

    fn porownanie(
        &mut self,
        pred: IntPredicate,
        a: IntValue<'ctx>,
        b: IntValue<'ctx>,
        line: usize,
    ) -> Wynik<IntValue<'ctx>> {
        let cmp = llvm!(line, self.builder.build_int_compare(pred, a, b, "cmp"));
        Ok(llvm!(
            line,
            self.builder.build_int_z_extend(cmp, self.i64_type, "bool")
        ))
    }

    fn dzielenie(
        &mut self,
        a: IntValue<'ctx>,
        b: IntValue<'ctx>,
        reszta: bool,
        line: usize,
    ) -> Wynik<IntValue<'ctx>> {
        let ok = self.nowy_blok("div.ok");
        let err = self.nowy_blok("div.err");
        let zero = self.i64v(0);
        let is_zero = llvm!(
            line,
            self.builder
                .build_int_compare(IntPredicate::EQ, b, zero, "zero")
        );
        let is_min = llvm!(
            line,
            self.builder
                .build_int_compare(IntPredicate::EQ, a, self.i64v(i64::MIN), "min")
        );
        let is_neg1 = llvm!(
            line,
            self.builder
                .build_int_compare(IntPredicate::EQ, b, self.i64v(-1), "neg1")
        );
        let overflow = llvm!(line, self.builder.build_and(is_min, is_neg1, "overflow"));
        let bad = llvm!(line, self.builder.build_or(is_zero, overflow, "bad"));
        llvm!(line, self.builder.build_conditional_branch(bad, err, ok));

        self.pozycja(err);
        let msg = if reszta {
            "modulo przez zero albo INT_MIN % -1. Szczur zjadł resztę.\n"
        } else {
            "dzielenie przez zero albo INT_MIN / -1. Szczur zjadł mianownik.\n"
        };
        self.blad_runtime(line, msg)?;

        self.pozycja(ok);
        if reszta {
            Ok(llvm!(line, self.builder.build_int_signed_rem(a, b, "rem")))
        } else {
            Ok(llvm!(line, self.builder.build_int_signed_div(a, b, "div")))
        }
    }

    fn call_rand(&mut self, line: usize) -> Wynik<IntValue<'ctx>> {
        let args: [BasicMetadataValueEnum; 0] = [];
        let call = llvm!(
            line,
            self.builder.build_call(self.fun("rand"), &args, "rand")
        );
        Ok(call.try_as_basic_value().unwrap_basic().into_int_value())
    }

    fn blad_runtime(&mut self, line: usize, msg: &str) -> Wynik<()> {
        let ptr = self.intern(msg);
        let len = self.i64_type.const_int(msg.len() as u64, false);
        let args: [BasicMetadataValueEnum; 3] = [
            self.i32_type.const_int(2, false).into(),
            ptr.into(),
            len.into(),
        ];
        llvm!(line, self.builder.build_call(self.fun("write"), &args, ""));
        let code = self.i32_type.const_int(1, false);
        let args: [BasicMetadataValueEnum; 1] = [code.into()];
        llvm!(line, self.builder.build_call(self.fun("exit"), &args, ""));
        llvm!(line, self.builder.build_unreachable());
        Ok(())
    }

    fn emit_puts(&mut self, line: usize, tekst: &str) -> Wynik<()> {
        let ptr = self.intern(tekst);
        let args: [BasicMetadataValueEnum; 1] = [ptr.into()];
        llvm!(line, self.builder.build_call(self.fun("puts"), &args, ""));
        Ok(())
    }

    fn emit_printf_str(&mut self, line: usize, tekst: &str) -> Wynik<()> {
        let fmt = self.intern("%s");
        let ptr = self.intern(tekst);
        let args: [BasicMetadataValueEnum; 2] = [fmt.into(), ptr.into()];
        llvm!(line, self.builder.build_call(self.fun("printf"), &args, ""));
        Ok(())
    }

    fn format_wypisz(&mut self, tekst: &str, line: usize) -> Wynik<(String, Vec<IntValue<'ctx>>)> {
        let znaki: Vec<char> = tekst.chars().collect();
        let mut fmt = String::new();
        let mut args = Vec::new();
        let mut i = 0;

        while i < znaki.len() {
            if znaki[i] == '\\' && znaki.get(i + 1) == Some(&'$') {
                fmt.push('$');
                i += 2;
                continue;
            }

            if znaki[i] == '$' {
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

                if znaki.get(i) == Some(&'.') {
                    i += 1;
                    let f_start = i;
                    while i < znaki.len() && (znaki[i].is_alphanumeric() || znaki[i] == '_') {
                        i += 1;
                    }
                    let pole: String = znaki[f_start..i].iter().collect();
                    let f_ptr = self.pole_ptr(&nazwa, &pole, line)?;
                    let v = llvm!(line, self.builder.build_load(self.i64_type, f_ptr, &pole))
                        .into_int_value();
                    args.push(v);
                } else {
                    let ptr = self.var(&nazwa, line)?;
                    let v = llvm!(line, self.builder.build_load(self.i64_type, ptr, &nazwa))
                        .into_int_value();
                    args.push(v);
                }

                fmt.push_str("%lld");
                continue;
            }

            if znaki[i] == '%' {
                fmt.push_str("%%");
            } else {
                fmt.push(znaki[i]);
            }
            i += 1;
        }

        fmt.push('\n');
        Ok((fmt, args))
    }
}

fn policz_powtorzenia(stmts: &[Stmt]) -> usize {
    stmts
        .iter()
        .map(|stmt| match stmt {
            Stmt::Repeat { body, .. } => 1 + policz_powtorzenia(body),
            Stmt::While { body, .. } => policz_powtorzenia(body),
            Stmt::If {
                then_body,
                else_body,
                ..
            } => policz_powtorzenia(then_body) + policz_powtorzenia(else_body),
            Stmt::Nomad { inner, .. } => policz_powtorzenia(std::slice::from_ref(inner.as_ref())),
            _ => 0,
        })
        .sum()
}