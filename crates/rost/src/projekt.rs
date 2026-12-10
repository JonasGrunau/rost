//! A Rost project: `Rost.toml`, `quelle/`, and the generated cargo project in `ziel/`.

use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::io::{BufRead, BufReader, IsTerminal, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

use crate::diagnose::{Dateien, Umwandler};
use crate::meldung::{ea_fehler, Darstellung, Meldung, Stufe};
use crate::uebersetzer::{self, Eingabe, Quellkarte};
use crate::woerterbuch::{ascii_umschrift, nfc};

pub const WURZELDATEI: &str = "quelle/haupt.rost";

/// Runtime crate sources, embedded so `rost` is self-contained.
const LAUFZEIT: &[(&str, &str)] = &[
    ("src/lib.rs", include_str!("../../rost-laufzeit/src/lib.rs")),
    ("src/absturz.rs", include_str!("../../rost-laufzeit/src/absturz.rs")),
    ("src/deutsch.rs", include_str!("../../rost-laufzeit/src/deutsch.rs")),
    ("src/erweiterung.rs", include_str!("../../rost-laufzeit/src/erweiterung.rs")),
    ("src/makros.rs", include_str!("../../rost-laufzeit/src/makros.rs")),
    ("src/start.rs", include_str!("../../rost-laufzeit/src/start.rs")),
    ("src/verdeutschen.rs", include_str!("../../rost-laufzeit/src/verdeutschen.rs")),
    ("src/wortschatz.rs", include_str!("../../rost-laufzeit/src/wortschatz.rs")),
];

const LAUFZEIT_CARGO: &str = "[package]\nname = \"rost_laufzeit\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\npath = \"src/lib.rs\"\n";

pub struct Projekt {
    pub wurzel: PathBuf,
    pub name: String,
    pub version: String,
}

pub struct Datei {
    pub rost_pfad: String,
    pub quelle: String,
    pub rust_pfad: String,
    pub rust: String,
    pub karte: Quellkarte,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Profil {
    Entwicklung,
    Freigabe,
}

impl Profil {
    pub fn ordner(self) -> &'static str {
        match self {
            Profil::Entwicklung => "entwicklung",
            Profil::Freigabe => "freigabe",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Auftrag {
    Bauen,
    Pruefen,
}

pub struct Optionen {
    pub profil: Profil,
    pub urtext: bool,
}

pub struct Konsole {
    pub farbe: bool,
}

impl Konsole {
    pub fn neu() -> Konsole {
        Konsole { farbe: std::io::stderr().is_terminal() }
    }

    pub fn status(&self, verb: &str, rest: &str) {
        if self.farbe {
            eprintln!("\x1b[1;32m{verb:>12}\x1b[0m {rest}");
        } else {
            eprintln!("{verb:>12} {rest}");
        }
    }

    pub fn meldungen(&self, meldungen: &[Meldung], quellen: &HashMap<String, String>, urtext: bool) {
        let d = Darstellung { quellen, farbe: self.farbe, urtext };
        for m in meldungen {
            eprintln!("{}", d.darstellen(m));
        }
    }
}

pub fn sekunden(s: f64) -> String {
    format!("{s:.2}").replace('.', ",")
}

fn plural(n: usize, eins: &str, viele: &str) -> String {
    if n == 1 { format!("1 {eins}") } else { format!("{n} {viele}") }
}

/// Writes a file only if its content changed (keeps cargo's incremental state).
fn schreibe_wenn_neu(pfad: &Path, inhalt: &[u8]) -> std::io::Result<()> {
    if fs::read(pfad).ok().as_deref() == Some(inhalt) {
        return Ok(());
    }
    if let Some(p) = pfad.parent() {
        fs::create_dir_all(p)?;
    }
    fs::write(pfad, inhalt)
}

/// Finds a file whose NFC-normalized name matches (macOS may store NFD names).
fn finde_datei(pfad: &Path) -> Option<PathBuf> {
    if pfad.exists() {
        return Some(pfad.to_path_buf());
    }
    let ordner = pfad.parent()?;
    let gesucht = nfc(&pfad.file_name()?.to_string_lossy());
    fs::read_dir(ordner)
        .ok()?
        .flatten()
        .find(|e| nfc(&e.file_name().to_string_lossy()) == gesucht)
        .map(|e| e.path())
}

impl Projekt {
    /// Searches `start` and its parents for `Rost.toml`.
    pub fn finde(start: &Path) -> Result<Projekt, Meldung> {
        let mut ordner = Some(start);
        while let Some(o) = ordner {
            let datei = o.join("Rost.toml");
            if datei.exists() {
                return Projekt::lade(o, &datei);
            }
            ordner = o.parent();
        }
        Err(Meldung::fehler("Keine `Rost.toml` gefunden (weder hier noch in einem übergeordneten Ordner)")
            .mit_hilfe("lege ein neues Projekt an: `rost neu <name>`"))
    }

    fn lade(wurzel: &Path, datei: &Path) -> Result<Projekt, Meldung> {
        let text = fs::read_to_string(datei)
            .map_err(|e| Meldung::fehler(format!("`Rost.toml` kann nicht gelesen werden: {}", ea_fehler(&e))))?;
        let tabelle: toml::Table = text
            .parse()
            .map_err(|e: toml::de::Error| Meldung::fehler(format!("`Rost.toml` ist ungültig (Zeichen {:?})", e.span())))?;
        let paket = tabelle
            .get("paket")
            .and_then(|p| p.as_table())
            .ok_or_else(|| Meldung::fehler("In `Rost.toml` fehlt der Abschnitt `[paket]`"))?;
        let name = paket
            .get("name")
            .and_then(|n| n.as_str())
            .ok_or_else(|| Meldung::fehler("In `Rost.toml` fehlt `name` im Abschnitt `[paket]`"))?;
        let version = paket.get("version").and_then(|v| v.as_str()).unwrap_or("0.1.0");
        Ok(Projekt { wurzel: wurzel.to_path_buf(), name: nfc(name), version: version.to_string() })
    }

    pub fn ziel(&self) -> PathBuf {
        self.wurzel.join("ziel")
    }

    fn rust_ordner(&self) -> PathBuf {
        self.ziel().join("rust")
    }

    /// Cargo package name: ASCII-folded, only `[a-z0-9_-]`.
    fn cargo_name(&self) -> String {
        let n: String = ascii_umschrift(&self.name)
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c.to_ascii_lowercase() } else { '_' })
            .collect();
        if n.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) { n } else { format!("rost_{n}") }
    }

    /// Transpiles `quelle/haupt.rost` and every module it declares.
    pub fn uebersetze(&self) -> Result<Vec<Datei>, (Vec<Meldung>, HashMap<String, String>)> {
        let mut dateien = Vec::new();
        let mut fehler = Vec::new();
        let mut quellen = HashMap::new();
        let mut warteschlange: VecDeque<(String, Option<(String, std::ops::Range<usize>)>)> = VecDeque::new();
        let mut gesehen = HashSet::new();
        warteschlange.push_back((WURZELDATEI.to_string(), None));
        while let Some((rost_pfad, herkunft)) = warteschlange.pop_front() {
            if !gesehen.insert(rost_pfad.clone()) {
                continue;
            }
            let voll = self.wurzel.join(&rost_pfad);
            let Some(gefunden) = finde_datei(&voll) else {
                let modul = Path::new(&rost_pfad).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                let mut m = Meldung::fehler(format!("Datei `{rost_pfad}` für das Modul `{modul}` nicht gefunden"));
                if let Some((datei, bereich)) = herkunft {
                    m = m.mit_ort(&datei, bereich, None);
                }
                if rost_pfad == WURZELDATEI {
                    m = m.mit_hilfe("jedes Rost-Programm beginnt in `quelle/haupt.rost` mit `funktion haupt()`");
                }
                fehler.push(m);
                continue;
            };
            let quelle = match fs::read_to_string(&gefunden) {
                Ok(q) => q,
                Err(_) => {
                    fehler.push(Meldung::fehler(format!("`{rost_pfad}` ist keine lesbare UTF-8-Textdatei")));
                    continue;
                }
            };
            let u = uebersetzer::uebersetze(&Eingabe {
                pfad: &rost_pfad,
                quelle: &quelle,
                wurzel: rost_pfad == WURZELDATEI,
            });
            for (m, bereich) in &u.module {
                warteschlange.push_back((m.clone(), Some((rost_pfad.clone(), bereich.clone()))));
            }
            fehler.extend(u.fehler);
            quellen.insert(rost_pfad.clone(), quelle.clone());
            let rust_pfad = format!("{}.rs", rost_pfad.strip_suffix(".rost").unwrap_or(&rost_pfad));
            dateien.push(Datei { rost_pfad, quelle, rust_pfad, rust: u.rust, karte: u.karte });
        }
        if fehler.is_empty() { Ok(dateien) } else { Err((fehler, quellen)) }
    }

    /// Writes the generated cargo project and the runtime crate into `ziel/`.
    pub fn schreibe(&self, dateien: &[Datei]) -> std::io::Result<()> {
        let rust = self.rust_ordner();
        let name = self.cargo_name();
        let cargo = format!(
            "# Von Rost erzeugt – nicht bearbeiten.\n[package]\nname = \"{name}\"\nversion = \"{}\"\nedition = \"2024\"\npublish = false\n\n\
             [[bin]]\nname = \"{name}\"\npath = \"quelle/haupt.rs\"\n\n\
             [dependencies]\nrost_laufzeit = {{ path = \"../laufzeit\" }}\n\n[workspace]\n",
            self.version
        );
        schreibe_wenn_neu(&rust.join("Cargo.toml"), cargo.as_bytes())?;
        for d in dateien {
            schreibe_wenn_neu(&rust.join(&d.rust_pfad), d.rust.as_bytes())?;
        }
        // other files in quelle/ (for text_einbinden!)
        kopiere_daten(&self.wurzel.join("quelle"), &rust.join("quelle"))?;
        let laufzeit = self.ziel().join("laufzeit");
        schreibe_wenn_neu(&laufzeit.join("Cargo.toml"), LAUFZEIT_CARGO.as_bytes())?;
        for (pfad, inhalt) in LAUFZEIT {
            schreibe_wenn_neu(&laufzeit.join(pfad), inhalt.as_bytes())?;
        }
        Ok(())
    }

    /// Runs cargo and shows its diagnostics in German. Returns the built program on success.
    pub fn kompiliere(
        &self,
        dateien: &[Datei],
        auftrag: Auftrag,
        opt: &Optionen,
        konsole: &Konsole,
    ) -> Result<Option<PathBuf>, ()> {
        let start = Instant::now();
        konsole.status("Kompiliere", &format!("{} v{}", self.name, self.version));
        let rust = self.rust_ordner();
        let mut cmd = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
        cmd.arg(match auftrag {
            Auftrag::Bauen => "build",
            Auftrag::Pruefen => "check",
        })
        .arg("--manifest-path")
        .arg(rust.join("Cargo.toml"))
        .args(["--message-format=json", "--quiet", "--color=never"])
        .env("CARGO_TARGET_DIR", self.ziel().join("cargo"))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
        if opt.profil == Profil::Freigabe {
            cmd.arg("--release");
        }
        let mut kind = match cmd.spawn() {
            Ok(k) => k,
            Err(_) => {
                let m = Meldung::fehler("Rust-Werkzeugkette nicht gefunden")
                    .mit_hilfe("Rost braucht `cargo` und `rustc`; installiere sie mit rustup (https://rustup.rs)");
                konsole.meldungen(&[m], &HashMap::new(), false);
                return Err(());
            }
        };
        let mut stderr = kind.stderr.take().unwrap();
        let stderr_faden = std::thread::spawn(move || {
            let mut s = String::new();
            let _ = stderr.read_to_string(&mut s);
            s
        });

        let mut karte = Dateien {
            erzeugt_wurzel: rust.to_string_lossy().to_string(),
            ..Default::default()
        };
        let mut quellen = HashMap::new();
        for d in dateien {
            karte.nach_erzeugt.insert(d.rust_pfad.clone(), (d.rost_pfad.clone(), d.karte.clone()));
            quellen.insert(d.rost_pfad.clone(), d.quelle.clone());
        }
        let mut umwandler = Umwandler { dateien: &karte, fehlende: Vec::new() };
        let manifest = rust.join("Cargo.toml").to_string_lossy().to_string();
        let mut meldungen = Vec::new();
        let mut programm = None;
        let mut erfolg = false;
        // ROST_MITSCHNITT=<datei> records the raw compiler messages for the diagnostics tests
        let mut mitschnitt = Vec::new();
        for zeile in BufReader::new(kind.stdout.take().unwrap()).lines().map_while(Result::ok) {
            let Ok(v) = serde_json::from_str::<serde_json::Value>(&zeile) else { continue };
            let unseres = v["manifest_path"].as_str().map(|m| m == manifest).unwrap_or_else(|| {
                v["package_id"].as_str().is_some_and(|p| p.contains("/ziel/rust"))
            });
            match v["reason"].as_str() {
                Some("compiler-message") if unseres => {
                    mitschnitt.push(v["message"].to_string());
                    if let Some(m) = umwandler.umwandeln(&v["message"]) {
                        meldungen.push(m);
                    }
                }
                Some("compiler-artifact") if unseres => {
                    if let Some(e) = v["executable"].as_str() {
                        programm = Some(PathBuf::from(e));
                    }
                }
                Some("build-finished") => erfolg = v["success"].as_bool().unwrap_or(false),
                _ => {}
            }
        }
        let _ = kind.wait();
        if let Some(datei) = std::env::var_os("ROST_MITSCHNITT") {
            let _ = fs::write(datei, mitschnitt.join("\n") + "\n");
        }
        let stderr_text = stderr_faden.join().unwrap_or_default();

        konsole.meldungen(&meldungen, &quellen, opt.urtext);
        if !umwandler.fehlende.is_empty() {
            let mut log = String::new();
            for f in &umwandler.fehlende {
                log.push_str(f);
                log.push_str("\n---\n");
            }
            let pfad = self.ziel().join("unuebersetzt.log");
            let alt = fs::read_to_string(&pfad).unwrap_or_default();
            let _ = fs::write(&pfad, alt + &log);
        }
        let fehler = meldungen.iter().filter(|m| m.stufe == Stufe::Fehler).count();
        let warnungen = meldungen.iter().filter(|m| m.stufe == Stufe::Warnung).count();
        if warnungen > 0 {
            konsole.status("Warnung", &format!("`{}` erzeugte {}", self.name, plural(warnungen, "Warnung", "Warnungen")));
        }
        if !erfolg {
            if fehler == 0 {
                let mut m = Meldung::fehler("Die Rust-Werkzeugkette meldete einen Fehler ohne Diagnose");
                if opt.urtext {
                    m.urtext = Some(stderr_text.trim().to_string());
                } else {
                    m = m.mit_hilfe("mit `--urtext` siehst du die Originalausgabe");
                }
                konsole.meldungen(&[m], &quellen, opt.urtext);
            }
            let m = Meldung::fehler(format!(
                "`{}` konnte wegen {} nicht übersetzt werden",
                self.name,
                plural(fehler.max(1), "Fehler", "Fehlern")
            ));
            konsole.meldungen(&[m], &quellen, false);
            return Err(());
        }
        let profil = match opt.profil {
            Profil::Entwicklung => "Entwicklungsprofil [unoptimiert]",
            Profil::Freigabe => "Freigabeprofil [optimiert]",
        };
        konsole.status("Fertig", &format!("{profil} in {} s", sekunden(start.elapsed().as_secs_f64())));
        if auftrag == Auftrag::Pruefen {
            return Ok(None);
        }
        let Some(programm) = programm else { return Ok(None) };
        let ziel = self.ziel().join(opt.profil.ordner()).join(&self.name);
        if let Some(p) = ziel.parent() {
            let _ = fs::create_dir_all(p);
        }
        if fs::copy(&programm, &ziel).is_ok() {
            Ok(Some(ziel))
        } else {
            Ok(Some(programm))
        }
    }

    /// Path relative to the current directory, for status lines.
    pub fn anzeigepfad(&self, p: &Path) -> String {
        let aktuell = std::env::current_dir().unwrap_or_default();
        p.strip_prefix(&aktuell).unwrap_or(p).to_string_lossy().to_string()
    }
}

fn kopiere_daten(von: &Path, nach: &Path) -> std::io::Result<()> {
    let Ok(eintraege) = fs::read_dir(von) else { return Ok(()) };
    for e in eintraege.flatten() {
        let p = e.path();
        let ziel = nach.join(e.file_name());
        if p.is_dir() {
            kopiere_daten(&p, &ziel)?;
        } else if p.extension().is_none_or(|x| x != "rost") {
            schreibe_wenn_neu(&ziel, &fs::read(&p)?)?;
        }
    }
    Ok(())
}

/// Creates a new project in `ordner`.
pub fn neu(ordner: &Path, name: &str) -> Result<(), Meldung> {
    if ordner.exists() {
        return Err(Meldung::fehler(format!("Der Ordner `{}` existiert bereits", ordner.display())));
    }
    if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-') {
        return Err(Meldung::fehler(format!("`{name}` ist kein gültiger Projektname"))
            .mit_hilfe("erlaubt sind Buchstaben, Ziffern, `_` und `-`"));
    }
    let schreibe = |p: &str, inhalt: &str| -> Result<(), Meldung> {
        let pfad = ordner.join(p);
        if let Some(o) = pfad.parent() {
            fs::create_dir_all(o).map_err(|e| Meldung::fehler(format!("Ordner nicht anlegbar: {}", ea_fehler(&e))))?;
        }
        fs::write(&pfad, inhalt).map_err(|e| Meldung::fehler(format!("`{p}` nicht schreibbar: {}", ea_fehler(&e))))
    };
    schreibe("Rost.toml", &format!("[paket]\nname = \"{name}\"\nversion = \"0.1.0\"\n"))?;
    schreibe(WURZELDATEI, "funktion haupt() {\n    zeilenausgabe!(\"Hallo, Welt!\");\n}\n")?;
    schreibe(".gitignore", "/ziel\n")?;
    Ok(())
}
