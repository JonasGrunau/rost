//! End-to-end tests: builds every project in `beispiele/` with the real `rost`
//! binary, runs it and compares stdout, stderr and exit code with
//! `erwartet.ausgabe`. All output — Rost's own status lines, the programs'
//! output and the diagnostics golden files — is scanned for English names.
//!
//! Needs a Rust toolchain. Regenerate the expected files with
//! `ROST_AKTUALISIEREN=1 cargo test -p rost --test beispiele`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use rost::projekt::Projekt;
use rost::woerterbuch::woerterbuch;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap()
}

fn projekte(ordner: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(ordner)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.join("Rost.toml").is_file())
        .collect();
    v.sort();
    v
}

fn text(o: &[u8]) -> String {
    String::from_utf8_lossy(o).into_owned()
}

/// Words of `text` that are on Rost's English list (Rust keywords and std
/// names without a German homograph).
fn englische_woerter(text: &str) -> Vec<String> {
    let wb = woerterbuch();
    let mut treffer: Vec<String> = text
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|w| !w.is_empty() && wb.ist_englisch(w))
        .map(str::to_string)
        .collect();
    treffer.sort();
    treffer.dedup();
    treffer
}

fn ausgabe(o: &Output) -> String {
    let mut s = text(&o.stdout);
    let fehler = text(&o.stderr);
    if !fehler.is_empty() {
        s.push_str("--- Fehlerausgabe ---\n");
        s.push_str(&fehler);
    }
    match o.status.code() {
        Some(0) => {}
        Some(c) => s.push_str(&format!("--- Ausgangscode: {c} ---\n")),
        None => s.push_str("--- durch ein Signal beendet ---\n"),
    }
    s
}

#[test]
fn beispiele() {
    let aktualisieren = std::env::var_os("ROST_AKTUALISIEREN").is_some();
    let beispiele = projekte(&repo().join("beispiele"));
    assert!(beispiele.len() >= 5, "zu wenige Beispiele");
    let mut probleme = Vec::new();

    for b in &beispiele {
        let name = b.file_name().unwrap().to_string_lossy().to_string();
        let bau = Command::new(env!("CARGO_BIN_EXE_rost"))
            .arg("baue")
            .current_dir(b)
            .env("NO_COLOR", "1")
            .output()
            .expect("rost startet");
        let bau_text = text(&bau.stdout) + &text(&bau.stderr);
        if !bau.status.success() {
            probleme.push(format!("{name}: `rost baue` schlug fehl:\n{bau_text}"));
            continue;
        }
        let englisch = englische_woerter(&bau_text);
        if !englisch.is_empty() {
            probleme.push(format!("{name}: englische Wörter in der Ausgabe von `rost baue`: {englisch:?}\n{bau_text}"));
        }

        let projekt = Projekt::finde(b).unwrap();
        let programm = b.join("ziel/entwicklung").join(&projekt.name);
        let lauf = Command::new(&programm).current_dir(b).output().expect("Programm startet");
        let ist = ausgabe(&lauf);
        let englisch = englische_woerter(&ist);
        if !englisch.is_empty() {
            probleme.push(format!("{name}: englische Wörter in der Programmausgabe: {englisch:?}\n{ist}"));
        }

        let erwartet_pfad = b.join("erwartet.ausgabe");
        if aktualisieren {
            fs::write(&erwartet_pfad, &ist).unwrap();
            continue;
        }
        let erwartet = fs::read_to_string(&erwartet_pfad).unwrap_or_default();
        if ist != erwartet {
            probleme.push(format!("{name}: Ausgabe weicht ab\n--- erwartet\n{erwartet}--- erhalten\n{ist}"));
        }
    }
    assert!(probleme.is_empty(), "{}", probleme.join("\n\n"));
}

/// Rost's help, version and error texts for wrong calls are German.
#[test]
fn befehlszeile_ohne_englisch() {
    let mut probleme = Vec::new();
    for argumente in [&["hilfe"][..], &["--fassung"], &["run"], &["baue"], &["übersetze"], &["neu"]] {
        let o = Command::new(env!("CARGO_BIN_EXE_rost"))
            .args(argumente)
            .current_dir(std::env::temp_dir())
            .env("NO_COLOR", "1")
            .output()
            .unwrap();
        let t = text(&o.stdout) + &text(&o.stderr);
        assert!(!t.trim().is_empty(), "keine Ausgabe für {argumente:?}");
        let englisch = englische_woerter(&t);
        if !englisch.is_empty() {
            probleme.push(format!("rost {argumente:?}: {englisch:?}\n{t}"));
        }
    }
    assert!(probleme.is_empty(), "{}", probleme.join("\n\n"));
}

/// The German diagnostics golden files must not contain English names either.
#[test]
fn diagnosen_ohne_englisch() {
    let faelle = projekte(&repo().join("crates/rost/tests/fehlerfaelle"));
    let mut probleme = Vec::new();
    for f in faelle {
        let erwartet = fs::read_to_string(f.join("erwartet.txt")).unwrap_or_default();
        let englisch = englische_woerter(&erwartet);
        if !englisch.is_empty() {
            probleme.push(format!("{}: {englisch:?}", f.display()));
        }
    }
    assert!(probleme.is_empty(), "englische Wörter in Diagnosen:\n{}", probleme.join("\n"));
}

/// The leak scan itself must catch English.
#[test]
fn lecksuche_findet_englisch() {
    assert_eq!(englische_woerter("Fehler: Some(5) ist None, len = 3"), vec!["None", "Some", "len"]);
    assert!(englische_woerter("Etwas(5) ist Nichts, länge = 3, in haupt").is_empty());
}
