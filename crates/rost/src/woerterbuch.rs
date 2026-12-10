//! The German↔English dictionary. Single source of truth: `woerterbuch/woerterbuch.toml`.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::LazyLock;

use unicode_normalization::UnicodeNormalization;

const QUELLE: &str = include_str!("../../../woerterbuch/woerterbuch.toml");
const ENGLISCH: &str = include_str!("../../../woerterbuch/englisch.txt");

/// Rust keywords (strict, reserved, 2024). An identifier colliding with one of
/// these must be emitted as a raw identifier.
pub const RUST_SCHLUESSELWOERTER: &[&str] = &[
    "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn", "for",
    "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return",
    "self", "Self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use",
    "where", "while", "async", "await", "dyn", "abstract", "become", "box", "do", "final",
    "macro", "override", "priv", "typeof", "unsized", "virtual", "yield", "try", "gen",
];

/// Keywords that cannot be raw identifiers.
pub const NICHT_ROH: &[&str] = &["self", "Self", "super", "crate", "_"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kategorie {
    Schluesselwort,
    Primitiv,
    Sonder,
    Name,
}

pub struct Woerterbuch {
    /// deutsch → englisch (homographs map to themselves)
    vorwaerts: HashMap<String, String>,
    kategorie: HashMap<String, Kategorie>,
    /// englisch → deutsch (inverse plus `[ersatz]`)
    rueckwaerts: HashMap<String, String>,
    /// English names that are rejected in Rost source.
    englisch: HashSet<String>,
    /// ASCII transliteration → German word.
    umschrift: HashMap<String, String>,
    homographen: HashSet<String>,
    /// For validation: every (section, german, english) triple in file order.
    pub eintraege: Vec<(String, String, String)>,
    pub ersatz: Vec<(String, String)>,
}

pub fn nfc(s: &str) -> String {
    s.nfc().collect()
}

pub fn ascii_umschrift(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 4);
    for c in s.chars() {
        match c {
            'ä' => out.push_str("ae"),
            'ö' => out.push_str("oe"),
            'ü' => out.push_str("ue"),
            'Ä' => out.push_str("Ae"),
            'Ö' => out.push_str("Oe"),
            'Ü' => out.push_str("Ue"),
            'ß' => out.push_str("ss"),
            c => out.push(c),
        }
    }
    out
}

static WOERTERBUCH: LazyLock<Woerterbuch> = LazyLock::new(|| Woerterbuch::lade(QUELLE, ENGLISCH));

pub fn woerterbuch() -> &'static Woerterbuch {
    &WOERTERBUCH
}

impl Woerterbuch {
    pub fn lade(toml_text: &str, englisch_text: &str) -> Woerterbuch {
        let tabelle: toml::Table = toml_text.parse().expect("woerterbuch.toml ist ungültig");
        let mut eintraege = Vec::new();
        let mut ersatz = Vec::new();
        let mut homographen = HashSet::new();
        for (abschnitt, wert) in &tabelle {
            let toml::Value::Table(t) = wert else { continue };
            match abschnitt.as_str() {
                "homographen" => {
                    if let Some(toml::Value::Array(liste)) = t.get("woerter") {
                        for w in liste {
                            if let Some(w) = w.as_str() {
                                homographen.insert(nfc(w));
                            }
                        }
                    }
                }
                "ersatz" => {
                    for (en, de) in t {
                        ersatz.push((en.clone(), nfc(de.as_str().unwrap_or_default())));
                    }
                }
                _ => {
                    for (de, en) in t {
                        eintraege.push((
                            abschnitt.clone(),
                            nfc(de),
                            en.as_str().unwrap_or_default().to_string(),
                        ));
                    }
                }
            }
        }

        let mut vorwaerts = HashMap::new();
        let mut kategorie = HashMap::new();
        let mut rueckwaerts = HashMap::new();
        for (abschnitt, de, en) in &eintraege {
            let k = match abschnitt.as_str() {
                "schluesselwoerter" => Kategorie::Schluesselwort,
                "primitive" => Kategorie::Primitiv,
                "sonder" => Kategorie::Sonder,
                _ => Kategorie::Name,
            };
            vorwaerts.insert(de.clone(), en.clone());
            kategorie.insert(de.clone(), k);
            rueckwaerts.insert(en.clone(), de.clone());
        }
        for h in &homographen {
            vorwaerts.entry(h.clone()).or_insert_with(|| h.clone());
            kategorie.entry(h.clone()).or_insert(Kategorie::Name);
        }
        for (en, de) in &ersatz {
            rueckwaerts.entry(en.clone()).or_insert_with(|| de.clone());
        }

        let mut englisch: HashSet<String> = englisch_text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .map(str::to_string)
            .collect();
        for (_, de, en) in &eintraege {
            if de != en && !en.starts_with("__rost") {
                englisch.insert(en.clone());
            }
        }
        for kw in RUST_SCHLUESSELWOERTER {
            englisch.insert(kw.to_string());
        }
        for (en, _) in &ersatz {
            englisch.insert(en.clone());
        }
        for h in &homographen {
            englisch.remove(h);
        }
        // A German dictionary word is never rejected as English.
        for de in vorwaerts.keys() {
            englisch.remove(de);
        }

        let mut umschrift = HashMap::new();
        for de in vorwaerts.keys() {
            let a = ascii_umschrift(de);
            if &a != de && !vorwaerts.contains_key(&a) {
                umschrift.insert(a, de.clone());
            }
        }

        Woerterbuch {
            vorwaerts,
            kategorie,
            rueckwaerts,
            englisch,
            umschrift,
            homographen,
            eintraege,
            ersatz,
        }
    }

