//! Deutsche Absturzmeldungen.

use std::any::Any;
use std::fmt;
use std::panic;
use std::sync::Once;

use crate::{verdeutschen, Deutsch};

static EINMAL: Once = Once::new();

/// Ersetzt die englische Absturzmeldung der Standardbibliothek.
pub fn installiere() {
    EINMAL.call_once(|| {
        panic::set_hook(Box::new(|info| {
            let nachricht = nutzlast(info.payload());
            let nachricht = uebersetze(&nachricht);
            let faden = std::thread::current();
            let name = match faden.name() {
                Some("main") => "haupt".to_string(),
                Some(n) => n.to_string(),
                None => "unbenannt".to_string(),
            };
            let ort = info
                .location()
                .map(|o| format!(" bei {}:{}", rost_pfad(o.file()), o.line()))
                .unwrap_or_default();
            eprintln!("\nAbsturz in Faden '{name}'{ort}:\n{nachricht}");
        }));
    });
}

fn nutzlast(p: &(dyn Any + Send)) -> String {
    if let Some(s) = p.downcast_ref::<&str>() {
        s.to_string()
    } else if let Some(s) = p.downcast_ref::<String>() {
        s.clone()
    } else {
        "Absturz ohne lesbare Nachricht".to_string()
    }
}

/// `quelle/haupt.rs` → `quelle/haupt.rost`
fn rost_pfad(datei: &str) -> String {
    match datei.strip_suffix(".rs") {
        Some(stamm) if stamm.starts_with("quelle/") || stamm.contains("/quelle/") => format!("{stamm}.rost"),
        _ => datei.to_string(),
    }
}

/// Matches `text` against a pattern with `{}` holes; returns the captured parts.
fn passt<'a>(muster: &str, text: &'a str) -> Option<Vec<&'a str>> {
    let teile: Vec<&str> = muster.split("{}").collect();
    let mut rest = text.strip_prefix(teile[0])?;
    let mut fang = Vec::new();
    for (n, teil) in teile.iter().enumerate().skip(1) {
        let letzter = n == teile.len() - 1;
        if letzter && teil.is_empty() {
            fang.push(rest);
            rest = "";
            continue;
        }
        let pos = if letzter { rest.rfind(teil)? } else { rest.find(teil)? };
        fang.push(&rest[..pos]);
        rest = &rest[pos + teil.len()..];
    }
    if !rest.is_empty() {
        return None;
    }
    Some(fang)
}

/// (englisches Muster, deutsches Muster, welche Teile Debug-Ausgaben sind)
const MUSTER: &[(&str, &str)] = &[
    ("called `Option::unwrap()` on a `None` value", "`Vielleicht::auspacken()` wurde auf einem `Nichts`-Wert aufgerufen"),
    ("called `Result::unwrap()` on an `Err` value: {}", "`Ergebnis::auspacken()` wurde auf einem `Fehler`-Wert aufgerufen: {}"),
    ("called `Result::unwrap_err()` on an `Ok` value: {}", "`Ergebnis::fehler_auspacken()` wurde auf einem `Gut`-Wert aufgerufen: {}"),
    ("index out of bounds: the len is {} but the index is {}", "Index außerhalb der Grenzen: die Länge ist {}, aber der Index ist {}"),
    ("attempt to add with overflow", "Überlauf bei der Addition"),
    ("attempt to subtract with overflow", "Überlauf bei der Subtraktion"),
    ("attempt to multiply with overflow", "Überlauf bei der Multiplikation"),
    ("attempt to divide with overflow", "Überlauf bei der Division"),
    ("attempt to calculate the remainder with overflow", "Überlauf bei der Restberechnung"),
    ("attempt to negate with overflow", "Überlauf bei der Negation"),
    ("attempt to shift left with overflow", "Überlauf bei der Linksverschiebung"),
    ("attempt to shift right with overflow", "Überlauf bei der Rechtsverschiebung"),
    ("attempt to divide by zero", "Division durch null"),
    ("attempt to calculate the remainder with a divisor of zero", "Restberechnung mit dem Teiler null"),
    ("explicit panic", "Absturz ausgelöst"),
    ("capacity overflow", "Kapazitätsüberlauf"),
    ("range end index {} out of range for slice of length {}", "Bereichsende {} liegt außerhalb eines Ausschnitts der Länge {}"),
    ("range start index {} out of range for slice of length {}", "Bereichsanfang {} liegt außerhalb eines Ausschnitts der Länge {}"),
    ("slice index starts at {} but ends at {}", "Ausschnitt beginnt bei {}, endet aber bei {}"),
    ("byte index {} is out of bounds of `{}`", "Byte-Index {} liegt außerhalb von `{}`"),
    ("byte index {} is not a char boundary; it is inside {} (bytes {}) of `{}`", "Byte-Index {} ist keine Zeichengrenze; er liegt innerhalb von {} (Bytes {}) in `{}`"),
    ("removal index (is {}) should be < len (is {})", "Entfernungsindex ({}) muss kleiner als die Länge ({}) sein"),
    ("insertion index (is {}) should be <= len (is {})", "Einfügeindex ({}) darf höchstens die Länge ({}) sein"),
    ("swap_remove index (is {}) should be < len (is {})", "Index ({}) muss kleiner als die Länge ({}) sein"),
    ("already borrowed: BorrowMutError", "bereits ausgeliehen"),
    ("already mutably borrowed: BorrowError", "bereits veränderlich ausgeliehen"),
    ("RefCell already borrowed", "`RefZelle` ist bereits ausgeliehen"),
    ("RefCell already mutably borrowed", "`RefZelle` ist bereits veränderlich ausgeliehen"),
    ("called `Option::expect()` on a `None` value", "`Vielleicht::erwarten()` wurde auf einem `Nichts`-Wert aufgerufen"),
];

