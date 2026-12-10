//! Golden test for the transpiler's strictness errors: English keywords,
//! std names, macros, attributes, lifetimes, literal suffixes, raw
//! identifiers and ASCII transliterations are rejected with a German hint.
//!
//! Regenerate with `ROST_AKTUALISIEREN=1 cargo test -p rost --test strenge`.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use rost::meldung::Darstellung;
use rost::uebersetzer::{uebersetze, Eingabe};

#[test]
fn verstoesse() {
    let ordner = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/strenge");
    let pfad = "verstoesse.rost";
    let quelle = fs::read_to_string(ordner.join(pfad)).unwrap();
    let u = uebersetze(&Eingabe { pfad, quelle: &quelle, wurzel: true });
    let quellen = HashMap::from([(pfad.to_string(), quelle.clone())]);
    let d = Darstellung { quellen: &quellen, farbe: false, urtext: false };
    let text: String = u.fehler.iter().map(|m| d.darstellen(m)).collect();

    let erwartet_pfad = ordner.join("erwartet.txt");
    if std::env::var_os("ROST_AKTUALISIEREN").is_some() {
        fs::write(&erwartet_pfad, &text).unwrap();
    }
    let erwartet = fs::read_to_string(&erwartet_pfad).unwrap();
    assert_eq!(text, erwartet);
    assert_eq!(u.fehler.len(), 8, "{text}");
}

/// German code passes without errors, including identifiers that look like
/// English but are German homographs (`in`, `name`, `index`).
#[test]
fn deutscher_code_ist_erlaubt() {
    let quelle = "funktion haupt() { sei name = \"a\"; sei index = 0; für i in 0..3 { zeilenausgabe!(\"{name}{index}{i}\"); } }";
    let u = uebersetze(&Eingabe { pfad: "a.rost", quelle, wurzel: true });
    assert!(u.fehler.is_empty(), "{:?}", u.fehler.iter().map(|m| &m.text).collect::<Vec<_>>());
}
