use core::any::type_name;
use core::fmt;

use crate::verdeutschen;

/// Hülle um einen Wert, die ihn auf Deutsch formatiert.
///
/// `Display`: `wahr`/`falsch` statt `true`/`false`, `unendlich`/`KeineZahl` bei
/// Kommazahlen und deutsche Texte für bekannte Fehler der Standardbibliothek.
/// `Debug`: Bezeichner werden über das Wörterbuch zurückübersetzt
/// (`Some(true)` → `Etwas(wahr)`).
pub struct Deutsch<'a, T: ?Sized>(pub &'a T);

/// Typname ohne führende Referenzen (`&&bool` → `bool`).
fn kern_typname<T: ?Sized>() -> &'static str {
    let mut n = type_name::<T>();
    loop {
        if let Some(r) = n.strip_prefix('&') {
            n = r.strip_prefix("mut ").unwrap_or(r);
        } else {
            return n;
        }
    }
}

fn ist_zahl(typ: &str) -> bool {
    matches!(
        typ,
        "i8" | "i16" | "i32" | "i64" | "i128" | "isize" | "u8" | "u16" | "u32" | "u64" | "u128" | "usize" | "f32" | "f64"
    )
}

impl<T: fmt::Display + ?Sized> fmt::Display for Deutsch<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let typ = kern_typname::<T>();
        match typ {
            "bool" => {
                let s = self.0.to_string();
                f.pad(if s == "true" { "wahr" } else { "falsch" })
            }
            "f32" | "f64" => {
                let s = self.0.to_string();
                match s.as_str() {
                    "inf" => f.pad("unendlich"),
                    "-inf" => f.pad("-unendlich"),
                    "NaN" => f.pad("KeineZahl"),
                    _ => fmt::Display::fmt(self.0, f),
                }
            }
            _ if typ.contains("Error") => {
                let s = self.0.to_string();
                match verdeutschen::fehlertext(&s) {
                    Some(d) => f.pad(&d),
                    None => fmt::Display::fmt(self.0, f),
                }
            }
            _ => fmt::Display::fmt(self.0, f),
        }
    }
}

impl<T: fmt::Debug + ?Sized> fmt::Debug for Deutsch<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let roh = match (f.alternate(), f.precision()) {
            (false, None) => format!("{:?}", self.0),
            (true, None) => format!("{:#?}", self.0),
            (false, Some(p)) => format!("{:.*?}", p, self.0),
            (true, Some(p)) => format!("{:#.*?}", p, self.0),
        };
        let s = verdeutschen::debug(&roh);
        let Some(breite) = f.width() else { return f.write_str(&s) };
        let n = s.chars().count();
        if n >= breite {
            return f.write_str(&s);
        }
        let fehlt = breite - n;
        let standard_rechts = ist_zahl(kern_typname::<T>());
        let (links, rechts) = match f.align() {
            Some(fmt::Alignment::Left) => (0, fehlt),
            Some(fmt::Alignment::Right) => (fehlt, 0),
            Some(fmt::Alignment::Center) => (fehlt / 2, fehlt - fehlt / 2),
            None if standard_rechts => (fehlt, 0),
            None => (0, fehlt),
        };
        let fuell = f.fill();
        for _ in 0..links {
            fmt::Write::write_char(f, fuell)?;
        }
        f.write_str(&s)?;
        for _ in 0..rechts {
            fmt::Write::write_char(f, fuell)?;
        }
        Ok(())
    }
}

macro_rules! weiterreichen {
    ($($merkmal:ident),*) => {$(
        impl<T: fmt::$merkmal + ?Sized> fmt::$merkmal for Deutsch<'_, T> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                fmt::$merkmal::fmt(self.0, f)
            }
        }
    )*};
}

weiterreichen!(LowerHex, UpperHex, Octal, Binary, LowerExp, UpperExp, Pointer);
