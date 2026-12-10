//! Übersetzt Ausgaben der Standardbibliothek ins Deutsche.

use crate::wortschatz;

/// Übersetzt die Bezeichner in einer `Debug`-Ausgabe. Zeichenketten- und
/// Zeichenliterale (`"…"`, `'…'`) bleiben unverändert.
pub fn debug(eingabe: &str) -> String {
    let eingabe = &ea_fehler(eingabe);
    let z: Vec<char> = eingabe.chars().collect();
    let mut aus = String::with_capacity(eingabe.len() + 8);
    let mut i = 0;
    while i < z.len() {
        let c = z[i];
        if c == '"' {
            aus.push(c);
            i += 1;
            while i < z.len() {
                aus.push(z[i]);
                if z[i] == '\\' && i + 1 < z.len() {
                    aus.push(z[i + 1]);
                    i += 2;
                    continue;
                }
                if z[i] == '"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            continue;
        }
        if c == '\'' {
            // character literal: 'x', '\n', '\u{1f600}', '\''
            let ende = if i + 1 < z.len() && z[i + 1] == '\\' {
                (i + 2..z.len()).find(|&j| z[j] == '\'' && j > i + 2)
            } else if i + 2 < z.len() && z[i + 2] == '\'' {
                Some(i + 2)
            } else {
                None
            };
            match ende {
                Some(e) => {
                    aus.extend(&z[i..=e]);
                    i = e + 1;
                }
                None => {
                    aus.push(c);
                    i += 1;
                }
            }
            continue;
        }
        if c == '_' || c.is_alphabetic() {
            let start = i;
            while i < z.len() && (z[i] == '_' || z[i].is_alphanumeric()) {
                i += 1;
            }
            let wort: String = z[start..i].iter().collect();
            match wortschatz::deutsch(&wort) {
                Some(de) => aus.push_str(de),
                None => aus.push_str(&wort),
            }
            continue;
        }
        if c.is_ascii_digit() {
            while i < z.len() && (z[i].is_alphanumeric() || z[i] == '_' || (z[i] == '.' && i + 1 < z.len() && z[i + 1].is_ascii_digit())) {
                aus.push(z[i]);
                i += 1;
            }
            continue;
        }
        aus.push(c);
        i += 1;
    }
    match aus.as_str() {
        "inf" => "unendlich".into(),
        "-inf" => "-unendlich".into(),
        "NaN" => "KeineZahl".into(),
        _ => aus,
    }
}

/// Deutscher Text für die `Display`-Ausgabe bekannter Fehler der Standardbibliothek.
pub fn fehlertext(englisch: &str) -> Option<String> {
    let t = match englisch {
        "invalid digit found in string" => "ungültige Ziffer in der Zeichenkette",
        "cannot parse integer from empty string" => "aus einer leeren Zeichenkette lässt sich keine Zahl lesen",
        "number too large to fit in target type" => "Zahl zu groß für den Zieltyp",
        "number too small to fit in target type" => "Zahl zu klein für den Zieltyp",
        "number would be zero for non-zero type" => "Zahl wäre null für einen Typ ohne Null",
        "invalid float literal" => "ungültige Kommazahl",
        "cannot parse float from empty string" => "aus einer leeren Zeichenkette lässt sich keine Kommazahl lesen",
        "provided string was not `true` or `false`" => "Zeichenkette war weder `wahr` noch `falsch`",
        "too many characters in string" => "zu viele Zeichen in der Zeichenkette",
        "cannot parse char from empty string" => "aus einer leeren Zeichenkette lässt sich kein Zeichen lesen",
        "stream did not contain valid UTF-8" => "Datenstrom enthielt kein gültiges UTF-8",
        "failed to fill whole buffer" => "Puffer konnte nicht vollständig gefüllt werden",
        "unexpected end of file" => "unerwartetes Dateiende",
        "entity not found" => "nicht gefunden",
        "permission denied" => "Zugriff verweigert",
        "an error occurred when formatting an argument" => "beim Formatieren eines Arguments trat ein Fehler auf",
        _ => return betriebssystemfehler(englisch),
    };
    Some(t.to_string())
}

/// Rewrites the `Debug` forms of `io::Error` before identifiers are translated:
/// `Os { code: 2, kind: NotFound, message: "No such file or directory" }` →
/// `BsFehler { nummer: 2, kind: NotFound, nachricht: "Datei oder Verzeichnis nicht gefunden" }`
/// (`kind` and `NotFound` are translated afterwards like any other name).
fn ea_fehler(eingabe: &str) -> String {
    let mut aus = eingabe.to_string();
    for (vorher, nachher) in [("Os { code: ", "BsFehler { nummer: "), ("Custom { kind: ", "Eigen { kind: ")] {
        aus = aus.replace(vorher, nachher);
    }
    // inside `Eigen { … }`, the wrapped error
    if let Some(p) = aus.find("Eigen { kind: ") {
        if let Some(q) = aus[p..].find(", error: ") {
            aus.replace_range(p + q..p + q + ", error: ".len(), ", fehler: ");
        }
    }
    // `message: "…"` of `Os` and `SimpleMessage` errors
    let mut ergebnis = String::with_capacity(aus.len());
    let mut rest = aus.as_str();
    while let Some(p) = rest.find(", message: \"") {
        ergebnis.push_str(&rest[..p]);
        let text_start = p + ", message: \"".len();
        let Some(laenge) = rest[text_start..].find('"') else {
            ergebnis.push_str(&rest[p..]);
            rest = "";
            break;
        };
        let englisch = &rest[text_start..text_start + laenge];
        let de = os_meldung(englisch).map(str::to_string).or_else(|| fehlertext(englisch));
        ergebnis.push_str(", nachricht: \"");
        ergebnis.push_str(de.as_deref().unwrap_or(englisch));
        ergebnis.push('"');
        rest = &rest[text_start + laenge + 1..];
    }
    ergebnis.push_str(rest);
    ergebnis
}

/// German text of an operating system error message.
fn os_meldung(text: &str) -> Option<&'static str> {
    Some(match text {
        "No such file or directory" => "Datei oder Verzeichnis nicht gefunden",
        "Permission denied" => "Zugriff verweigert",
        "File exists" => "Datei existiert bereits",
        "Is a directory" => "Ist ein Verzeichnis",
        "Not a directory" => "Ist kein Verzeichnis",
        "Directory not empty" => "Verzeichnis ist nicht leer",
        "Connection refused" => "Verbindung abgelehnt",
        "Broken pipe" => "Unterbrochene Pipe",
        "Resource temporarily unavailable" => "Ressource vorübergehend nicht verfügbar",
        "Operation timed out" | "Connection timed out" => "Zeitüberschreitung",
        "Invalid argument" => "Ungültiges Argument",
        "No space left on device" => "Kein Platz mehr auf dem Gerät",
        "Read-only file system" => "Schreibgeschütztes Dateisystem",
        _ => return None,
    })
}

