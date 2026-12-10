//! rustc JSON diagnostics → German [`Meldung`]s with locations in `.rost` files.
//!
//! The `rendered` field is never used: every word shown comes from
//! `meldungen.toml` or is a code fragment translated back into Rost.

use std::collections::HashMap;
use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

use crate::meldung::{Meldung, Ort, Stufe};
use crate::rueckuebersetzer::nach_rost_meldung;
use crate::uebersetzer::Quellkarte;

const VORLAGEN: &str = include_str!("meldungen.toml");

struct Vorlage {
    muster: Regex,
    text: String,
}

static ALLE: LazyLock<Vec<Vorlage>> = LazyLock::new(|| {
    #[derive(serde::Deserialize)]
    struct Datei {
        meldung: Vec<Eintrag>,
    }
    #[derive(serde::Deserialize)]
    struct Eintrag {
        muster: String,
        text: String,
    }
    let d: Datei = toml::from_str(VORLAGEN).expect("meldungen.toml ist ungültig");
    d.meldung
        .into_iter()
        .map(|e| Vorlage {
            muster: Regex::new(&format!("^(?s:{})$", e.muster)).unwrap_or_else(|f| panic!("Muster `{}`: {f}", e.muster)),
            text: e.text,
        })
        .collect()
});

static CODE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`([^`]*)`").unwrap());
static RS_PFAD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(quelle/[^\s:`]*?)\.rs\b").unwrap());

/// Generated file → (Rost file, source map).
#[derive(Default)]
pub struct Dateien {
    pub nach_erzeugt: HashMap<String, (String, Quellkarte)>,
    /// Absolute directory of the generated cargo project (to strip from absolute paths).
    pub erzeugt_wurzel: String,
}

impl Dateien {
    fn finde(&self, datei: &str) -> Option<&(String, Quellkarte)> {
        let rel = datei
            .strip_prefix(&self.erzeugt_wurzel)
            .map(|r| r.trim_start_matches('/'))
            .unwrap_or(datei);
        self.nach_erzeugt.get(rel)
    }
}

pub struct Umwandler<'a> {
    pub dateien: &'a Dateien,
    /// English texts without a German template (for `ziel/unuebersetzt.log`).
    pub fehlende: Vec<String>,
}

/// Translates code fragments in backticks and `.rs` paths in a German text.
fn code_verdeutschen(text: &str) -> String {
    let t = CODE.replace_all(text, |c: &regex::Captures| format!("`{}`", nach_rost_meldung(&c[1])));
    RS_PFAD.replace_all(&t, "$1.rost").into_owned()
}

/// English prose words that appear inside captured parts of a message
/// (outside of code), e.g. the `struct` in "expected struct `X`".
const PROSA: &[(&str, &str)] = &[
    ("floating-point number", "Kommazahl"),
    ("associated functions", "zugehörige Funktionen"),
    ("associated function", "zugehörige Funktion"),
    ("associated items", "zugehörige Elemente"),
    ("associated item", "zugehöriges Element"),
    ("associated constants", "zugehörige Konstanten"),
    ("associated constant", "zugehörige Konstante"),
    ("associated type", "zugehöriger Typ"),
    ("type parameter", "Typparameter"),
    ("unit struct", "Einheitsstruktur"),
    ("tuple struct", "Tupelstruktur"),
    ("tuple variant", "Tupelvariante"),
    ("unit variant", "Einheitsvariante"),
    ("unit type", "Einheitstyp"),
    ("fn pointer", "Funktionszeiger"),
    ("fn item", "Funktion"),
    ("opaque type", "undurchsichtiger Typ"),
    ("trait object", "Merkmalsobjekt"),
    ("mutable reference", "veränderliche Referenz"),
    ("raw pointer", "Rohzeiger"),
    ("string literal", "Zeichenkettenliteral"),
    ("local variable", "lokale Variable"),
    ("reserved keyword", "reserviertes Schlüsselwort"),
    ("an operator", "ein Operator"),
    ("an item", "ein Element"),
    ("function argument", "Funktionsargument"),
    ("method argument", "Methodenargument"),
    ("assigned value", "zugewiesenen Wert"),
    ("block return value", "Rückgabewert des Blocks"),
    ("which is required by", "benötigt von"),
    ("integer", "Ganzzahl"),
    ("structs", "Strukturen"),
    ("struct", "Struktur"),
    ("enums", "Aufzählungen"),
    ("enum", "Aufzählung"),
    ("union", "Verbund"),
    ("traits", "Merkmale"),
    ("trait", "Merkmal"),
    ("types", "Typen"),
    ("type", "Typ"),
    ("reference", "Referenz"),
    ("tuple", "Tupel"),
    ("array", "Reihung"),
    ("items", "Elemente"),
    ("item", "Element"),
    ("slice", "Ausschnitt"),
    ("closure", "Funktionsabschluss"),
    ("functions", "Funktionen"),
    ("function", "Funktion"),
    ("methods", "Methoden"),
    ("method", "Methode"),
    ("variables", "Variablen"),
    ("variable", "Variable"),
    ("values", "Werte"),
    ("value", "Wert"),
    ("constants", "Konstanten"),
    ("constant", "Konstante"),
    ("statics", "statische Variablen"),
    ("static", "statische Variable"),
    ("modules", "Module"),
    ("module", "Modul"),
    ("crate", "Kiste"),
    ("fields", "Felder"),
    ("field", "Feld"),
    ("variants", "Varianten"),
    ("variant", "Variante"),
    ("macros", "Makros"),
    ("macro", "Makro"),
    ("lifetime", "Lebensdauer"),
    ("arguments", "Argumente"),
    ("argument", "Argument"),
    ("parameters", "Parameter"),
    ("parameter", "Parameter"),
    ("char", "Zeichen"),
    ("identifier", "Bezeichner"),
    ("expression", "Ausdruck"),
    ("pattern", "Muster"),
    ("patterns", "Muster"),
    ("statement", "Anweisung"),
    ("keyword", "Schlüsselwort"),
    ("label", "Sprungmarke"),
    ("binding", "Bindung"),
    ("implementation", "Umsetzung"),
    ("and", "und"),
    ("or", "oder"),
];