    /// German → English.
    pub fn nach_englisch(&self, deutsch: &str) -> Option<&str> {
        self.vorwaerts.get(deutsch).map(String::as_str)
    }

    pub fn kategorie(&self, deutsch: &str) -> Option<Kategorie> {
        self.kategorie.get(deutsch).copied()
    }

    /// English → German.
    pub fn nach_deutsch(&self, englisch: &str) -> Option<&str> {
        self.rueckwaerts.get(englisch).map(String::as_str)
    }

    pub fn ist_englisch(&self, wort: &str) -> bool {
        self.englisch.contains(wort)
    }

    pub fn umschrift(&self, wort: &str) -> Option<&str> {
        self.umschrift.get(wort).map(String::as_str)
    }

    pub fn ist_homograph(&self, wort: &str) -> bool {
        self.homographen.contains(wort)
    }

    /// Primitive type for a literal suffix, German → English.
    pub fn primitiv(&self, deutsch: &str) -> Option<&str> {
        match self.kategorie(deutsch) {
            Some(Kategorie::Primitiv) => self.nach_englisch(deutsch),
            _ => None,
        }
    }

    /// English → German map without identities, sorted; used to generate the runtime table.
    pub fn rueckwaerts_sortiert(&self) -> BTreeMap<&str, &str> {
        self.rueckwaerts
            .iter()
            .filter(|(en, de)| en != de)
            .map(|(en, de)| (en.as_str(), de.as_str()))
            .collect()
    }

    pub fn alle_deutschen(&self) -> impl Iterator<Item = &str> {
        self.vorwaerts.keys().map(String::as_str)
    }

    pub fn englische_liste(&self) -> &HashSet<String> {
        &self.englisch
    }
}

pub fn ist_rust_schluesselwort(w: &str) -> bool {
    RUST_SCHLUESSELWOERTER.contains(&w)
}

/// Validates the dictionary invariants; returns a list of problems.
pub fn pruefe(wb: &Woerterbuch, inventar: &str) -> Vec<String> {
    let mut probleme = Vec::new();
    let mut de_gesehen: HashMap<&str, &str> = HashMap::new();
    let mut en_gesehen: HashMap<&str, &str> = HashMap::new();
    let inventar: HashSet<&str> = inventar
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    let englische_werte: HashSet<&str> = wb.eintraege.iter().map(|(_, _, en)| en.as_str()).collect();

    for (abschnitt, de, en) in &wb.eintraege {
        if let Some(alt) = de_gesehen.insert(de, abschnitt) {
            probleme.push(format!("deutsches Wort `{de}` doppelt ({alt}, {abschnitt})"));
        }
        if let Some(alt) = en_gesehen.insert(en, de) {
            probleme.push(format!("englisches Wort `{en}` hat zwei deutsche Wörter: `{alt}` und `{de}`"));
        }
        if nfc(de) != *de {
            probleme.push(format!("`{de}` ist nicht NFC-normalisiert"));
        }
        if !ra_ap_rustc_lexer::is_ident(de) {
            probleme.push(format!("`{de}` ist kein gültiger Bezeichner"));
        }
        if de != en && englische_werte.contains(de.as_str()) {
            probleme.push(format!("deutsches Wort `{de}` ist zugleich englischer Name eines anderen Eintrags"));
        }
        if de != en && inventar.contains(de.as_str()) && !wb.ist_homograph(de) {
            probleme.push(format!(
                "deutsches Wort `{de}` ist auch ein englischer Name der Standardbibliothek"
            ));
        }
        if de != en
            && ist_rust_schluesselwort(de)
            && abschnitt != "schluesselwoerter"
        {
            probleme.push(format!("deutsches Wort `{de}` ist ein Rust-Schlüsselwort"));
        }
        let a = ascii_umschrift(de);
        if &a != de && englische_werte.contains(a.as_str()) {
            probleme.push(format!("Umschrift `{a}` von `{de}` ist ein englischer Name"));
        }
    }
    for (en, de) in &wb.ersatz {
        if wb.nach_englisch(de).is_none() {
            probleme.push(format!("Ersatz `{en}` verweist auf unbekanntes Wort `{de}`"));
        }
    }
    probleme
}

/// Source of `crates/rost-laufzeit/src/wortschatz.rs` (English → German for runtime output).
pub fn wortschatz_quelle(wb: &Woerterbuch) -> String {
    let mut s = String::from(
        "// Erzeugt aus woerterbuch/woerterbuch.toml – nicht von Hand bearbeiten.\n\
         // Neu erzeugen: `ROST_AKTUALISIEREN=1 cargo test -p rost --test woerterbuch`\n\n\
         /// Englischer Name der Standardbibliothek → deutsches Rost-Wort.\n\
         pub(crate) fn deutsch(englisch: &str) -> Option<&'static str> {\n    Some(match englisch {\n",
    );
    for (en, de) in wb.rueckwaerts_sortiert() {
        s.push_str(&format!("        {en:?} => {de:?},\n"));
    }
    s.push_str("        _ => return None,\n    })\n}\n");
    s
}
