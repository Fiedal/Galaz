//! Drzewo składniowe języka Gałąź.
//!
//! Wszystkie wartości w języku są 64-bitowymi słowami. Tekst to tylko
//! umowna interpretacja: adres bajtów zakończonych zerem.

#[derive(Debug, Clone)]
pub struct Program {
    pub stmts: Vec<Stmt>,
}

#[derive(Debug, Clone)]
pub enum Expr {
    /// Liczba całkowita (dziesiętna, szesnastkowa albo binarna).
    Int(i64),
    /// Literał tekstowy. Wartością jest adres tekstu w pamięci.
    Str(String),
    /// `$nazwa` — wartość zmiennej.
    Var(String),
    /// `&nazwa` — adres komórki zmiennej.
    AddrVar(String),
    /// `&"tekst"` — adres literału tekstowego.
    AddrStr(String),
    /// `*wyrażenie` — wczytanie 64-bitowego słowa spod adresu.
    Deref(Box<Expr>),
    Unary(UnOp, Box<Expr>),
    Binary(BinOp, Box<Expr>, Box<Expr>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnOp {
    Neg,
    Not,
    BitNot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
}

#[derive(Debug, Clone)]
pub enum Stmt {
    Set {
        name: String,
        value: Expr,
        line: usize,
    },
    Add {
        name: String,
        value: Expr,
        line: usize,
    },
    Print {
        text: String,
        line: usize,
    },
    Random {
        name: String,
        lo: Expr,
        hi: Expr,
        line: usize,
    },
    Choose {
        name: String,
        options: Vec<String>,
        line: usize,
    },
    Repeat {
        count: Expr,
        body: Vec<Stmt>,
        line: usize,
    },
    While {
        cond: Expr,
        body: Vec<Stmt>,
        line: usize,
    },
    If {
        cond: Expr,
        then_body: Vec<Stmt>,
        else_body: Vec<Stmt>,
        line: usize,
    },
    Break {
        line: usize,
    },
    Continue {
        line: usize,
    },
    Exit {
        code: Expr,
        line: usize,
    },
    Nomad {
        inner: Box<Stmt>,
        line: usize,
    },
    Help {
        arg: Option<String>,
        line: usize,
    },
    Rat {
        text: String,
        line: usize,
    },
    SummonRat {
        line: usize,
    },
    Alloc {
        name: String,
        size: Expr,
        line: usize,
    },
    Free {
        ptr: Expr,
        line: usize,
    },
    Load {
        name: String,
        addr: Expr,
        byte: bool,
        line: usize,
    },
    Store {
        addr: Expr,
        value: Expr,
        byte: bool,
        line: usize,
    },
    Strlen {
        name: String,
        ptr: Expr,
        line: usize,
    },
    PrintText {
        ptr: Expr,
        line: usize,
    },
    PrintByte {
        value: Expr,
        line: usize,
    },
    ReadByte {
        name: String,
        line: usize,
    },
    PrintHex {
        value: Expr,
        line: usize,
    },
}
//! Drzewo składniowe języka Gałąź.
//!
//! Wszystkie wartości w języku są 64-bitowymi słowami. Tekst to tylko
//! umowna interpretacja: adres bajtów zakończonych zerem.

#[derive(Debug, Clone)]
pub struct Program {
    pub stmts: Vec<Stmt>,
}

#[derive(Debug, Clone)]
pub struct StructFieldDef {
    pub name: String,
    pub default: Expr,
}

#[derive(Debug, Clone)]
pub struct StructDef {
    pub name: String,
    pub fields: Vec<StructFieldDef>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub enum Expr {
    /// Liczba całkowita (dziesiętna, szesnastkowa albo binarna).
    Int(i64),
    /// Literał tekstowy. Wartością jest adres tekstu w pamięci.
    Str(String),
    /// `$nazwa` — wartość zmiennej.
    Var(String),
    /// `$nazwa.pole` — wartość pola struktury.
    FieldGet {
        var: String,
        field: String,
    },
    /// `&nazwa` — adres komórki zmiennej.
    AddrVar(String),
    /// `&nazwa.pole` — adres pola w instancji struktury.
    AddrField {
        var: String,
        field: String,
    },
    /// `&"tekst"` — adres literału tekstowego.
    AddrStr(String),
    /// `*wyrażenie` — wczytanie 64-bitowego słowa spod adresu.
    Deref(Box<Expr>),
    Unary(UnOp, Box<Expr>),
    Binary(BinOp, Box<Expr>, Box<Expr>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnOp {
    Neg,
    Not,
    BitNot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
}

#[derive(Debug, Clone)]
pub enum Stmt {
    StructDef(StructDef),
    NewStruct {
        var_name: String,
        struct_name: String,
        line: usize,
    },
    SetField {
        var_name: String,
        field_name: String,
        value: Expr,
        line: usize,
    },
    AddField {
        var_name: String,
        field_name: String,
        value: Expr,
        line: usize,
    },
    SizeOfStruct {
        var_name: String,
        struct_name: String,
        line: usize,
    },
    Set {
        name: String,
        value: Expr,
        line: usize,
    },
    Add {
        name: String,
        value: Expr,
        line: usize,
    },
    Print {
        text: String,
        line: usize,
    },
    Random {
        name: String,
        lo: Expr,
        hi: Expr,
        line: usize,
    },
    Choose {
        name: String,
        options: Vec<String>,
        line: usize,
    },
    Repeat {
        count: Expr,
        body: Vec<Stmt>,
        line: usize,
    },
    While {
        cond: Expr,
        body: Vec<Stmt>,
        line: usize,
    },
    If {
        cond: Expr,
        then_body: Vec<Stmt>,
        else_body: Vec<Stmt>,
        line: usize,
    },
    Break {
        line: usize,
    },
    Continue {
        line: usize,
    },
    Exit {
        code: Expr,
        line: usize,
    },
    Nomad {
        inner: Box<Stmt>,
        line: usize,
    },
    Help {
        arg: Option<String>,
        line: usize,
    },
    Rat {
        text: String,
        line: usize,
    },
    SummonRat {
        line: usize,
    },
    Alloc {
        name: String,
        size: Expr,
        line: usize,
    },
    Free {
        ptr: Expr,
        line: usize,
    },
    Load {
        name: String,
        addr: Expr,
        byte: bool,
        line: usize,
    },
    Store {
        addr: Expr,
        value: Expr,
        byte: bool,
        line: usize,
    },
    Strlen {
        name: String,
        ptr: Expr,
        line: usize,
    },
    PrintText {
        ptr: Expr,
        line: usize,
    },
    PrintByte {
        value: Expr,
        line: usize,
    },
    ReadByte {
        name: String,
        line: usize,
    },
    PrintHex {
        value: Expr,
        line: usize,
    },
}