static PROSA_MUSTER: LazyLock<Vec<(Regex, &'static str)>> = LazyLock::new(|| {
    PROSA
        .iter()
        .map(|(en, de)| (Regex::new(&format!(r"\b{}\b", regex::escape(en))).unwrap(), *de))
        .collect()
});

/// Translates prose words in the non-code parts of a captured message fragment.
/// Returns `None` if an English word outside of code is left over, so that a
/// broad template never lets English prose through.
fn prosa_uebersetzen(text: &str) -> Option<String> {
    let mut aus = String::new();
    for (n, teil) in text.split('`').enumerate() {
        if n > 0 {
            aus.push('`');
        }
        if n % 2 == 1 {
            aus.push_str(teil);
            continue;
        }
        // replace each phrase once, longest first, without re-translating German output
        let mut stuecke: Vec<(String, bool)> = vec![(teil.to_string(), false)];
        for (re, de) in PROSA_MUSTER.iter() {
            let mut neu = Vec::new();
            for (s, fertig) in stuecke {
                if fertig {
                    neu.push((s, true));
                    continue;
                }
                let mut letzt = 0;
                for m in re.find_iter(&s) {
                    neu.push((s[letzt..m.start()].to_string(), false));
                    neu.push((de.to_string(), true));
                    letzt = m.end();
                }
                neu.push((s[letzt..].to_string(), false));
            }
            stuecke = neu;
        }
        for (s, fertig) in stuecke {
            if !fertig && UNICODE_ESCAPE.replace_all(&s, "").chars().any(char::is_alphabetic) {
                return None;
            }
            aus.push_str(&s);
        }
    }
    Some(aus)
}

static UNICODE_ESCAPE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\u\{[0-9a-fA-F]+\}").unwrap());

static LEERZEILEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s*\n\s*").unwrap());

static PLATZHALTER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\$(\d+)").unwrap());

/// Translates one English compiler text, or `None` if no template matches.
pub fn uebersetze_text(englisch: &str) -> Option<String> {
    for v in ALLE.iter() {
        let Some(c) = v.muster.captures(englisch) else { continue };
        let mut ziel = String::new();
        let mut letzt = 0;
        let mut ok = true;
        for p in PLATZHALTER.captures_iter(&v.text) {
            let ganz = p.get(0).unwrap();
            ziel.push_str(&v.text[letzt..ganz.start()]);
            letzt = ganz.end();
            let n: usize = p[1].parse().unwrap_or(0);
            // a placeholder between backticks in the template is code, not prose
            let im_code = v.text[..ganz.start()].matches('`').count() % 2 == 1;
            match c.get(n).map(|m| if im_code { Some(m.as_str().to_string()) } else { prosa_uebersetzen(m.as_str()) }) {
                Some(Some(t)) => ziel.push_str(&t),
                Some(None) => {
                    ok = false;
                    break;
                }
                None => {}
            }
        }
        if ok {
            ziel.push_str(&v.text[letzt..]);
            return Some(code_verdeutschen(&ziel));
        }
    }
    None
}

/// Summary lines that Rost replaces with its own (dropped at top level).
fn ist_zusammenfassung(text: &str) -> bool {
    text.starts_with("aborting due to")
        || text.starts_with("For more information about")
        || text.starts_with("Some errors have detailed explanations")
        || text.ends_with("warning emitted")
        || text.ends_with("warnings emitted")
}

/// Child notes that add nothing for a Rost programmer. Never applied to a
/// top-level error, so a real error is never hidden.
fn ist_rauschen(text: &str) -> bool {
    ist_zusammenfassung(text)
        || text.starts_with("this error originates in the macro")
        || text.starts_with("this warning originates in the macro")
        || text.contains("in this macro invocation")
        // notes that only expose Rost's runtime wrapper
        || text.contains("Deutsch<'_")
        // links to English documentation and cargo advice do not apply to Rost
        || text.starts_with("for more information, visit")
        || text.starts_with("for more information, see")
        || text.contains("cargo add")
}

