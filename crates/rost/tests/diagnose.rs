//! Golden tests for German diagnostics.
//!
//! Each case in `tests/fehlerfaelle/<name>/` is a broken Rost project with the
//! compiler messages rustc produced for it (`meldungen.json`, recorded with
//! `ROST_MITSCHNITT=$PWD/meldungen.json rost prüfe`). The test translates the
//! project, feeds the recorded messages through the diagnostics layer and
//! compares the German output with `erwartet.txt`.
//!
//! Regenerate the expected files with `ROST_AKTUALISIEREN=1 cargo test -p rost --test diagnose`.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use rost::diagnose::{Dateien, Umwandler};
use rost::meldung::Darstellung;
use rost::projekt::Projekt;
use serde_json::Value;

/// Renders the recorded messages of one case; returns the text and the untranslated messages.
fn darstellen(fall: &Path, json: &str, urtext: bool) -> (String, Vec<String>) {
    let projekt = Projekt::finde(fall).expect("Rost.toml");
    let dateien = projekt.uebersetze().unwrap_or_else(|_| panic!("{} übersetzt nicht", fall.display()));
    let mut karte = Dateien {
        erzeugt_wurzel: projekt.ziel().join("rust").to_string_lossy().to_string(),
        ..Default::default()
    };
    let mut quellen = HashMap::new();
    for d in &dateien {
        karte.nach_erzeugt.insert(d.rust_pfad.clone(), (d.rost_pfad.clone(), d.karte.clone()));
        quellen.insert(d.rost_pfad.clone(), d.quelle.clone());
    }
    let mut umwandler = Umwandler { dateien: &karte, fehlende: Vec::new() };
    let darstellung = Darstellung { quellen: &quellen, farbe: false, urtext };
    let mut text = String::new();
    for zeile in json.lines().filter(|z| !z.trim().is_empty()) {
        let v: Value = serde_json::from_str(zeile).expect("JSON");
        if let Some(m) = umwandler.umwandeln(&v) {
            text.push_str(&darstellung.darstellen(&m));
        }
    }
    (text, umwandler.fehlende)
}

#[test]
fn fehlerfaelle() {
    let wurzel = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fehlerfaelle");
    let aktualisieren = std::env::var_os("ROST_AKTUALISIEREN").is_some();
    let mut faelle: Vec<_> = fs::read_dir(&wurzel)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.join("Rost.toml").is_file())
        .collect();
    faelle.sort();
    assert!(faelle.len() >= 10, "zu wenige Fehlerfälle");
    let mut probleme = Vec::new();
    for fall in faelle {
        let name = fall.file_name().unwrap().to_string_lossy().to_string();
        let json = fs::read_to_string(fall.join("meldungen.json")).expect("meldungen.json");
        let (text, fehlende) = darstellen(&fall, &json, false);
        if !fehlende.is_empty() {
            probleme.push(format!("{name}: unübersetzte Meldungen: {fehlende:#?}"));
        }
        let erwartet_pfad = fall.join("erwartet.txt");
        if aktualisieren {
            fs::write(&erwartet_pfad, &text).unwrap();
            continue;
        }
        let erwartet = fs::read_to_string(&erwartet_pfad).unwrap_or_default();
        if text != erwartet {
            probleme.push(format!("{name}: Ausgabe weicht ab\n--- erwartet\n{erwartet}\n--- erhalten\n{text}"));
        }
    }
    assert!(probleme.is_empty(), "{}", probleme.join("\n\n"));
}

/// A message without a template gets the German placeholder, is reported as
/// missing, and its English original appears only with `--urtext`.
#[test]
fn unbekannte_meldung() {
    let fall = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fehlerfaelle/01-typen");
    let englisch = "a brand new compiler message about `x`";
    let json = serde_json::json!({
        "message": englisch,
        "code": { "code": "E9999" },
        "level": "error",
        "spans": [{
            "file_name": "quelle/haupt.rs", "byte_start": 0, "byte_end": 8,
            "is_primary": true, "label": null, "suggested_replacement": null, "expansion": null
        }],
        "children": []
    })
    .to_string();

    let (text, fehlende) = darstellen(&fall, &json, false);
    assert!(text.starts_with("fehler[E9999]: Meldung noch nicht übersetzt (betrifft `x`)"), "{text}");
    assert!(text.contains("quelle/haupt.rost:1:1"), "{text}");
    assert!(!text.contains(englisch), "{text}");
    assert_eq!(fehlende, vec![englisch.to_string()]);

    let (text, _) = darstellen(&fall, &json, true);
    assert!(text.contains(&format!("Urtext: {englisch}")), "{text}");
}

/// Broad templates must not let English prose through: a message that only
/// matches `expected …, found …` with unknown English words falls back to the
/// placeholder instead.
#[test]
fn keine_englische_prosa_durch_platzhalter() {
    let fall = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fehlerfaelle/01-typen");
    let englisch = "expected a frobnicated widget, found something else";
    let json = serde_json::json!({
        "message": englisch, "code": null, "level": "error", "spans": [], "children": []
    })
    .to_string();
    let (text, fehlende) = darstellen(&fall, &json, false);
    assert!(text.contains("Meldung noch nicht übersetzt"), "{text}");
    assert_eq!(fehlende, vec![englisch.to_string()]);
}
