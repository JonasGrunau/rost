//! Diagnostics as Rost shows them: German text, locations in `.rost` files.

use std::collections::HashMap;
use std::fmt::Write;
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stufe {
    Fehler,
    Warnung,
    Hinweis,
    Hilfe,
}

impl Stufe {
    pub fn wort(self) -> &'static str {
        match self {
            Stufe::Fehler => "fehler",
            Stufe::Warnung => "warnung",
            Stufe::Hinweis => "hinweis",
            Stufe::Hilfe => "hilfe",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Ort {
    pub datei: String,
    /// Byte range in the `.rost` source.
    pub bereich: Range<usize>,
    pub beschriftung: Option<String>,
    pub primaer: bool,
    /// Suggested replacement (already in Rost syntax).
    pub vorschlag: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Meldung {
    pub stufe: Stufe,
    pub code: Option<String>,
    pub text: String,
    pub orte: Vec<Ort>,
    pub kinder: Vec<Meldung>,
    /// Original English text, shown only with `--urtext` for untranslated messages.
    pub urtext: Option<String>,
}

impl Meldung {
    pub fn fehler(text: impl Into<String>) -> Meldung {
        Meldung {
            stufe: Stufe::Fehler,
            code: None,
            text: text.into(),
            orte: Vec::new(),
            kinder: Vec::new(),
            urtext: None,
        }
    }

    pub fn mit_ort(mut self, datei: &str, bereich: Range<usize>, beschriftung: Option<String>) -> Meldung {
        self.orte.push(Ort {
            datei: datei.to_string(),
            bereich,
            beschriftung,
            primaer: true,
            vorschlag: None,
        });
        self
    }

    pub fn mit_hilfe(mut self, text: impl Into<String>) -> Meldung {
        self.kinder.push(Meldung {
            stufe: Stufe::Hilfe,
            code: None,
            text: text.into(),
            orte: Vec::new(),
            kinder: Vec::new(),
            urtext: None,
        });
        self
    }
}

pub struct Darstellung<'a> {
    pub quellen: &'a HashMap<String, String>,
    pub farbe: bool,
    pub urtext: bool,
}

struct Farben {
    rot: &'static str,
    gelb: &'static str,
    blau: &'static str,
    gruen: &'static str,
    fett: &'static str,
    aus: &'static str,
}

const MIT: Farben = Farben {
    rot: "\x1b[1;31m",
    gelb: "\x1b[1;33m",
    blau: "\x1b[1;34m",
    gruen: "\x1b[1;32m",
    fett: "\x1b[1m",
    aus: "\x1b[0m",
};
const OHNE: Farben = Farben { rot: "", gelb: "", blau: "", gruen: "", fett: "", aus: "" };

/// 1-based line and column (in chars) of a byte offset.
pub fn zeile_spalte(quelle: &str, byte: usize) -> (usize, usize) {
    let byte = byte.min(quelle.len());
    let byte = (0..=byte).rev().find(|&b| quelle.is_char_boundary(b)).unwrap_or(0);
    let vorher = &quelle[..byte];
    let zeile = vorher.matches('\n').count() + 1;
    let zeilenstart = vorher.rfind('\n').map(|p| p + 1).unwrap_or(0);
    let spalte = quelle[zeilenstart..byte].chars().count() + 1;
    (zeile, spalte)
}

fn zeilentext(quelle: &str, zeile: usize) -> &str {
    quelle.lines().nth(zeile - 1).unwrap_or("")
}

impl Darstellung<'_> {
    pub fn darstellen(&self, m: &Meldung) -> String {
        let f = if self.farbe { &MIT } else { &OHNE };
        let mut out = String::new();
        let stufenfarbe = match m.stufe {
            Stufe::Fehler => f.rot,
            Stufe::Warnung => f.gelb,
            Stufe::Hinweis | Stufe::Hilfe => f.gruen,
        };
        let code = m.code.as_deref().map(|c| format!("[{c}]")).unwrap_or_default();
        let _ = writeln!(out, "{stufenfarbe}{}{code}{}{}: {}{}", m.stufe.wort(), f.aus, f.fett, m.text, f.aus);
        if self.urtext {
            if let Some(u) = &m.urtext {
                let _ = writeln!(out, "  {}= Urtext:{} {u}", f.blau, f.aus);
            }
        }
        let rand = self.randbreite(m);
        self.schnipsel(&mut out, &m.orte, rand, f);
        for kind in &m.kinder {
            if kind.orte.iter().any(|o| o.vorschlag.is_none()) && !kind.orte.is_empty() {
                // child with its own locations: render as a sub-block
                let _ = writeln!(out, "{}{}:{} {}", f.gruen, kind.stufe.wort(), f.aus, kind.text);
                self.schnipsel(&mut out, &kind.orte, rand, f);
            } else {
                let vorschlaege: Vec<String> = kind
                    .orte
                    .iter()
                    .filter_map(|o| o.vorschlag.clone())
                    .filter(|v| !v.trim().is_empty())
                    .map(|v| format!("`{v}`"))
                    .fold(Vec::new(), |mut a: Vec<String>, v| {
                        if !a.contains(&v) {
                            a.push(v);
                        }
                        a
                    });
                let mut text = kind.text.clone();
                // a suggestion the message already quotes is not repeated
                let vorschlaege: Vec<String> = vorschlaege.into_iter().filter(|v| !text.contains(v.as_str())).collect();
                if !vorschlaege.is_empty() {
                    let sep = if text.ends_with(':') { " " } else { ": " };
                    text = format!("{text}{sep}{}", vorschlaege.join(", "));
                }
                // continuation lines line up under the first line's text
                let einzug = " ".repeat(rand + 5 + kind.stufe.wort().chars().count());
                let text = text.replace('\n', &format!("\n{einzug}"));
                let _ = writeln!(out, "{:rand$} {}={} {}: {}", "", f.blau, f.aus, kind.stufe.wort(), text, rand = rand);
            }
            if self.urtext {
                if let Some(u) = &kind.urtext {
                    let _ = writeln!(out, "{:rand$}   Urtext: {u}", "", rand = rand);
                }
            }
        }
        out
    }

    fn randbreite(&self, m: &Meldung) -> usize {
        let mut max = 1;
        let alle = m.orte.iter().chain(m.kinder.iter().flat_map(|k| k.orte.iter()));
        for o in alle {
            if let Some(q) = self.quellen.get(&o.datei) {
                let (z, _) = zeile_spalte(q, o.bereich.end);
                max = max.max(z);
            }
        }
        max.to_string().len()
    }

    fn schnipsel(&self, out: &mut String, orte: &[Ort], rand: usize, f: &Farben) {
        if orte.is_empty() {
            return;
        }
        let haupt = orte.iter().find(|o| o.primaer).unwrap_or(&orte[0]);
        let Some(quelle) = self.quellen.get(&haupt.datei) else {
            let _ = writeln!(out, "{:rand$}{}-->{} {}", "", f.blau, f.aus, haupt.datei, rand = rand);
            return;
        };
        let (z, s) = zeile_spalte(quelle, haupt.bereich.start);
        let _ = writeln!(out, "{:rand$}{}-->{} {}:{}:{}", "", f.blau, f.aus, haupt.datei, z, s, rand = rand);
        let _ = writeln!(out, "{:rand$} {}|{}", "", f.blau, f.aus, rand = rand);

        // group locations of this file by line
        let mut nach_zeile: Vec<(usize, &Ort)> = orte
            .iter()
            .filter(|o| o.datei == haupt.datei)
            .map(|o| (zeile_spalte(quelle, o.bereich.start).0, o))
            .collect();
        nach_zeile.sort_by_key(|(z, o)| (*z, o.bereich.start));
        let mut letzte = 0;
        for (zeile, ort) in &nach_zeile {
            if *zeile != letzte {
                if letzte != 0 && *zeile > letzte + 1 {
                    let _ = writeln!(out, "{}...{}", f.blau, f.aus);
                }
                let _ = writeln!(
                    out,
                    "{}{:>rand$} |{} {}",
                    f.blau,
                    zeile,
                    f.aus,
                    zeilentext(quelle, *zeile),
                    rand = rand
                );
                letzte = *zeile;
            }
            let (_, sp) = zeile_spalte(quelle, ort.bereich.start);
            let (ez, es) = zeile_spalte(quelle, ort.bereich.end);
            let zeilenlaenge = zeilentext(quelle, *zeile).chars().count() + 1;
            let ende = if ez == *zeile { es } else { zeilenlaenge };
            let breite = ende.saturating_sub(sp).max(1);
            let zeichen = if ort.primaer { '^' } else { '-' };
            let farbe = if ort.primaer { f.rot } else { f.blau };
            let strich: String = std::iter::repeat_n(zeichen, breite).collect();
            let beschr = ort.beschriftung.as_deref().unwrap_or("");
            let _ = writeln!(
                out,
                "{:rand$} {}|{} {:pad$}{farbe}{strich} {beschr}{}",
                "",
                f.blau,
                f.aus,
                "",
                f.aus,
                rand = rand,
                pad = sp - 1
            );
        }
        let _ = writeln!(out, "{:rand$} {}|{}", "", f.blau, f.aus, rand = rand);
    }
}

/// German description of an I/O error, for Rost's own messages (the
/// `Display` of `io::ErrorKind` is English).
pub fn ea_fehler(e: &std::io::Error) -> &'static str {
    use std::io::ErrorKind as A;
    match e.kind() {
        A::NotFound => "nicht gefunden",
        A::PermissionDenied => "Zugriff verweigert",
        A::AlreadyExists => "existiert bereits",
        A::InvalidInput => "ungültige Eingabe",
        A::InvalidData => "ungültige Daten",
        A::UnexpectedEof => "unerwartetes Dateiende",
        A::WriteZero => "nichts geschrieben",
        A::Interrupted => "unterbrochen",
        A::OutOfMemory => "kein Speicher mehr",
        A::IsADirectory => "ist ein Verzeichnis",
        A::NotADirectory => "ist kein Verzeichnis",
        A::DirectoryNotEmpty => "Verzeichnis ist nicht leer",
        A::ReadOnlyFilesystem => "schreibgeschütztes Dateisystem",
        A::StorageFull => "kein Platz mehr auf dem Datenträger",
        A::TimedOut => "Zeitüberschreitung",
        A::Unsupported => "nicht unterstützt",
        _ => "Fehler des Betriebssystems",
    }
}