/// Übersetzt bekannte Absturztexte der Standardbibliothek. Debug-Ausgaben in
/// den Lücken werden verdeutscht.
pub fn uebersetze(text: &str) -> String {
    for (en, de) in MUSTER {
        if let Some(fang) = passt(en, text) {
            let mut aus = String::new();
            let teile: Vec<&str> = de.split("{}").collect();
            for (n, teil) in teile.iter().enumerate() {
                aus.push_str(teil);
                if let Some(f) = fang.get(n) {
                    aus.push_str(&verdeutschen::debug(f));
                }
            }
            return aus;
        }
    }
    text.to_string()
}

#[track_caller]
pub fn behauptung_fehlgeschlagen(text: &str, nachricht: Option<fmt::Arguments<'_>>) -> ! {
    match nachricht {
        Some(n) => panic!("{n}"),
        None => panic!("Behauptung fehlgeschlagen: {text}"),
    }
}

#[track_caller]
pub fn vergleich_fehlgeschlagen<L: fmt::Debug + ?Sized, R: fmt::Debug + ?Sized>(
    op: &str,
    links: &L,
    rechts: &R,
    nachricht: Option<fmt::Arguments<'_>>,
) -> ! {
    let kopf = match nachricht {
        Some(n) => format!("Behauptung `links {op} rechts` fehlgeschlagen: {n}"),
        None => format!("Behauptung `links {op} rechts` fehlgeschlagen"),
    };
    panic!("{kopf}\n  links: {:?}\n rechts: {:?}", Deutsch(links), Deutsch(rechts))
}

#[track_caller]
pub fn zu_erledigen(nachricht: Option<fmt::Arguments<'_>>) -> ! {
    match nachricht {
        Some(n) => panic!("noch nicht erledigt: {n}"),
        None => panic!("noch nicht erledigt"),
    }
}

#[track_caller]
pub fn nicht_umgesetzt(nachricht: Option<fmt::Arguments<'_>>) -> ! {
    match nachricht {
        Some(n) => panic!("nicht umgesetzt: {n}"),
        None => panic!("nicht umgesetzt"),
    }
}

#[track_caller]
pub fn unerreichbar(nachricht: Option<fmt::Arguments<'_>>) -> ! {
    match nachricht {
        Some(n) => panic!("interner Fehler: unerreichbarer Code wurde erreicht: {n}"),
        None => panic!("interner Fehler: unerreichbarer Code wurde erreicht"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn muster() {
        assert_eq!(
            uebersetze("index out of bounds: the len is 3 but the index is 7"),
            "Index außerhalb der Grenzen: die Länge ist 3, aber der Index ist 7"
        );
        assert_eq!(
            uebersetze("called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }"),
            "`Ergebnis::auspacken()` wurde auf einem `Fehler`-Wert aufgerufen: ZahlZerlegeFehler { art: UngültigeZiffer }"
        );
        assert_eq!(uebersetze("eigener Text"), "eigener Text");
    }

    #[test]
    fn pfade() {
        assert_eq!(rost_pfad("quelle/haupt.rs"), "quelle/haupt.rost");
        assert_eq!(rost_pfad("/rustc/x/library/core/src/lib.rs"), "/rustc/x/library/core/src/lib.rs");
    }
}