/// `No such file or directory (os error 2)` → `Datei oder Verzeichnis nicht gefunden (Betriebssystemfehler 2)`
fn betriebssystemfehler(englisch: &str) -> Option<String> {
    let (text, rest) = englisch.rsplit_once(" (os error ")?;
    let nummer = rest.strip_suffix(')')?;
    match os_meldung(text) {
        Some(de) => Some(format!("{de} (Betriebssystemfehler {nummer})")),
        None => Some(format!("Betriebssystemfehler {nummer}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verschachtelt() {
        assert_eq!(debug("Some(Ok(true))"), "Etwas(Gut(wahr))");
        assert_eq!(debug("[None, Some(false)]"), "[Nichts, Etwas(falsch)]");
    }

    #[test]
    fn zeichenketten_bleiben() {
        assert_eq!(debug(r#"Some("true \"None\"")"#), r#"Etwas("true \"None\"")"#);
        assert_eq!(debug("Some('a')"), "Etwas('a')");
        assert_eq!(debug("('\\'', true)"), "('\\'', wahr)");
    }

    #[test]
    fn zahlen_bleiben() {
        assert_eq!(debug("Some(1e10)"), "Etwas(1e10)");
        assert_eq!(debug("ParseIntError { kind: InvalidDigit }"), "ZahlZerlegeFehler { art: UngültigeZiffer }");
    }

    #[test]
    fn ea_fehler_debug() {
        assert_eq!(
            debug(r#"Os { code: 2, kind: NotFound, message: "No such file or directory" }"#),
            r#"BsFehler { nummer: 2, art: NichtGefunden, nachricht: "Datei oder Verzeichnis nicht gefunden" }"#
        );
        assert_eq!(
            debug(r#"Custom { kind: InvalidData, error: "kaputt" }"#),
            r#"Eigen { art: UngültigeDaten, fehler: "kaputt" }"#
        );
        assert_eq!(
            debug(r#"Error { kind: UnexpectedEof, message: "failed to fill whole buffer" }"#),
            r#"Fehlertyp { art: UnerwartetesEnde, nachricht: "Puffer konnte nicht vollständig gefüllt werden" }"#
        );
    }

    #[test]
    fn betriebssystem() {
        assert_eq!(
            fehlertext("No such file or directory (os error 2)").unwrap(),
            "Datei oder Verzeichnis nicht gefunden (Betriebssystemfehler 2)"
        );
    }
}