impl Umwandler<'_> {
    fn text(&mut self, englisch: &str) -> Option<String> {
        if englisch.trim().is_empty() {
            return Some(String::new());
        }
        let r = uebersetze_text(englisch.trim());
        if r.is_none() {
            self.fehlende.push(englisch.to_string());
        }
        r
    }

    /// Finds a location in a Rost file for a span, following macro expansions outwards.
    fn ort(&mut self, span: &Value) -> Option<Ort> {
        let mut s = span;
        loop {
            let datei = s["file_name"].as_str().unwrap_or_default();
            if let Some((rost, karte)) = self.dateien.finde(datei) {
                let a = s["byte_start"].as_u64()? as usize;
                let b = s["byte_end"].as_u64()? as usize;
                let beschriftung = s["label"].as_str().and_then(|l| self.text(l));
                let vorschlag = s["suggested_replacement"].as_str().map(|v| {
                    let v = nach_rost_meldung(v);
                    LEERZEILEN.replace_all(v.trim(), " ").into_owned()
                });
                return Some(Ort {
                    datei: rost.clone(),
                    bereich: karte.bereich(a..b),
                    beschriftung,
                    primaer: span["is_primary"].as_bool().unwrap_or(false),
                    vorschlag,
                });
            }
            s = s.get("expansion").and_then(|e| e.get("span")).filter(|v| !v.is_null())?;
        }
    }

    pub fn umwandeln(&mut self, d: &Value) -> Option<Meldung> {
        let stufe = match d["level"].as_str().unwrap_or_default() {
            "error" | "error: internal compiler error" => Stufe::Fehler,
            "warning" => Stufe::Warnung,
            "note" => Stufe::Hinweis,
            "help" => Stufe::Hilfe,
            _ => return None,
        };
        let englisch = d["message"].as_str().unwrap_or_default();
        if ist_zusammenfassung(englisch) {
            return None;
        }
        // error codes stay (E0308); lint names are translated (unused_variables → unbenutzte_variablen)
        let code = d["code"]["code"].as_str().map(|c| {
            crate::woerterbuch::woerterbuch().nach_deutsch(c).unwrap_or(c).to_string()
        });
        let mut orte: Vec<Ort> = Vec::new();
        if let Some(spans) = d["spans"].as_array() {
            for s in spans {
                if let Some(o) = self.ort(s) {
                    if !orte.iter().any(|x| x.bereich == o.bereich && x.beschriftung == o.beschriftung) {
                        orte.push(o);
                    }
                }
            }
        }
        let (text, urtext) = match self.text(englisch) {
            Some(t) => (t, None),
            None => {
                let teile: Vec<String> = CODE
                    .captures_iter(englisch)
                    .map(|c| format!("`{}`", nach_rost_meldung(&c[1])))
                    .collect();
                let mut t = "Meldung noch nicht übersetzt".to_string();
                if !teile.is_empty() {
                    t.push_str(&format!(" (betrifft {})", teile.join(", ")));
                }
                (t, Some(englisch.to_string()))
            }
        };
        let mut kinder = Vec::new();
        if let Some(liste) = d["children"].as_array() {
            for k in liste {
                if let Some(m) = self.kind(k) {
                    kinder.push(m);
                }
            }
        }
        Some(Meldung { stufe, code, text, orte, kinder, urtext })
    }

    fn kind(&mut self, k: &Value) -> Option<Meldung> {
        let stufe = match k["level"].as_str().unwrap_or_default() {
            "note" => Stufe::Hinweis,
            "help" => Stufe::Hilfe,
            "warning" => Stufe::Warnung,
            "error" => Stufe::Fehler,
            _ => return None,
        };
        let englisch = k["message"].as_str().unwrap_or_default();
        if ist_rauschen(englisch) {
            return None;
        }
        let mut orte = Vec::new();
        if let Some(spans) = k["spans"].as_array() {
            for s in spans {
                if let Some(o) = self.ort(s) {
                    orte.push(o);
                }
            }
        }
        let hat_vorschlag = orte.iter().any(|o| o.vorschlag.is_some());
        let (text, urtext) = match self.text(englisch) {
            Some(t) => (t, None),
            None if hat_vorschlag => ("Vorschlag".to_string(), Some(englisch.to_string())),
            None => return None,
        };
        Some(Meldung { stufe, code: None, text, orte, kinder: Vec::new(), urtext })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vorlagen_laden() {
        assert!(!ALLE.is_empty());
        assert_eq!(uebersetze_text("mismatched types").as_deref(), Some("Typen stimmen nicht überein"));
        assert_eq!(
            uebersetze_text("expected `i32`, found `String`").as_deref(),
            Some("erwartet `g32`, gefunden `Zeichenkette`")
        );
    }
}
