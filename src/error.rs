use std::fmt;

/// Błąd kompilacji języka Gałąź.
#[derive(Debug, Clone)]
pub struct Blad {
    pub linia: Option<usize>,
    pub wiadomosc: String,
}

impl Blad {
    pub fn nowy(linia: usize, wiadomosc: impl Into<String>) -> Self {
        Self {
            linia: Some(linia),
            wiadomosc: wiadomosc.into(),
        }
    }

    pub fn bez_linii(wiadomosc: impl Into<String>) -> Self {
        Self {
            linia: None,
            wiadomosc: wiadomosc.into(),
        }
    }
}

impl fmt::Display for Blad {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.linia {
            Some(linia) => write!(f, "linia {linia}: {}", self.wiadomosc),
            None => write!(f, "{}", self.wiadomosc),
        }
    }
}

impl std::error::Error for Blad {}

pub type Wynik<T> = Result<T, Blad>;
