//! Rust → Rost: translates code fragments in compiler messages and suggestions.

use crate::lexer::{self, Art, LitArt};
use crate::woerterbuch::{self, ist_rust_schluesselwort};

/// Translates a piece of Rust code into Rost spelling. Unknown names stay unchanged.
pub fn nach_rost(rust: &str) -> String {
    umwandeln(rust, false)
}

/// Like [`nach_rost`], for code the compiler shows or suggests in a message:
/// also maps `_name` suggestions (`_unused` → `_unbenutzt`) and rustc's
/// English placeholder strings (`"REASON"` → `"GRUND"`).
pub fn nach_rost_meldung(rust: &str) -> String {
    umwandeln(rust, true)
}

fn umwandeln(rust: &str, meldung: bool) -> String {
    let wb = woerterbuch::woerterbuch();
    // strip our runtime's paths and wrappers before tokenizing
    let rust = rust
        .replace("::rost_laufzeit::Deutsch(&(", "(")
        .replace("::rost_laufzeit::", "")
        .replace("rost_laufzeit::", "");
    let tokens = lexer::zerlege(&rust);
    let mut aus = String::with_capacity(rust.len());
    for (i, t) in tokens.iter().enumerate() {
        let text = t.text(&rust);
        match t.art {
            Art::Bezeichner => {
                let vorher_klammer = i > 0 && tokens[i - 1].ist('{');
                let ersatz = match text {
                    "integer" if vorher_klammer => Some("Ganzzahl"),
                    "float" if vorher_klammer => Some("Kommazahl"),
                    "closure" if vorher_klammer => Some("Funktionsabschluss"),
                    "unknown" if vorher_klammer => Some("unbekannt"),
                    // rustc's placeholder name in "consider using a `let` binding" suggestions
                    "binding" if meldung => Some("bindung"),
                    _ => None,
                };
                match ersatz.or_else(|| wb.nach_deutsch(text)) {
                    Some(de) => aus.push_str(de),
                    None => match text.strip_prefix('_').and_then(|r| wb.nach_deutsch(r)) {
                        Some(de) if meldung => {
                            aus.push('_');
                            aus.push_str(de);
                        }
                        _ => aus.push_str(text),
                    },
                }
            }
            Art::RohBezeichner => {
                let name = &text[2..];
                match wb.nach_deutsch(name) {
                    Some(de) => aus.push_str(de),
                    None if ist_rust_schluesselwort(name) => aus.push_str(name),
                    None => aus.push_str(name),
                }
            }
            Art::Lebensdauer => {
                let name = &text[1..];
                match wb.nach_deutsch(name) {
                    Some(de) => {
                        aus.push('\'');
                        aus.push_str(de);
                    }
                    None => aus.push_str(text),
                }
            }
            Art::Literal { art: LitArt::Ganz | LitArt::Komma, suffix } if suffix - t.start < text.len() => {
                let s = suffix - t.start;
                let suf = &text[s..];
                aus.push_str(&text[..s]);
                aus.push_str(wb.nach_deutsch(suf).unwrap_or(suf));
            }
            Art::Literal { art: LitArt::Text, .. } if meldung && PLATZHALTER.contains(&text) => {
                aus.push_str(if text == "\"REASON\"" { "\"GRUND\"" } else { text });
            }
            _ => aus.push_str(text),
        }
    }
    aus
}

/// English placeholder strings that rustc puts into suggestions.
const PLATZHALTER: &[&str] = &["\"REASON\""];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typen() {
        assert_eq!(nach_rost("Option<i32>"), "Vielleicht<g32>");
        assert_eq!(nach_rost("&'static str"), "&'statisch text");
        assert_eq!(nach_rost("std::string::String"), "standard::zeichenkette::Zeichenkette");
        assert_eq!(nach_rost("{integer}"), "{Ganzzahl}");
        assert_eq!(nach_rost("fn __rost_haupt()"), "funktion haupt()");
        assert_eq!(nach_rost("5i32"), "5g32");
    }

    #[test]
    fn rundreise() {
        // Rust → Rost → Rust is the identity for code that only uses dictionary names
        let beispiele = [
            "fn f(x: &mut Vec<String>) -> Option<usize> { let mut n = x.len(); for s in x.iter() { n += s.len(); } Some(n) }",
            "impl<T: Clone + Debug> Display for Point<T> where T: PartialEq { fn fmt(&self, f: &mut Formatter) -> Result { Ok(()) } }",
            "pub struct S { kind: u8 } enum E { A(i64), B { x: f64 } } match e { Some(x) if x > 1 => true, _ => false }",
        ];
        for rust in beispiele {
            let rost = nach_rost(rust);
            let zurueck = crate::uebersetzer::uebersetze(&crate::uebersetzer::Eingabe {
                pfad: "x.rost",
                quelle: &rost,
                wurzel: false,
            });
            assert!(zurueck.fehler.is_empty(), "{rost}: {:?}", zurueck.fehler);
            assert_eq!(zurueck.rust.lines().next().unwrap(), rust, "über {rost}");
        }
    }
}
