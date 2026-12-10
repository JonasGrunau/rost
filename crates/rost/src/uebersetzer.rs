//! Rost → Rust: a line-preserving token rewrite.
//!
//! Invariant: inserted text never contains a newline, so line N of the `.rost`
//! file is line N of the generated `.rs` file. Every change is recorded in a
//! byte-offset [`Quellkarte`].

use std::collections::HashSet;
use std::ops::Range;
use std::path::Path;

use crate::format;
use crate::lexer::{self, Art, LitArt, Token};
use crate::meldung::{zeile_spalte, Meldung};
use crate::woerterbuch::{self, ist_rust_schluesselwort, nfc, Kategorie, Woerterbuch, NICHT_ROH};

pub const LAUFZEIT: &str = "::rost_laufzeit";

pub struct Eingabe<'a> {
    /// Path relative to the project root, e.g. `quelle/haupt.rost`.
    pub pfad: &'a str,
    pub quelle: &'a str,
    /// Crate root (`quelle/haupt.rost`)?
    pub wurzel: bool,
}

pub struct Uebersetzung {
    pub rust: String,
    pub karte: Quellkarte,
    pub fehler: Vec<Meldung>,
    /// Module files declared in this file (project-relative `.rost` paths).
    pub module: Vec<(String, Range<usize>)>,
}

#[derive(Clone, Debug)]
struct Abschnitt {
    erz: Range<usize>,
    quelle: Range<usize>,
}

/// Maps byte offsets in the generated Rust back to the Rost source.
#[derive(Clone, Debug, Default)]
pub struct Quellkarte {
    abschnitte: Vec<Abschnitt>,
    quelle_laenge: usize,
}

impl Quellkarte {
    pub fn nach_quelle(&self, erz: usize) -> usize {
        let idx = self.abschnitte.partition_point(|a| a.erz.start <= erz);
        if idx == 0 {
            return 0;
        }
        let a = &self.abschnitte[idx - 1];
        if erz > a.erz.end {
            return a.quelle.end;
        }
        if a.erz.len() == a.quelle.len() {
            a.quelle.start + (erz - a.erz.start)
        } else if erz == a.erz.end {
            a.quelle.end
        } else {
            a.quelle.start
        }
    }

    /// Maps an exclusive end offset. A span that ends inside a replaced
    /// token or inside inserted text ends after the original token.
    fn nach_quelle_ende(&self, ende: usize) -> usize {
        if ende == 0 {
            return 0;
        }
        let letztes = ende - 1;
        let idx = self.abschnitte.partition_point(|a| a.erz.start <= letztes);
        if idx == 0 {
            return 0;
        }
        let a = &self.abschnitte[idx - 1];
        if letztes >= a.erz.end || a.erz.len() != a.quelle.len() {
            a.quelle.end
        } else {
            a.quelle.start + (ende - a.erz.start)
        }
    }

    pub fn bereich(&self, erz: Range<usize>) -> Range<usize> {
        let start = self.nach_quelle(erz.start).min(self.quelle_laenge);
        let ende = if erz.end > erz.start { self.nach_quelle_ende(erz.end) } else { start };
        start..ende.min(self.quelle_laenge).max(start)
    }
}

struct Schreiber {
    text: String,
    karte: Vec<Abschnitt>,
}

impl Schreiber {
    fn kopiere(&mut self, quelle: Range<usize>, text: &str) {
        if text.is_empty() {
            return;
        }
        let s = self.text.len();
        self.text.push_str(text);
        self.karte.push(Abschnitt { erz: s..self.text.len(), quelle });
    }

    fn einfuegen(&mut self, text: &str, anker: usize) {
        debug_assert!(!text.contains('\n'));
        self.kopiere(anker..anker, text);
    }
}

struct Lauf<'a> {
    q: &'a str,
    pfad: &'a str,
    wurzel: bool,
    t: Vec<Token>,
    paar: Vec<Option<usize>>,
    aus: Schreiber,
    fehler: Vec<Meldung>,
    module: Vec<(String, Range<usize>)>,
    /// inline modules currently open: (German name, index of the closing brace)
    modul_stapel: Vec<(String, usize)>,
    pfad_erledigt: HashSet<usize>,
    haupt_ort: Option<Range<usize>>,
    wb: &'static Woerterbuch,
}

pub fn uebersetze(e: &Eingabe) -> Uebersetzung {
    let t = lexer::zerlege(e.quelle);
    let paar = lexer::paare(&t);
    let mut lauf = Lauf {
        q: e.quelle,
        pfad: e.pfad,
        wurzel: e.wurzel,
        t,
        paar,
        aus: Schreiber { text: String::with_capacity(e.quelle.len() * 5 / 4), karte: Vec::new() },
        fehler: Vec::new(),
        module: Vec::new(),
        modul_stapel: Vec::new(),
        pfad_erledigt: HashSet::new(),
        haupt_ort: None,
        wb: woerterbuch::woerterbuch(),
    };
    let n = lauf.t.len();
    lauf.gib_aus(0, n);
    lauf.abschluss();
    let quelle_laenge = e.quelle.len();
    Uebersetzung {
        rust: lauf.aus.text,
        karte: Quellkarte { abschnitte: lauf.aus.karte, quelle_laenge },
        fehler: lauf.fehler,
        module: lauf.module,
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Modus {
    Normal,
    /// `behaupten!`: insert the condition's source text after argument 0
    Behaupten,
}

impl<'a> Lauf<'a> {
    fn text(&self, i: usize) -> &'a str {
        self.t[i].text(self.q)
    }

    fn bereich(&self, i: usize) -> Range<usize> {
        self.t[i].start..self.t[i].ende
    }

    fn naechstes(&self, i: usize) -> Option<usize> {
        (i + 1..self.t.len()).find(|&j| !self.t[j].ist_trivia())
    }

    fn vorheriges(&self, i: usize) -> Option<usize> {
        (0..i).rev().find(|&j| !self.t[j].ist_trivia())
    }

    fn roh(&mut self, i: usize) {
        let r = self.bereich(i);
        let s = self.text(i);
        self.aus.kopiere(r, s);
    }

    fn roh_bereich(&mut self, von: usize, bis: usize) {
        for i in von..bis {
            self.roh(i);
        }
    }

    fn fehler(&mut self, bereich: Range<usize>, text: String, hilfe: Option<String>) {
        let mut m = Meldung::fehler(text).mit_ort(self.pfad, bereich, None);
        if let Some(h) = hilfe {
            m = m.mit_hilfe(h);
        }
        self.fehler.push(m);
    }

    /// English name of a German identifier (without strictness checks).
    fn englisch_von(&self, i: usize) -> Option<String> {
        match self.t[i].art {
            Art::Bezeichner => self.wb.nach_englisch(&nfc(self.text(i))).map(str::to_string),
            _ => None,
        }
    }

    fn ist_englisch_wort(&self, i: usize, wort: &str) -> bool {
        self.englisch_von(i).as_deref() == Some(wort)
    }

    /// Maps a German identifier to its Rust spelling, reporting strictness errors.
    fn bezeichner_ziel(&mut self, name: &str, bereich: Range<usize>) -> String {
        if let Some(en) = self.wb.nach_englisch(name) {
            return en.to_string();
        }
        if self.wb.ist_englisch(name) {
            match self.wb.nach_deutsch(name) {
                Some(de) => self.fehler(
                    bereich,
                    format!("Englischer Bezeichner `{name}` ist in Rost nicht erlaubt"),
                    Some(format!("verwende `{de}`")),
                ),
                None => self.fehler(
                    bereich,
                    format!("`{name}` ist ein englischer Name"),
                    Some(
                        "für diesen Namen der Standardbibliothek gibt es noch kein deutsches Wort; \
                         wähle einen deutschen Bezeichner oder ergänze woerterbuch/woerterbuch.toml"
                            .to_string(),
                    ),
                ),
            }
            return name.to_string();
        }
        if let Some(de) = self.wb.umschrift(name) {
            self.fehler(
                bereich,
                format!("`{name}` ist keine Rost-Schreibweise"),
                Some(format!("Rost schreibt Umlaute aus: verwende `{de}`")),
            );
            return name.to_string();
        }
        if ist_rust_schluesselwort(name) {
            if NICHT_ROH.contains(&name) {
                return name.to_string();
            }
            return format!("r#{name}");
        }
        name.to_string()
    }

    fn abschluss(&mut self) {
        let ende = self.q.len();
        let mut anhang = String::new();
        if !self.q.ends_with('\n') {
            anhang.push('\n');
        }
        anhang.push_str("#[allow(unused_imports)] use ::rost_laufzeit::vorspiel::*;\n");
        let anker;
        if self.wurzel {
            match self.haupt_ort.clone() {
                Some(r) => {
                    anker = r.start;
                    anhang.push_str(
                        "fn main() -> ::std::process::ExitCode { ::rost_laufzeit::starte(__rost_haupt) }\n",
                    );
                }
                None => {
                    anker = ende;
                    let m = Meldung::fehler(format!("In `{}` fehlt die Funktion `haupt`", self.pfad))
                        .mit_hilfe("lege sie an: `funktion haupt() { … }`");
                    self.fehler.push(m);
                }
            }
        } else {
            anker = ende;
        }
        // appended after the last line: allowed to contain newlines
        let s = self.aus.text.len();
        self.aus.text.push_str(&anhang);
        self.aus.karte.push(Abschnitt { erz: s..self.aus.text.len(), quelle: anker..anker });
    }

    fn gib_aus(&mut self, von: usize, bis: usize) {
        let mut i = von;
        while i < bis {
            while let Some((_, zu)) = self.modul_stapel.last() {
                if *zu == i {
                    let anker = self.t[i].start;
                    self.aus.einfuegen("#[allow(unused_imports)] use ::rost_laufzeit::vorspiel::*; ", anker);
                    self.modul_stapel.pop();
                } else {
                    break;
                }
            }
            match self.t[i].art {
                Art::Bezeichner => {
                    if let Some(weiter) = self.makro(i, bis) {
                        i = weiter;
                        continue;
                    }
                    self.bezeichner(i);
                }
                Art::RohBezeichner => self.roh_bezeichner(i),
                Art::Lebensdauer => self.lebensdauer(i),
                Art::Literal { .. } => self.literal(i),
                _ => self.roh(i),
            }
            i += 1;
        }
    }

    fn bezeichner(&mut self, i: usize) {
        let name = nfc(self.text(i));
        let bereich = self.bereich(i);
        let ziel = self.bezeichner_ziel(&name, bereich.clone());
        match ziel.as_str() {
            "mod" => self.modul(i, None),
            "pub" => self.oeffentlich(i),
            "__rost_haupt" => {
                if self.wurzel
                    && self.modul_stapel.is_empty()
                    && self.vorheriges(i).is_some_and(|p| self.ist_englisch_wort(p, "fn"))
                {
                    self.haupt_ort = Some(bereich.clone());
                }
            }
            _ => {}
        }
        self.aus.kopiere(bereich, &ziel);
    }

    fn roh_bezeichner(&mut self, i: usize) {
        let text = self.text(i);
        let name = nfc(&text[2..]);
        let bereich = self.bereich(i);
        if self.wb.kategorie(&name) == Some(Kategorie::Schluesselwort) {
            // `r#funktion` is the identifier `funktion`
            let ziel = if ist_rust_schluesselwort(&name) { format!("r#{name}") } else { name };
            self.aus.kopiere(bereich, &ziel);
            return;
        }
        let ziel = self.bezeichner_ziel(&name, bereich.clone());
        self.aus.kopiere(bereich, &ziel);
    }

    fn lebensdauer(&mut self, i: usize) {
        let text = self.text(i);
        let name = nfc(&text[1..]);
        let bereich = self.bereich(i);
        if name == "_" {
            self.roh(i);
            return;
        }
        let ziel = if let Some(en) = self.wb.nach_englisch(&name) {
            en.to_string()
        } else if self.wb.ist_englisch(&name) {
            let hilfe = self.wb.nach_deutsch(&name).map(|de| format!("verwende `'{de}`"));
            self.fehler(bereich.clone(), format!("Englische Lebensdauer `'{name}` ist in Rost nicht erlaubt"), hilfe);
            name
        } else {
            name
        };
        self.aus.kopiere(bereich, &format!("'{ziel}"));
    }

    fn literal(&mut self, i: usize) {
        let Art::Literal { art, suffix } = self.t[i].art else { return self.roh(i) };
        let t = self.t[i];
        if matches!(art, LitArt::Ganz | LitArt::Komma) && suffix < t.ende {
            let suf = nfc(&self.q[suffix..t.ende]);
            if let Some(en) = self.wb.primitiv(&suf) {
                let neu = format!("{}{}", &self.q[t.start..suffix], en);
                self.aus.kopiere(t.start..t.ende, &neu);
                return;
            }
            if let Some(de) = self.wb.nach_deutsch(&suf) {
                if self.wb.primitiv(de).is_some() {
                    self.fehler(
                        suffix..t.ende,
                        format!("Englisches Literal-Suffix `{suf}` ist in Rost nicht erlaubt"),
                        Some(format!("verwende `{de}`")),
                    );
                }
            }
        }
        self.roh(i);
    }

    // ---------------------------------------------------------------- modules

    fn oeffentlich(&mut self, i: usize) {
        let Some(mut n) = self.naechstes(i) else { return };
        if self.t[n].ist('(') {
            let Some(zu) = self.paar[n] else { return };
            let Some(m) = self.naechstes(zu) else { return };
            n = m;
        }
        if self.ist_englisch_wort(n, "mod") {
            self.modul(n, Some(i));
        }
    }

    /// `mod name;` (file module) or `mod name { … }` (inline module) at token `i`.
    fn modul(&mut self, i: usize, einfuegen_vor: Option<usize>) {
        if self.pfad_erledigt.contains(&i) {
            return;
        }
        let Some(n1) = self.naechstes(i) else { return };
        let name = match self.t[n1].art {
            Art::Bezeichner => nfc(self.text(n1)),
            Art::RohBezeichner => nfc(&self.text(n1)[2..]),
            _ => return,
        };
        let Some(n2) = self.naechstes(n1) else { return };
        if self.t[n2].ist('{') {
            if let Some(zu) = self.paar[n2] {
                self.modul_stapel.push((name, zu));
            }
            return;
        }
        if !self.t[n2].ist(';') {
            return;
        }
        self.pfad_erledigt.insert(i);
        let (rost_pfad, attr) = self.modul_pfade(&name);
        self.module.push((rost_pfad, self.bereich(n1)));
        let anker = self.t[einfuegen_vor.unwrap_or(i)].start;
        self.aus.einfuegen(&format!("#[path = {attr:?}] "), anker);
    }

    /// Returns the Rost file of module `name` and the `#[path]` value for the generated file.
    fn modul_pfade(&self, name: &str) -> (String, String) {
        let p = Path::new(self.pfad);
        let ordner = p.parent().map(|d| d.to_string_lossy().replace('\\', "/")).unwrap_or_default();
        let stamm = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        let mut teile: Vec<String> = Vec::new();
        let mut attr: Vec<String> = Vec::new();
        if !self.wurzel {
            teile.push(stamm.clone());
            if self.modul_stapel.is_empty() {
                attr.push(stamm);
            }
        }
        for (m, _) in &self.modul_stapel {
            teile.push(m.clone());
        }
        teile.push(format!("{name}.rost"));
        attr.push(format!("{name}.rs"));
        let rost = if ordner.is_empty() { teile.join("/") } else { format!("{ordner}/{}", teile.join("/")) };
        (rost, attr.join("/"))
    }

    // ---------------------------------------------------------------- macros

    /// If token `i` starts a macro invocation that needs special treatment,
    /// emits it and returns the index after it.
    fn makro(&mut self, i: usize, bis: usize) -> Option<usize> {
        let j = self.naechstes(i)?;
        if !self.t[j].ist('!') {
            return None;
        }
        let k = self.naechstes(j)?;
        if !matches!(self.t[k].art, Art::Zeichen('(' | '[' | '{')) {
            return None;
        }
        let zu = self.paar[k]?;
        if zu >= bis {
            return None;
        }
        let name = nfc(self.text(i));
        let en = self.wb.nach_englisch(&name)?.to_string();
        let mit_pfad = self.vorheriges(i).is_some_and(|p| self.t[p].ist(':'));
        let ersatz = |n: &str| format!("{LAUFZEIT}::{n}");
        match en.as_str() {
            "println" | "print" | "eprintln" | "eprint" | "format" | "format_args" | "panic" => {
                self.makro_kopf(i, k, &en);
                self.format_argumente(k, zu, 0, Modus::Normal);
            }
            "write" | "writeln" => {
                self.makro_kopf(i, k, &en);
                self.format_argumente(k, zu, 1, Modus::Normal);
            }
            "assert" | "debug_assert" if !mit_pfad => {
                let n = if en == "assert" { "behaupten" } else { "entwicklungs_behaupten" };
                self.makro_kopf(i, k, &ersatz(n));
                self.format_argumente(k, zu, 1, Modus::Behaupten);
            }
            "assert_eq" | "assert_ne" | "debug_assert_eq" | "debug_assert_ne" if !mit_pfad => {
                let n = match en.as_str() {
                    "assert_eq" => "behaupten_gleich",
                    "assert_ne" => "behaupten_ungleich",
                    "debug_assert_eq" => "entwicklungs_behaupten_gleich",
                    _ => "entwicklungs_behaupten_ungleich",
                };
                self.makro_kopf(i, k, &ersatz(n));
                self.format_argumente(k, zu, 2, Modus::Normal);
            }
            "todo" | "unimplemented" | "unreachable" if !mit_pfad => {
                let n = match en.as_str() {
                    "todo" => "zu_erledigen",
                    "unimplemented" => "nicht_umgesetzt",
                    _ => "unerreichbar",
                };
                self.makro_kopf(i, k, &ersatz(n));
                self.format_argumente(k, zu, 0, Modus::Normal);
            }
            "dbg" if !mit_pfad => self.untersuchen(i, k, zu),
            // inside a `makro_regeln!` body, `$name` is only known after expansion:
            // leave it to `stringify!`
            "stringify" if (k + 1..zu).any(|j| self.t[j].ist('$')) => return None,
            "stringify" => {
                let innen = self.q[self.t[k].ende..self.t[zu].start].trim();
                let lit = format!("{innen:?}");
                self.aus.kopiere(self.t[i].start..self.t[zu].ende, &lit);
                return Some(zu + 1);
            }
            "file" => {
                let lit = format!("{:?}", self.pfad);
                self.aus.kopiere(self.t[i].start..self.t[zu].ende, &lit);
                return Some(zu + 1);
            }
            "column" => {
                let (_, s) = zeile_spalte(self.q, self.t[i].start);
                self.aus.kopiere(self.t[i].start..self.t[zu].ende, &format!("{s}u32"));
                return Some(zu + 1);
            }
            _ => return None,
        }
        self.roh(zu);
        Some(zu + 1)
    }

    /// Emits the macro name (replaced by `ziel`) and everything up to and including the opening delimiter.
    fn makro_kopf(&mut self, i: usize, k: usize, ziel: &str) {
        let bereich = self.bereich(i);
        self.aus.kopiere(bereich, ziel);
        self.roh_bereich(i + 1, k + 1);
    }

    /// Splits `(von..bis)` at top-level commas. Returns (start, end) token ranges, commas excluded.
    fn teile(&self, von: usize, bis: usize) -> Vec<(usize, usize)> {
        let mut teile = Vec::new();
        let mut start = von;
        let mut i = von;
        let mut generisch = 0usize;
        while i < bis {
            match self.t[i].art {
                Art::Zeichen('(' | '[' | '{') => {
                    if let Some(z) = self.paar[i] {
                        i = z;
                    }
                }
                Art::Zeichen('<') => {
                    let turbofisch = self.vorheriges(i).is_some_and(|p| {
                        self.t[p].ist(':') && self.vorheriges(p).is_some_and(|pp| self.t[pp].ist(':'))
                    });
                    if generisch > 0 || turbofisch {
                        generisch += 1;
                    }
                }
                Art::Zeichen('>') => {
                    let pfeil = i > 0 && (self.t[i - 1].ist('-') || self.t[i - 1].ist('='));
                    if generisch > 0 && !pfeil {
                        generisch -= 1;
                    }
                }
                Art::Zeichen(',') if generisch == 0 => {
                    teile.push((start, i));
                    start = i + 1;
                }
                _ => {}
            }
            i += 1;
        }
        teile.push((start, bis));
        teile
    }

    /// First and last non-trivia token in `(von..bis)`.
    fn inhalt(&self, von: usize, bis: usize) -> Option<(usize, usize)> {
        let a = (von..bis).find(|&j| !self.t[j].ist_trivia())?;
        let b = (von..bis).rev().find(|&j| !self.t[j].ist_trivia())?;
        Some((a, b))
    }

    fn eingehuellt(&mut self, a: usize, b: usize) {
        self.aus.einfuegen(&format!("{LAUFZEIT}::Deutsch(&("), self.t[a].start);
        self.gib_aus(a, b + 1);
        self.aus.einfuegen("))", self.t[b].ende);
    }

    /// Named argument `name = wert`? Returns (index of `=`, mapped name).
    fn benanntes_argument(&self, a: usize, b: usize) -> Option<(usize, String)> {
        if self.t[a].art != Art::Bezeichner {
            return None;
        }
        let gleich = self.naechstes(a)?;
        if gleich >= b || !self.t[gleich].ist('=') || self.t[gleich + 1].ist('=') {
            return None;
        }
        let name = nfc(self.text(a));
        let ziel = self.wb.nach_englisch(&name).map(str::to_string).unwrap_or(name);
        Some((gleich, ziel))
    }

    fn format_argumente(&mut self, auf: usize, zu: usize, fmt_pos: usize, modus: Modus) {
        let teile = self.teile(auf + 1, zu);
        let inhalte: Vec<Option<(usize, usize)>> = teile.iter().map(|&(a, b)| self.inhalt(a, b)).collect();

        // analyse the format string, if it is a plain literal
        let mut info: Option<format::FormatInfo> = None;
        if let Some(Some((a, b))) = inhalte.get(fmt_pos) {
            if a == b {
                if let Art::Literal { art: art @ (LitArt::Text | LitArt::RohText), suffix } = self.t[*a].art {
                    if suffix == self.t[*a].ende {
                        let wb = self.wb;
                        let abb = |n: &str| wb.nach_englisch(n).map(str::to_string).unwrap_or_else(|| n.to_string());
                        info = format::analysiere(self.text(*a), art == LitArt::RohText, &abb);
                    }
                }
            }
        }
        if let Some(inf) = &info {
            let start = self.t[inhalte[fmt_pos].unwrap().0].start;
            for (name, off) in inf.namen_orte.clone() {
                let r = start + off..start + off + name.len();
                if self.wb.nach_englisch(&name).is_none() {
                    let _ = self.bezeichner_ziel(&name, r);
                }
            }
        }

        let explizit: HashSet<String> = teile
            .iter()
            .zip(&inhalte)
            .skip(fmt_pos + 1)
            .filter_map(|(_, inh)| inh.and_then(|(a, b)| self.benanntes_argument(a, b)).map(|(_, n)| n))
            .collect();

        // inline captures → explicit, wrapped named arguments after the last argument
        let mut zusatz = String::new();
        if let Some(inf) = &info {
            for name in &inf.namen_wert {
                if explizit.contains(name) || inf.namen_zahl.contains(name) {
                    continue;
                }
                zusatz.push_str(&format!(", {name} = {LAUFZEIT}::Deutsch(&{name})"));
            }
        }
        let letzter = inhalte.iter().rposition(Option::is_some);

        let mut pos_index = 0usize;
        for (nr, (&(von, bis), inh)) in teile.iter().zip(&inhalte).enumerate() {
            if nr > 0 {
                self.roh(von - 1); // the comma
            }
            let Some((a, b)) = *inh else {
                self.roh_bereich(von, bis);
                continue;
            };
            self.roh_bereich(von, a);
            if nr < fmt_pos {
                self.gib_aus(a, b + 1);
                if nr == 0 && modus == Modus::Behaupten {
                    let text = self.q[self.t[a].start..self.t[b].ende].to_string();
                    self.aus.einfuegen(&format!(", {text:?}"), self.t[b].ende);
                }
            } else if nr == fmt_pos {
                match &info {
                    Some(inf) => {
                        let r = self.bereich(a);
                        let neu = inf.neuer_text.clone();
                        self.aus.kopiere(r, &neu);
                    }
                    None => self.gib_aus(a, b + 1),
                }
            } else if let Some((gleich, name)) = self.benanntes_argument(a, b) {
                let wert_start = self.naechstes(gleich).filter(|&v| v <= b);
                self.gib_aus(a, gleich + 1);
                if let Some(v) = wert_start {
                    self.roh_bereich(gleich + 1, v);
                    let huellen = match &info {
                        Some(inf) => inf.namen_wert.contains(&name) && !inf.namen_zahl.contains(&name),
                        None => true,
                    };
                    if huellen {
                        self.eingehuellt(v, b);
                    } else {
                        self.gib_aus(v, b + 1);
                    }
                }
            } else {
                let huellen = match &info {
                    Some(inf) => inf.pos_wert.contains(&pos_index) && !inf.pos_zahl.contains(&pos_index),
                    None => true,
                };
                pos_index += 1;
                if huellen {
                    self.eingehuellt(a, b);
                } else {
                    self.gib_aus(a, b + 1);
                }
            }
            if Some(nr) == letzter && nr >= fmt_pos && !zusatz.is_empty() {
                self.aus.einfuegen(&zusatz, self.t[b].ende);
            }
            self.roh_bereich(b + 1, bis);
        }
    }

    /// `untersuchen!(a, b)` → `::rost_laufzeit::untersuchen!("datei", zeile, spalte; "a" => a, "b" => b)`
    fn untersuchen(&mut self, i: usize, k: usize, zu: usize) {
        self.makro_kopf(i, k, &format!("{LAUFZEIT}::untersuchen"));
        let (z, s) = zeile_spalte(self.q, self.t[i].start);
        self.aus.einfuegen(&format!("{:?}, {z}, {s}; ", self.pfad), self.t[k].ende);
        let teile = self.teile(k + 1, zu);
        for (nr, &(von, bis)) in teile.iter().enumerate() {
            if nr > 0 {
                self.roh(von - 1);
            }
            let Some((a, b)) = self.inhalt(von, bis) else {
                self.roh_bereich(von, bis);
                continue;
            };
            self.roh_bereich(von, a);
            let text = self.q[self.t[a].start..self.t[b].ende].to_string();
            self.aus.einfuegen(&format!("{text:?} => "), self.t[a].start);
            self.gib_aus(a, b + 1);
            self.roh_bereich(b + 1, bis);
        }
        // the closing delimiter is emitted by `makro`
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rs(quelle: &str) -> String {
        let u = uebersetze(&Eingabe { pfad: "quelle/haupt.rost", quelle, wurzel: false });
        assert!(u.fehler.is_empty(), "unerwartete Fehler: {:?}", u.fehler);
        u.rust.lines().next().unwrap_or("").to_string()
    }

    #[test]
    fn schluesselwoerter() {
        assert_eq!(rs("funktion f(x: g32) -> wahrheitswert { wahr }"), "fn f(x: i32) -> bool { true }");
        assert_eq!(rs("sei veränderlich länge = 5n8;"), "let mut len = 5u8;");
    }

    #[test]
    fn zeilen_bleiben_erhalten() {
        let q = "funktion f() {\n    sei x = 1; // Kommentar\n}\n";
        let u = uebersetze(&Eingabe { pfad: "quelle/a.rost", quelle: q, wurzel: false });
        let zeilen: Vec<&str> = u.rust.lines().collect();
        assert_eq!(zeilen[1], "    let x = 1; // Kommentar");
    }

    #[test]
    fn format_wird_umhuellt() {
        assert_eq!(
            rs("zeilenausgabe!(\"{} {länge}\", a + b);"),
            "println!(\"{} {len}\", ::rost_laufzeit::Deutsch(&(a + b)), len = ::rost_laufzeit::Deutsch(&len));"
        );
    }

    #[test]
    fn zaehler_bleiben_unberuehrt() {
        assert_eq!(
            rs("zeilenausgabe!(\"{:1$}\", x, 5);"),
            "println!(\"{:1$}\", ::rost_laufzeit::Deutsch(&(x)), 5);"
        );
    }

    #[test]
    fn behaupten_bekommt_quelltext() {
        assert_eq!(
            rs("behaupten!(a == b);"),
            "::rost_laufzeit::behaupten!(a == b, \"a == b\");"
        );
    }

    #[test]
    fn modulpfad() {
        let u = uebersetze(&Eingabe { pfad: "quelle/a.rost", quelle: "öffentlich modul größe;", wurzel: false });
        assert_eq!(u.rust.lines().next().unwrap(), "#[path = \"a/größe.rs\"] pub mod größe;");
        assert_eq!(u.module[0].0, "quelle/a/größe.rost");
    }

    #[test]
    fn strenge() {
        let u = uebersetze(&Eingabe { pfad: "x.rost", quelle: "fn f() { let x: String = 5i32; fuer }", wurzel: false });
        let texte: Vec<String> = u.fehler.iter().map(|m| m.text.clone()).collect();
        assert!(texte.iter().any(|t| t.contains("`fn`")), "{texte:?}");
        assert!(texte.iter().any(|t| t.contains("`String`")), "{texte:?}");
        assert!(texte.iter().any(|t| t.contains("`i32`")), "{texte:?}");
        assert!(texte.iter().any(|t| t.contains("`fuer`")), "{texte:?}");
    }

    #[test]
    fn zerlegtes_umlaut_ist_schluesselwort() {
        // "für" with a combining diaeresis (NFD)
        assert_eq!(rs("fu\u{308}r x in y {}"), "for x in y {}");
    }

    #[test]
    fn quellkarte() {
        let q = "sei länge = 1;";
        let u = uebersetze(&Eingabe { pfad: "x.rost", quelle: q, wurzel: false });
        let erz = u.rust.find("len").unwrap();
        assert_eq!(u.karte.nach_quelle(erz), q.find("länge").unwrap());
        let erz1 = u.rust.find("1;").unwrap();
        assert_eq!(u.karte.nach_quelle(erz1), q.find("1;").unwrap());
    }

    #[test]
    fn quelltext_im_makro_bleibt_stringify() {
        assert_eq!(rs("quelltext!(länge + 1)"), r#""länge + 1""#);
        assert_eq!(rs("($n:bezeichner) => { quelltext!($n) };"), "($n:ident) => { stringify!($n) };");
    }

    #[test]
    fn untersuchen_bekommt_quelltext() {
        assert_eq!(
            rs("sei d = untersuchen!(v.länge() * 2);"),
            r#"let d = ::rost_laufzeit::untersuchen!("quelle/haupt.rost", 1, 9; "v.länge() * 2" => v.len() * 2);"#
        );
        assert_eq!(
            rs("untersuchen!(&v, d);"),
            r#"::rost_laufzeit::untersuchen!("quelle/haupt.rost", 1, 1; "&v" => &v, "d" => d);"#
        );
    }

    #[test]
    fn bereich_deckt_ersetzte_token_ganz_ab() {
        let q = "sei länge: Zeichenkette = s;";
        let u = uebersetze(&Eingabe { pfad: "x.rost", quelle: q, wurzel: false });
        let bereich_von = |rust: &str| {
            let a = u.rust.find(rust).unwrap();
            u.karte.bereich(a..a + rust.len())
        };
        let ziel = |rost: &str| {
            let a = q.find(rost).unwrap();
            a..a + rost.len()
        };
        assert_eq!(bereich_von("len"), ziel("länge"));
        assert_eq!(bereich_von("String"), ziel("Zeichenkette"));
        assert_eq!(bereich_von("len: String"), ziel("länge: Zeichenkette"));
        assert_eq!(bereich_von("= s"), ziel("= s"));
    }

    #[test]
    fn bereich_ueber_eingefuegtem_text() {
        let q = "zeilenausgabe!(\"{}\", s);";
        let u = uebersetze(&Eingabe { pfad: "x.rost", quelle: q, wurzel: false });
        // rustc points at the wrapped argument `&(s)`; it must map to `s` alone
        let a = u.rust.find("&(s)").unwrap();
        let s = q.rfind('s').unwrap();
        assert_eq!(u.karte.bereich(a..a + 4), s..s + 1);
    }
}
